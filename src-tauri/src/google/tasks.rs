//! Google Tasks API: 목록 조회, 할 일 조회·추가·수정·완료/완료 취소·삭제.
//!
//! 호출은 모두 `http::Api`를 거친다 (토큰 부착·만료 전 갱신·401 재시도는 거기서).
//! 프런트로 보내는 타입(`TaskList`, `Task`)은 화면에 필요한 필드만 담는다.
//!
//! 날짜 형식 (DECISIONS 참고):
//! - `due`: API는 RFC3339(`2026-12-20T00:00:00.000Z`)지만 날짜만 의미가 있으므로
//!   프런트와는 `"YYYY-MM-DD"` 문자열로 주고받는다. 시간대 변환은 하지 않는다(문자열의 날짜 부분 그대로).
//! - `completed_at`, `updated`: 실제 시각이므로 API의 RFC3339(UTC) 문자열을 그대로 넘긴다.

use reqwest::{Method, Url};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::error::{GoogleError, Result};
use super::http::Api;

pub const BASE: &str = "https://tasks.googleapis.com/tasks/v1/";

/// 페이지당 최대 개수 (API 상한 100).
const PAGE_SIZE: &str = "100";
/// 페이지 넘김 상한. 비정상 응답으로 끝없이 돌지 않게 (100 × 100 = 1만 개).
const MAX_PAGES: usize = 100;

