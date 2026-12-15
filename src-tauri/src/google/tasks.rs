//! Google Tasks API. 2단계에서는 인증 확인용으로 목록 개수만 읽는다. 조회·추가·완료는 3단계에서 채운다.

use serde::Deserialize;

use super::error::Result;
use super::http::Api;

pub const BASE: &str = "https://tasks.googleapis.com/tasks/v1";

#[derive(Deserialize)]
struct TaskListsPage {
    #[serde(default)]
    items: Vec<serde_json::Value>,
}

/// 작업 목록 개수 (최대 100). 토큰이 실제로 Tasks API에 통하는지 확인하는 데 쓴다.
pub async fn count_task_lists(api: &Api) -> Result<usize> {
    let page: TaskListsPage = api
        .get(&format!("{BASE}/users/@me/lists?maxResults=100"))
        .await?;
    Ok(page.items.len())
}
