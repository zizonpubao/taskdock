//! OAuth 클라이언트 설정과 Google 엔드포인트.
//!
//! 클라이언트 ID·secret은 빌드할 때 `.env`에서 읽어 실행 파일에 넣는다(build.rs).
//! 설치형(데스크톱) 앱의 secret은 구글이 비밀로 취급하지 않는다. 그래도 로그·화면에는 내보내지 않는다.

pub const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
pub const REVOKE_URL: &str = "https://oauth2.googleapis.com/revoke";

/// 지금 요청하는 권한. 나중에 캘린더를 붙이면 여기에 추가하고, 저장된 scope와 비교해 재동의를 받는다.
pub const TASKS_SCOPE: &str = "https://www.googleapis.com/auth/tasks";
pub const SCOPES: &[&str] = &[TASKS_SCOPE];

pub struct Client {
    pub id: &'static str,
    pub secret: &'static str,
}

/// `.env` 없이 빌드했으면 None (로그인 비활성).
pub fn client() -> Option<Client> {
    let id = env!("TASKDOCK_GOOGLE_CLIENT_ID");
    let secret = env!("TASKDOCK_GOOGLE_CLIENT_SECRET");
    (!id.is_empty() && !secret.is_empty()).then_some(Client { id, secret })
}

pub fn scope_string() -> String {
    SCOPES.join(" ")
}
