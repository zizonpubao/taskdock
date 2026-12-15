//! Google 연동.
//!
//! 공통: `config`(클라이언트·엔드포인트·scope), `auth`(로그인·토큰 갱신), `loopback`(리디렉션 수신),
//! `store`(자격 증명 관리자), `http`(인증 붙인 요청 + 401 재시도), `error`.
//! API별: `tasks` (나중에 `calendar`).
//!
//! 토큰은 이 모듈 밖으로 나가지 않는다. 프런트에는 명령 결과(상태·개수 등)만 보낸다.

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
    let task_lists = tasks::count_task_lists(&google.api).await?;
    Ok(VerifyResult { task_lists })
}

/// 개발용: 메모리의 access token을 만료("expire")시키거나 깨뜨려("corrupt") 갱신 경로를 시험한다.
#[cfg(debug_assertions)]
#[tauri::command]
pub async fn auth_debug_tamper(google: State<'_, Google>, mode: String) -> Result<(), GoogleError> {
    google.auth.debug_tamper(&mode).await
}