// ---------- 프런트로 보내는 타입 ----------

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TaskList {
    pub id: String,
    pub title: String,
    /// 마지막 수정 시각 (RFC3339).
    pub updated: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Task {
    pub id: String,
    pub title: String,
    pub notes: Option<String>,
    /// 마감일 `"YYYY-MM-DD"` (날짜만).
    pub due: Option<String>,
    pub completed: bool,
    /// 완료 시각 (RFC3339, UTC). 완료가 아니면 `None`.
    pub completed_at: Option<String>,
    /// 상위 할 일 id (하위 할 일일 때).
    pub parent: Option<String>,
    /// 같은 상위 안에서의 순서. 문자열 사전순 = 화면 순서.
    pub position: String,
    /// 마지막 수정 시각 (RFC3339). 5단계 동기화(`updatedMin`)에서 씀.
    pub updated: Option<String>,
    /// 완료된 뒤 "완료 항목 삭제"로 숨겨진 항목. 폰/웹 앱에서 완료한 항목도 숨김일 수 있다.
    pub hidden: bool,
    /// 삭제된 항목 (`show_deleted`일 때만 옴). 5단계 동기화에서 지울 대상 판단에 씀.
    pub deleted: bool,
    /// 다른 곳에서 배정된 할 일이면 그 종류. 지우면 배정한 쪽의 할 일까지 지워진다.
    pub assigned: Option<Assigned>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Assigned {
    Document,
    Space,
    Other,
}

/// 할 일 조회 옵션. 4단계(완료 항목 접어서 표시)·5단계(`updatedMin` 동기화)를 위해 열어 둔다.
#[derive(Debug, Clone, Default)]
pub struct ListOptions {
    pub show_completed: bool,
    /// 숨김 항목 포함. 폰/웹에서 완료한 항목은 숨김인 경우가 많아, 완료 항목을 보려면 함께 켜야 한다.
    pub show_hidden: bool,
    pub show_deleted: bool,
    /// 이 시각(RFC3339) 이후 수정된 것만.
    pub updated_min: Option<String>,
}

/// 새 할 일. 제목은 필수, 메모·마감일(`"YYYY-MM-DD"`)은 선택.
#[derive(Debug, Clone, Default)]
pub struct NewTask {
    pub title: String,
    pub notes: Option<String>,
    pub due: Option<String>,
}

/// 고칠 항목만 담는다. `None`은 그대로 두기, 빈 글은 지우기(메모·마감일만).
/// 바꾸지 않은 항목을 함께 보내면 그사이 폰에서 바꾼 것을 덮어쓰게 된다.
#[derive(Debug, Clone, Default)]
pub struct TaskEdit {
    pub title: Option<String>,
    pub notes: Option<String>,
    pub due: Option<String>,
}

// ---------- API 응답 (필요한 필드만) ----------

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Page<T> {
    #[serde(default = "Vec::new")]
    items: Vec<T>,
    next_page_token: Option<String>,
}

#[derive(Deserialize)]
struct RawTaskList {
    id: String,
    #[serde(default)]
    title: String,
    updated: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawTask {
    id: String,
    #[serde(default)]
    title: String,
    notes: Option<String>,
    due: Option<String>,
    #[serde(default)]
    status: String,
    completed: Option<String>,
    parent: Option<String>,
    #[serde(default)]
    position: String,
    updated: Option<String>,
    #[serde(default)]
    hidden: bool,
    #[serde(default)]
    deleted: bool,
    assignment_info: Option<RawAssignment>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawAssignment {
    #[serde(default)]
    surface_type: String,
}

impl From<RawTaskList> for TaskList {
    fn from(r: RawTaskList) -> Self {
        Self {
            id: r.id,
            title: r.title,
            updated: r.updated,
        }
    }
}

impl From<RawTask> for Task {
    fn from(r: RawTask) -> Self {
        let completed = r.status == "completed";
        Self {
            id: r.id,
            title: r.title,
            notes: r.notes.filter(|n| !n.is_empty()),
            due: r.due.as_deref().and_then(due_to_date),
            completed,
            completed_at: if completed { r.completed } else { None },
            parent: r.parent,
            position: r.position,
            updated: r.updated,
            hidden: r.hidden,
            deleted: r.deleted,
            assigned: r.assignment_info.map(|a| match a.surface_type.as_str() {
                "DOCUMENT" => Assigned::Document,
                "SPACE" => Assigned::Space,
                _ => Assigned::Other,
            }),
        }
    }
}

// ---------- 호출 ----------

/// 할 일 목록(tasklists) 전부.
pub async fn list_task_lists(api: &Api) -> Result<Vec<TaskList>> {
    let mut out = Vec::new();
    let mut token: Option<String> = None;
    for _ in 0..MAX_PAGES {
        let url = lists_url(token.as_deref());
        let page: Page<RawTaskList> = api.get(url.as_str()).await?;
        out.extend(page.items.into_iter().map(TaskList::from));
        match page.next_page_token {
            Some(t) if !t.is_empty() => token = Some(t),
            _ => return Ok(out),
        }
    }
    Ok(out)
}

/// 목록 안의 할 일 전부 (페이지를 끝까지 넘김). 상위 → 하위 순서로 정렬해 돌려준다.
pub async fn list_tasks(api: &Api, list_id: &str, opts: &ListOptions) -> Result<Vec<Task>> {
    let mut out = Vec::new();
    let mut token: Option<String> = None;
    for _ in 0..MAX_PAGES {
        let url = tasks_url(list_id, opts, token.as_deref());
        let page: Page<RawTask> = api.get(url.as_str()).await?;
        out.extend(page.items.into_iter().map(Task::from));
        match page.next_page_token {
            Some(t) if !t.is_empty() => token = Some(t),
            _ => break,
        }
    }
    Ok(sort_tasks(out))
}

/// 할 일 추가 (목록 맨 위, 최상위). 만들어진 할 일을 돌려준다.
pub async fn insert_task(api: &Api, list_id: &str, new: &NewTask) -> Result<Task> {
    let body = insert_body(new)?;
    let url = task_url(list_id, None);
    let raw: RawTask = api.send(Method::POST, url.as_str(), Some(&body)).await?;
    Ok(raw.into())
}

/// 완료 / 완료 취소. 바뀐 할 일을 돌려준다.
pub async fn set_completed(
    api: &Api,
    list_id: &str,
    task_id: &str,
    completed: bool,
) -> Result<Task> {
    let url = task_url(list_id, Some(task_id));
    let body = status_patch(completed);
    let raw: RawTask = api.send(Method::PATCH, url.as_str(), Some(&body)).await?;
    Ok(raw.into())
}

/// 제목·메모·마감일 수정. 바뀐 할 일을 돌려준다.
/// 이미 지워진 할 일도 서버는 오류 없이 고쳐 주므로(지워진 채로), 부르는 쪽에서 `deleted`를 확인해야 한다.
pub async fn update_task(
    api: &Api,
    list_id: &str,
    task_id: &str,
    edit: &TaskEdit,
) -> Result<Task> {
    let body = edit_body(edit)?;
    let url = task_url(list_id, Some(task_id));
    let raw: RawTask = api.send(Method::PATCH, url.as_str(), Some(&body)).await?;
    Ok(raw.into())
}

/// 삭제. 하위 할 일도 서버가 함께 지운다. 이미 지워진 할 일을 또 지워도 성공(204)으로 온다.
pub async fn delete_task(api: &Api, list_id: &str, task_id: &str) -> Result<()> {
    let url = task_url(list_id, Some(task_id));
    match api.send(Method::DELETE, url.as_str(), None::<&()>).await {
        // 목록째 지워졌거나 오래전에 지워진 할 일: 바라던 결과와 같다.
        Err(GoogleError::Api { status: 404 | 410, .. }) => Ok(()),
        result => result,
    }
}

// ---------- 순수 로직 (단위 테스트 대상) ----------

fn base() -> Url {
    Url::parse(BASE).expect("BASE URL")
}

/// `BASE` 뒤에 경로 조각을 붙인다. id는 퍼센트 인코딩된다.
fn url_with(segments: &[&str]) -> Url {
    let mut url = base();
    {
        let mut p = url.path_segments_mut().expect("base URL");
        p.pop_if_empty();
        p.extend(segments);
    }
    url
}

fn lists_url(page_token: Option<&str>) -> Url {
    let mut url = url_with(&["users", "@me", "lists"]);
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("maxResults", PAGE_SIZE);
        if let Some(t) = page_token {
            q.append_pair("pageToken", t);
        }
    }
    url
}

fn tasks_url(list_id: &str, opts: &ListOptions, page_token: Option<&str>) -> Url {
    let mut url = url_with(&["lists", list_id, "tasks"]);
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("maxResults", PAGE_SIZE);
        // 기본값(API): showCompleted=true, showHidden=false, showDeleted=false. 항상 명시한다.
        q.append_pair("showCompleted", bool_str(opts.show_completed));
        q.append_pair("showHidden", bool_str(opts.show_hidden));
        q.append_pair("showDeleted", bool_str(opts.show_deleted));
        // 기본값이 false라, 켜지 않으면 문서·채팅에서 배정된 할 일이 빠져 폰과 달라진다.
        q.append_pair("showAssigned", "true");
        if let Some(m) = opts.updated_min.as_deref() {
            q.append_pair("updatedMin", m);
        }
        if let Some(t) = page_token {
            q.append_pair("pageToken", t);
        }
    }
    url
}

fn task_url(list_id: &str, task_id: Option<&str>) -> Url {
    match task_id {
        Some(id) => url_with(&["lists", list_id, "tasks", id]),
        None => url_with(&["lists", list_id, "tasks"]),
    }
}

fn bool_str(b: bool) -> &'static str {
    if b { "true" } else { "false" }
}

/// API의 `due`(RFC3339)에서 날짜 부분만. 형식이 이상하면 `None`.
fn due_to_date(due: &str) -> Option<String> {
    let date = due.get(..10)?;
    is_valid_date(date).then(|| date.to_string())
}

/// `"YYYY-MM-DD"` → API가 받는 RFC3339. 날짜만 저장되므로 UTC 자정으로 보낸다.
fn date_to_due(date: &str) -> Option<String> {
    is_valid_date(date).then(|| format!("{date}T00:00:00.000Z"))
}

/// 엄격한 `YYYY-MM-DD` 확인 (윤년 포함).
fn is_valid_date(s: &str) -> bool {
    let b = s.as_bytes();
    let shape_ok = b.len() == 10
        && b.iter().enumerate().all(|(i, &c)| {
            if i == 4 || i == 7 {
                c == b'-'
            } else {
                c.is_ascii_digit()
            }
        });
    if !shape_ok {
        return false;
    }
    // 위에서 모두 ASCII임을 확인했으므로 잘라도 안전하다.
    let num = |r: std::ops::Range<usize>| -> u32 { s[r].parse().unwrap_or(0) };
    let (y, m, d) = (num(0..4), num(5..7), num(8..10));
    let leap = (y % 4 == 0 && y % 100 != 0) || y % 400 == 0;
    let days = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => return false,
    };
    y >= 1 && (1..=days).contains(&d)
}

