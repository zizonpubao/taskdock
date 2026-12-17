//! Google 연동.
//!
//! 공통: `config`(클라이언트·엔드포인트·scope), `auth`(로그인·토큰 갱신), `loopback`(리디렉션 수신),
//! `store`(자격 증명 관리자), `http`(인증 붙인 요청 + 401 재시도), `error`.
//! API별: `tasks` (나중에 `calendar`).
//!
//! 토큰은 이 모듈 밖으로 나가지 않는다. 프런트에는 명령 결과(상태·할 일 데이터 등)만 보낸다.

mod auth;
mod config;
mod error;
mod http;
mod loopback;
mod store;
mod tasks;

use std::sync::Arc;

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

pub use auth::AuthStatus;
pub use error::GoogleError;
pub use tasks::{Task, TaskList};

pub struct Google {
    auth: Arc<auth::Auth>,
    api: http::Api,
}

/// 앱 시작 시 호출: 저장된 로그인을 불러오고, 백그라운드에서 유효한지 확인한다.
pub fn init(app: &AppHandle) {
    let client = http::build_client();
    let auth = Arc::new(auth::Auth::new(app.clone(), client.clone()));
    let api = http::Api::new(client, auth.clone());
    app.manage(Google {
        auth: auth.clone(),
        api,
    });
    tauri::async_runtime::spawn(async move { auth.check_saved_login().await });
}

#[tauri::command]
pub fn auth_status(google: State<'_, Google>) -> AuthStatus {
    google.auth.status()
}

#[tauri::command]
pub async fn auth_login(google: State<'_, Google>) -> Result<AuthStatus, GoogleError> {
    google.auth.login().await
}

#[tauri::command]
pub fn auth_cancel(google: State<'_, Google>) {
    google.auth.cancel_login();
}

#[tauri::command]
pub async fn auth_logout(google: State<'_, Google>) -> Result<AuthStatus, GoogleError> {
    google.auth.logout().await
}

#[derive(Serialize)]
pub struct VerifyResult {
    pub task_lists: usize,
}

/// 검증용: 실제로 Tasks API를 한 번 불러 본다 (필요하면 토큰 갱신·401 재시도가 일어남).
#[tauri::command]
pub async fn auth_verify(google: State<'_, Google>) -> Result<VerifyResult, GoogleError> {
    let task_lists = tasks::list_task_lists(&google.api).await?.len();
    Ok(VerifyResult { task_lists })
}

// ---------- Tasks (3단계). 프런트 인자는 camelCase(listId 등)로 넘어온다. ----------

/// 할 일 목록(tasklists) 전부.
#[tauri::command]
pub async fn tasks_lists(google: State<'_, Google>) -> Result<Vec<TaskList>, GoogleError> {
    tasks::list_task_lists(&google.api).await
}

/// 목록 안의 할 일. 옵션을 생략하면 완료·숨김 항목 포함, 삭제 항목 제외, 전체 기간.
#[tauri::command]
pub async fn tasks_list(
    google: State<'_, Google>,
    list_id: String,
    show_completed: Option<bool>,
    show_hidden: Option<bool>,
    show_deleted: Option<bool>,
    updated_min: Option<String>,
) -> Result<Vec<Task>, GoogleError> {
    let opts = tasks::ListOptions {
        show_completed: show_completed.unwrap_or(true),
        show_hidden: show_hidden.unwrap_or(true),
        show_deleted: show_deleted.unwrap_or(false),
        updated_min,
    };
    tasks::list_tasks(&google.api, &list_id, &opts).await
}

/// 할 일 추가 (목록 맨 위). `due`는 `"YYYY-MM-DD"`.
#[tauri::command]
pub async fn tasks_add(
    google: State<'_, Google>,
    list_id: String,
    title: String,
    notes: Option<String>,
    due: Option<String>,
) -> Result<Task, GoogleError> {
    let new = tasks::NewTask { title, notes, due };
    tasks::insert_task(&google.api, &list_id, &new).await
}

/// 완료 / 완료 취소.
#[tauri::command]
pub async fn tasks_set_completed(
    google: State<'_, Google>,
    list_id: String,
    task_id: String,
    completed: bool,
) -> Result<Task, GoogleError> {
    tasks::set_completed(&google.api, &list_id, &task_id, completed).await
}

/// 제목·메모·마감일 수정. 생략한 항목은 그대로 두고, 빈 글이면 그 항목을 지운다.
#[tauri::command]
pub async fn tasks_update(
    google: State<'_, Google>,
    list_id: String,
    task_id: String,
    title: Option<String>,
    notes: Option<String>,
    due: Option<String>,
) -> Result<Task, GoogleError> {
    let edit = tasks::TaskEdit { title, notes, due };
    tasks::update_task(&google.api, &list_id, &task_id, &edit).await
}

/// 삭제 (하위 할 일도 함께).
#[tauri::command]
pub async fn tasks_delete(
    google: State<'_, Google>,
    list_id: String,
    task_id: String,
) -> Result<(), GoogleError> {
    tasks::delete_task(&google.api, &list_id, &task_id).await
}

/// 개발용: 메모리의 access token을 만료("expire")시키거나 깨뜨려("corrupt") 갱신 경로를 시험한다.
#[cfg(debug_assertions)]
#[tauri::command]
pub async fn auth_debug_tamper(google: State<'_, Google>, mode: String) -> Result<(), GoogleError> {
    google.auth.debug_tamper(&mode).await
}