/// 추가 요청 본문. 제목이 비었거나 날짜 형식이 틀리면 `InvalidInput`.
fn insert_body(new: &NewTask) -> Result<Value> {
    let title = new.title.trim();
    if title.is_empty() {
        return Err(GoogleError::InvalidInput("title".into()));
    }
    let mut body = json!({ "title": title });
    if let Some(notes) = new
        .notes
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
    {
        body["notes"] = json!(notes);
    }
    if let Some(date) = new.due.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
        let due = date_to_due(date).ok_or_else(|| GoogleError::InvalidInput("due".into()))?;
        body["due"] = json!(due);
    }
    Ok(body)
}

/// 수정 PATCH 본문. 메모·마감일을 지울 때는 null로 보내야 한다.
fn edit_body(edit: &TaskEdit) -> Result<Value> {
    let mut body = json!({});
    if let Some(title) = edit.title.as_deref().map(str::trim) {
        if title.is_empty() {
            return Err(GoogleError::InvalidInput("title".into()));
        }
        body["title"] = json!(title);
    }
    if let Some(notes) = edit.notes.as_deref().map(str::trim) {
        body["notes"] = if notes.is_empty() { Value::Null } else { json!(notes) };
    }
    if let Some(date) = edit.due.as_deref().map(str::trim) {
        body["due"] = if date.is_empty() {
            Value::Null
        } else {
            json!(date_to_due(date).ok_or_else(|| GoogleError::InvalidInput("due".into()))?)
        };
    }
    Ok(body)
}

/// 완료 / 완료 취소 PATCH 본문. 취소할 때는 `completed`를 null로 지워야 한다 (API 규칙).
fn status_patch(completed: bool) -> Value {
    if completed {
        json!({ "status": "completed" })
    } else {
        json!({ "status": "needsAction", "completed": null })
    }
}

/// 상위 할 일을 `position` 순으로, 각 상위 바로 뒤에 그 하위들을 `position` 순으로 놓는다.
/// 상위가 결과에 없는 하위(상위가 숨김·완료로 빠진 경우)는 최상위로 취급한다.
fn sort_tasks(mut tasks: Vec<Task>) -> Vec<Task> {
    use std::collections::{HashMap, HashSet};

    tasks.sort_by(|a, b| a.position.cmp(&b.position).then_with(|| a.id.cmp(&b.id)));
    let ids: HashSet<&str> = tasks.iter().map(|t| t.id.as_str()).collect();
    let is_child = |t: &Task| {
        t.parent
            .as_deref()
            .is_some_and(|p| p != t.id && ids.contains(p))
    };

    let mut children: HashMap<String, Vec<usize>> = HashMap::new();
    let mut roots = Vec::new();
    for (i, t) in tasks.iter().enumerate() {
        if is_child(t) {
            children
                .entry(t.parent.clone().unwrap())
                .or_default()
                .push(i);
        } else {
            roots.push(i);
        }
    }

    let mut order = Vec::with_capacity(tasks.len());
    for r in roots {
        order.push(r);
        if let Some(kids) = children.get(&tasks[r].id) {
            order.extend(kids);
        }
    }
    // Tasks는 2단계까지만 중첩되지만, 손자 이하가 오더라도 빠뜨리지 않는다.
    if order.len() < tasks.len() {
        let placed: HashSet<usize> = order.iter().copied().collect();
        order.extend((0..tasks.len()).filter(|i| !placed.contains(i)));
    }

    let mut slots: Vec<Option<Task>> = tasks.into_iter().map(Some).collect();
    order.into_iter().filter_map(|i| slots[i].take()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(id: &str, pos: &str, parent: Option<&str>) -> Task {
        Task {
            id: id.into(),
            title: id.into(),
            notes: None,
            due: None,
            completed: false,
            completed_at: None,
            parent: parent.map(Into::into),
            position: pos.into(),
            updated: None,
            hidden: false,
            deleted: false,
            assigned: None,
        }
    }

    #[test]
    fn reads_where_a_task_was_assigned_from() {
        let assigned = |info: &str| {
            let raw: RawTask =
                serde_json::from_str(&format!(r#"{{"id":"x"{info}}}"#)).unwrap();
            Task::from(raw).assigned
        };
        assert_eq!(assigned(""), None);
        let doc = r#","assignmentInfo":{"linkToTask":"https://example.invalid","surfaceType":"DOCUMENT","driveResourceInfo":{"driveFileId":"f"}}"#;
        assert_eq!(assigned(doc), Some(Assigned::Document));
        assert_eq!(assigned(r#","assignmentInfo":{"surfaceType":"SPACE"}"#), Some(Assigned::Space));
        assert_eq!(assigned(r#","assignmentInfo":{}"#), Some(Assigned::Other));
        assert_eq!(serde_json::to_value(Assigned::Document).unwrap(), json!("document"));
    }

    #[test]
    fn parses_tasks_page() {
        let json = r#"{
          "kind": "tasks#tasks",
          "etag": "\"x\"",
          "nextPageToken": "NEXT",
          "items": [
            {
              "kind": "tasks#task", "id": "a1", "etag": "\"e\"", "title": "우유 사기",
              "updated": "2026-12-14T09:00:00.000Z", "selfLink": "https://example.invalid",
              "position": "00000000000000000001", "notes": "2개",
              "status": "needsAction", "due": "2026-12-20T00:00:00.000Z",
              "links": [], "webViewLink": "https://example.invalid"
            },
            {
              "kind": "tasks#task", "id": "b2", "title": "",
              "position": "00000000000000000002", "parent": "a1",
              "status": "completed", "completed": "2026-12-15T01:02:03.000Z",
              "hidden": true, "notes": ""
            }
          ]
        }"#;
        let page: Page<RawTask> = serde_json::from_str(json).unwrap();
        assert_eq!(page.next_page_token.as_deref(), Some("NEXT"));
        let tasks: Vec<Task> = page.items.into_iter().map(Task::from).collect();

        assert_eq!(tasks[0].title, "우유 사기");
        assert_eq!(tasks[0].notes.as_deref(), Some("2개"));
        assert_eq!(tasks[0].due.as_deref(), Some("2026-12-20"));
        assert!(!tasks[0].completed);
        assert_eq!(tasks[0].completed_at, None);
        assert_eq!(
            tasks[0].updated.as_deref(),
            Some("2026-12-14T09:00:00.000Z")
        );

        assert_eq!(tasks[1].title, "");
        assert_eq!(tasks[1].notes, None, "빈 메모는 None");
        assert!(tasks[1].completed);
        assert_eq!(
            tasks[1].completed_at.as_deref(),
            Some("2026-12-15T01:02:03.000Z")
        );
        assert_eq!(tasks[1].parent.as_deref(), Some("a1"));
        assert!(tasks[1].hidden);
        assert!(!tasks[1].deleted);
    }

    #[test]
    fn parses_empty_page_without_items() {
        let page: Page<RawTask> =
            serde_json::from_str(r#"{"kind":"tasks#tasks","etag":"x"}"#).unwrap();
        assert!(page.items.is_empty());
        assert!(page.next_page_token.is_none());
    }

    #[test]
    fn parses_task_lists() {
        let json =
            r#"{"items":[{"id":"L1","title":"내 할 일","updated":"2026-12-01T00:00:00.000Z"}]}"#;
        let page: Page<RawTaskList> = serde_json::from_str(json).unwrap();
        let lists: Vec<TaskList> = page.items.into_iter().map(TaskList::from).collect();
        assert_eq!(
            lists,
            vec![TaskList {
                id: "L1".into(),
                title: "내 할 일".into(),
                updated: Some("2026-12-01T00:00:00.000Z".into()),
            }]
        );
    }

    #[test]
    fn completed_at_ignored_when_not_completed() {
        let raw: RawTask = serde_json::from_str(
            r#"{"id":"x","status":"needsAction","completed":"2026-12-15T01:02:03.000Z"}"#,
        )
        .unwrap();
        assert_eq!(Task::from(raw).completed_at, None);
    }

    #[test]
    fn due_date_conversion() {
        assert_eq!(
            due_to_date("2026-12-20T00:00:00.000Z").as_deref(),
            Some("2026-12-20")
        );
        assert_eq!(due_to_date("2026-12-20").as_deref(), Some("2026-12-20"));
        assert_eq!(due_to_date("garbage"), None);
        assert_eq!(
            date_to_due("2026-12-20").as_deref(),
            Some("2026-12-20T00:00:00.000Z")
        );
        assert_eq!(date_to_due("2026-12-20T00:00:00Z"), None);
    }

    #[test]
    fn date_validation() {
        assert!(is_valid_date("2024-02-29"));
        assert!(is_valid_date("2000-02-29"));
        assert!(!is_valid_date("1900-02-29"));
        assert!(!is_valid_date("2026-02-29"));
        assert!(!is_valid_date("2026-13-01"));
        assert!(!is_valid_date("2026-04-31"));
        assert!(!is_valid_date("2026-00-10"));
        assert!(!is_valid_date("2026-1-01"));
        assert!(!is_valid_date("2026/01/01"));
        assert!(!is_valid_date("+026-01-01"));
        assert!(!is_valid_date("２０２６-01-01"));
    }

    #[test]
    fn insert_body_shapes() {
        let b = insert_body(&NewTask {
            title: "  장보기 ".into(),
            notes: Some("  ".into()),
            due: Some("2026-12-24".into()),
        })
        .unwrap();
        assert_eq!(
            b,
            json!({"title": "장보기", "due": "2026-12-24T00:00:00.000Z"})
        );

        let b = insert_body(&NewTask {
            title: "a".into(),
            notes: Some("메모".into()),
            due: Some("".into()),
        })
        .unwrap();
        assert_eq!(b, json!({"title": "a", "notes": "메모"}));

        let e = insert_body(&NewTask {
            title: "  ".into(),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.code(), "invalid_input");
        let e = insert_body(&NewTask {
            title: "a".into(),
            due: Some("12/24".into()),
            ..Default::default()
        })
        .unwrap_err();
        assert_eq!(e.code(), "invalid_input");
    }

    #[test]
    fn edit_body_sends_only_changes_and_clears_with_null() {
        let body = |title: Option<&str>, notes: Option<&str>, due: Option<&str>| {
            edit_body(&TaskEdit {
                title: title.map(Into::into),
                notes: notes.map(Into::into),
                due: due.map(Into::into),
            })
        };
        assert_eq!(body(Some(" 장보기 "), None, None).unwrap(), json!({"title": "장보기"}));
        assert_eq!(
            body(None, Some("  "), Some("")).unwrap(),
            json!({"notes": null, "due": null})
        );
        assert_eq!(
            body(None, Some("둘\n셋"), Some("2026-12-24")).unwrap(),
            json!({"notes": "둘\n셋", "due": "2026-12-24T00:00:00.000Z"})
        );
        assert_eq!(body(Some(" "), None, None).unwrap_err().code(), "invalid_input");
        assert_eq!(body(None, None, Some("12/24")).unwrap_err().code(), "invalid_input");
    }

    /// `http::Api::send`가 본문 없는 204를 `null`로 바꿔 주므로 삭제의 응답 타입은 `()`로 충분하다.
    #[test]
    fn empty_reply_reads_as_unit() {
        assert!(serde_json::from_slice::<()>(b"null").is_ok());
    }

    #[test]
    fn status_patch_bodies() {
        assert_eq!(status_patch(true).to_string(), r#"{"status":"completed"}"#);
        let undo = status_patch(false);
        assert_eq!(undo["status"], "needsAction");
        assert!(undo.as_object().unwrap().contains_key("completed"));
        assert!(undo["completed"].is_null());
    }

    #[test]
    fn urls_encode_ids_and_options() {
        assert_eq!(
            lists_url(None).as_str(),
            "https://tasks.googleapis.com/tasks/v1/users/@me/lists?maxResults=100"
        );
        let opts = ListOptions {
            show_completed: true,
            show_hidden: true,
            show_deleted: false,
            updated_min: Some("2026-12-01T00:00:00.000Z".into()),
        };
        let url = tasks_url("ab/c?d", &opts, Some("tok+1"));
        assert_eq!(url.path(), "/tasks/v1/lists/ab%2Fc%3Fd/tasks");
        let q: Vec<(String, String)> = url.query_pairs().into_owned().collect();
        let get = |k: &str| q.iter().find(|(kk, _)| kk == k).map(|(_, v)| v.as_str());
        assert_eq!(get("maxResults"), Some("100"));
        assert_eq!(get("showCompleted"), Some("true"));
        assert_eq!(get("showHidden"), Some("true"));
        assert_eq!(get("showDeleted"), Some("false"));
        assert_eq!(get("showAssigned"), Some("true"));
        assert_eq!(get("updatedMin"), Some("2026-12-01T00:00:00.000Z"));
        assert_eq!(get("pageToken"), Some("tok+1"));

        assert_eq!(
            task_url("L", Some("T 1")).as_str(),
            "https://tasks.googleapis.com/tasks/v1/lists/L/tasks/T%201"
        );
        assert_eq!(task_url("L", None).path(), "/tasks/v1/lists/L/tasks");
    }

    #[test]
    fn sorts_parents_then_children() {
        let input = vec![
            task("c2", "00000000000000000002", Some("p1")),
            task("p2", "00000000000000000002", None),
            task("c1", "00000000000000000001", Some("p1")),
            task("p1", "00000000000000000001", None),
            // 상위가 결과에 없는 하위 → 최상위로
            task("orphan", "00000000000000000000", Some("gone")),
            task("c3", "00000000000000000001", Some("p2")),
        ];
        let ids: Vec<String> = sort_tasks(input).into_iter().map(|t| t.id).collect();
        assert_eq!(ids, ["orphan", "p1", "c1", "c2", "p2", "c3"]);
    }

    #[test]
    fn sort_keeps_deeper_nesting() {
        let input = vec![
            task("g", "00000000000000000001", Some("c")),
            task("c", "00000000000000000001", Some("p")),
            task("p", "00000000000000000001", None),
        ];
        let out = sort_tasks(input);
        assert_eq!(out.len(), 3);
        assert_eq!(out[0].id, "p");
    }
}
