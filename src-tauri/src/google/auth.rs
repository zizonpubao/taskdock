//! OAuth 2.0 (설치형 앱): 루프백 + PKCE 로그인, refresh token 보관, access token 자동 갱신.
//!
//! - refresh token: 자격 증명 관리자(`store`)와 이 구조체의 메모리에만 있다.
//! - access token: 메모리에만 있고, 만료 1분 전부터는 쓰기 전에 갱신한다.
//! - 갱신이 `invalid_grant`(권한 취소·만료)로 실패하면 저장된 토큰을 지우고 로그아웃 상태로 돌린다.
//!   네트워크 오류는 로그인 상태를 유지한다 (오프라인에서 켜도 로그아웃되지 않게).
//! - 프런트에는 상태(`AuthStatus`)만 보낸다. 토큰은 절대 넘기지 않는다.

use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use reqwest::Url;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, Emitter};
use tauri_plugin_opener::OpenerExt;
use tokio::sync::{Mutex, oneshot};

use super::config::{self, AUTH_URL, REVOKE_URL, TASKS_SCOPE, TOKEN_URL};
use super::error::{GoogleError, Result};
use super::loopback;
use super::store::{self, Saved};

/// 브라우저에서 로그인을 끝낼 때까지 기다리는 최대 시간.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(5 * 60);
/// 만료 직전 토큰으로 요청하다 실패하지 않도록 이만큼 일찍 갱신한다.
const EXPIRY_MARGIN: Duration = Duration::from_secs(60);
/// 상태가 바뀔 때 프런트로 보내는 이벤트.
pub const STATUS_EVENT: &str = "auth-status";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AuthState {
    SignedOut,
    SigningIn,
    SignedIn,
}

/// 프런트에 보내는 상태. 토큰은 담지 않는다.
#[derive(Clone, Debug, Serialize)]
pub struct AuthStatus {
    pub state: AuthState,
    /// 빌드에 OAuth 클라이언트가 들어 있는지 (.env 설정 여부).
    pub configured: bool,
    /// 마지막으로 실패한 이유 (로그인 실패, 갱신 실패로 로그아웃 등).
    pub error: Option<GoogleError>,
}

struct AccessToken {
    token: String,
    expires_at: Instant,
}

impl AccessToken {
    fn new(token: String, expires_in: u64) -> Self {
        Self {
            token,
            expires_at: Instant::now() + Duration::from_secs(expires_in),
        }
    }

    fn is_fresh(&self) -> bool {
        self.expires_at > Instant::now() + EXPIRY_MARGIN
    }
}

struct Session {
    refresh_token: String,
    scope: String,
    access: Option<AccessToken>,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
    refresh_token: Option<String>,
    scope: Option<String>,
}

#[derive(Deserialize)]
struct OAuthErrorBody {
    error: String,
}

pub struct Auth {
    app: AppHandle,
    http: reqwest::Client,
    /// tokio Mutex: 갱신 요청이 동시에 여러 번 나가지 않게 갱신 중에는 잡고 있는다.
    session: Mutex<Option<Session>>,
    status: StdMutex<AuthStatus>,
    /// 진행 중인 로그인의 취소 신호.
    cancel: StdMutex<Option<oneshot::Sender<()>>>,
    /// 로그인 시도 번호. 취소된 이전 시도가 새 시도의 상태를 덮어쓰지 않게 한다.
    login_gen: AtomicU64,
}

impl Auth {
    pub fn new(app: AppHandle, http: reqwest::Client) -> Self {
        let (session, state, error) = match store::load() {
            Ok(Some(saved)) => (
                Some(Session {
                    refresh_token: saved.refresh_token,
                    scope: saved.scope,
                    access: None,
                }),
                AuthState::SignedIn,
                None,
            ),
            Ok(None) => (None, AuthState::SignedOut, None),
            Err(e) => {
                eprintln!("[auth] 자격 증명 읽기 실패: {e}");
                (None, AuthState::SignedOut, Some(e))
            }
        };
        Self {
            app,
            http,
            session: Mutex::new(session),
            status: StdMutex::new(AuthStatus {
                state,
                configured: config::client().is_some(),
                error,
            }),
            cancel: StdMutex::new(None),
            login_gen: AtomicU64::new(0),
        }
    }

    pub fn status(&self) -> AuthStatus {
        self.status.lock().unwrap().clone()
    }

    fn set_status(&self, state: AuthState, error: Option<GoogleError>) {
        let status = {
            let mut s = self.status.lock().unwrap();
            s.state = state;
            s.error = error;
            s.clone()
        };
        let _ = self.app.emit(STATUS_EVENT, status);
    }

    /// 시작할 때 저장된 refresh token이 아직 유효한지 한 번 확인한다 (권한이 취소됐으면 로그아웃).
    /// 결과를 기다리지 않는다. 오프라인이면 그대로 로그인 상태로 둔다.
    pub async fn check_saved_login(&self) {
        if self.status().state != AuthState::SignedIn {
            return;
        }
        if let Err(e) = self.access_token().await {
            eprintln!("[auth] 시작 시 토큰 확인 실패: {}", e.code());
        }
    }

    // ---------- 로그인 ----------

    /// 시스템 브라우저로 동의 화면을 열고, 루프백으로 돌아온 코드를 토큰으로 바꿔 저장한다.
    pub async fn login(&self) -> Result<AuthStatus> {
        let client = config::client().ok_or(GoogleError::NotConfigured)?;
        if self.status().state == AuthState::SignedIn {
            return Ok(self.status());
        }

        let (tx, rx) = oneshot::channel();
        let generation = {
            let mut cancel = self.cancel.lock().unwrap();
            if let Some(old) = cancel.replace(tx) {
                let _ = old.send(());
            }
            self.login_gen.fetch_add(1, Ordering::SeqCst) + 1
        };
        self.set_status(AuthState::SigningIn, None);

        let result = self.login_flow(&client, rx).await;

        if self.login_gen.load(Ordering::SeqCst) != generation {
            // 더 새로운 로그인 시도가 시작됨: 상태는 그쪽이 관리한다.
            return result.map(|()| self.status());
        }
        self.cancel.lock().unwrap().take();
        match &result {
            Ok(()) => {
                eprintln!("[auth] 로그인 완료");
                self.set_status(AuthState::SignedIn, None);
            }
            Err(e) => {
                eprintln!("[auth] 로그인 실패: {}", e.code());
                self.set_status(AuthState::SignedOut, Some(e.clone()));
            }
        }
        result.map(|()| self.status())
    }

    /// 진행 중인 로그인을 취소한다 (브라우저 탭을 닫아 버린 경우 등).
    pub fn cancel_login(&self) {
        if let Some(tx) = self.cancel.lock().unwrap().take() {
            let _ = tx.send(());
        }
    }

    async fn login_flow(
        &self,
        client: &config::Client,
        cancel: oneshot::Receiver<()>,
    ) -> Result<()> {
        let listener = loopback::bind().await?;
        let redirect_uri = listener.redirect_uri.clone();

        // PKCE (RFC 7636): verifier는 32바이트 난수 → base64url 43자, challenge = S256(verifier).
        let verifier = random_token(32)?;
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let state = random_token(16)?;

        let scope = config::scope_string();
        let url = Url::parse_with_params(
            AUTH_URL,
            [
                ("client_id", client.id),
                ("redirect_uri", redirect_uri.as_str()),
                ("response_type", "code"),
                ("scope", scope.as_str()),
                ("code_challenge", challenge.as_str()),
                ("code_challenge_method", "S256"),
                ("state", state.as_str()),
                // refresh token을 받기 위해 offline, 재로그인 때도 refresh token을 다시 받기 위해 consent.
                ("access_type", "offline"),
                ("prompt", "consent"),
            ],
        )
        .map_err(|e| GoogleError::Other(e.to_string()))?;

        self.app
            .opener()
            .open_url(url.as_str(), None::<&str>)
            .map_err(|e| GoogleError::Other(format!("브라우저 열기 실패: {e}")))?;

        let code = tokio::select! {
            r = listener.wait_for_code(&state) => r?,
            _ = cancel => return Err(GoogleError::Cancelled),
            _ = tokio::time::sleep(LOGIN_TIMEOUT) => return Err(GoogleError::Timeout),
        };

        let tokens = self
            .token_request(&[
                ("grant_type", "authorization_code"),
                ("code", &code),
                ("code_verifier", &verifier),
                ("redirect_uri", &redirect_uri),
                ("client_id", client.id),
                ("client_secret", client.secret),
            ])
            .await?;

        // 동의 화면에서 권한 체크를 해제할 수 있다 (세분화된 동의). Tasks 권한이 없으면 쓸 수 없으므로 되돌린다.
        let granted = tokens.scope.clone().unwrap_or_default();
        if !granted.split_whitespace().any(|s| s == TASKS_SCOPE) {
            let token = tokens.refresh_token.unwrap_or(tokens.access_token);
            self.revoke_in_background(token);
            return Err(GoogleError::ScopeDenied);
        }
        let Some(refresh_token) = tokens.refresh_token else {
            return Err(GoogleError::Other("refresh token을 받지 못함".into()));
        };

        store::save(&Saved {
            refresh_token: refresh_token.clone(),
            scope: granted.clone(),
        })?;
        *self.session.lock().await = Some(Session {
            refresh_token,
            scope: granted,
            access: Some(AccessToken::new(tokens.access_token, tokens.expires_in)),
        });
        Ok(())
    }

    // ---------- access token ----------

    /// 유효한 access token을 돌려준다. 만료가 가까우면 refresh token으로 갱신한다.
    pub async fn access_token(&self) -> Result<String> {
        let mut guard = self.session.lock().await;
        let Some(session) = guard.as_mut() else {
            return Err(GoogleError::SignedOut);
        };
        if let Some(access) = &session.access
            && access.is_fresh()
        {
            return Ok(access.token.clone());
        }

        let client = config::client().ok_or(GoogleError::NotConfigured)?;
        let result = self
            .token_request(&[
                ("grant_type", "refresh_token"),
                ("refresh_token", &session.refresh_token),
                ("client_id", client.id),
                ("client_secret", client.secret),
            ])
            .await;

        match result {
            Ok(tokens) => {
                // 보통 갱신 응답에는 refresh token이 없다. 새로 오면 바꿔 저장한다.
                if let Some(rt) = tokens.refresh_token
                    && rt != session.refresh_token
                {
                    session.refresh_token = rt;
                    let saved = Saved {
                        refresh_token: session.refresh_token.clone(),
                        scope: session.scope.clone(),
                    };
                    if let Err(e) = store::save(&saved) {
                        eprintln!("[auth] 새 refresh token 저장 실패: {}", e.code());
                    }
                }
                eprintln!("[auth] access token 갱신 (유효 {}초)", tokens.expires_in);
                let token = tokens.access_token.clone();
                session.access = Some(AccessToken::new(tokens.access_token, tokens.expires_in));
                Ok(token)
            }
            Err(GoogleError::Api { message, .. }) if message == "invalid_grant" => {
                // 사용자가 권한을 취소했거나 refresh token이 만료됨: 로그아웃 상태로 돌린다.
                eprintln!("[auth] refresh token이 더 이상 유효하지 않음 → 로그아웃");
                *guard = None;
                if let Err(e) = store::delete() {
                    eprintln!("[auth] 저장된 토큰 삭제 실패: {}", e.code());
                }
                self.set_status(AuthState::SignedOut, Some(GoogleError::SignedOut));
                Err(GoogleError::SignedOut)
            }
            Err(e) => Err(e),
        }
    }

    /// API가 401을 돌려주면 호출: 이 access token을 버려 다음 요청 때 갱신되게 한다.
    pub async fn invalidate(&self, token: &str) {
        if let Some(session) = self.session.lock().await.as_mut()
            && session.access.as_ref().is_some_and(|a| a.token == token)
        {
            session.access = None;
        }
    }

    // ---------- 로그아웃 ----------

    /// 저장된 토큰을 지우고, 구글 쪽 권한도 취소(revoke)한다 (실패해도 로컬은 로그아웃).
    pub async fn logout(&self) -> Result<AuthStatus> {
        self.cancel_login();
        let old = self.session.lock().await.take();
        let result = store::delete();
        self.set_status(AuthState::SignedOut, result.as_ref().err().cloned());
        if let Some(session) = old {
            self.revoke_in_background(session.refresh_token);
        }
        eprintln!("[auth] 로그아웃");
        result.map(|()| self.status())
    }

    fn revoke_in_background(&self, token: String) {
        let http = self.http.clone();
        tauri::async_runtime::spawn(async move {
            let result = http.post(REVOKE_URL).form(&[("token", token)]).send().await;
            if let Err(e) = result {
                eprintln!("[auth] 권한 취소 요청 실패: {}", GoogleError::from(e).code());
            }
        });
    }

    // ---------- 공통 ----------

    /// 토큰 엔드포인트 호출. 실패하면 OAuth `error` 코드(예: invalid_grant)를 `Api.message`에 담는다.
    /// 응답 본문(토큰 포함)은 로그에 남기지 않는다.
    async fn token_request(&self, form: &[(&str, &str)]) -> Result<TokenResponse> {
        let resp = self.http.post(TOKEN_URL).form(form).send().await?;
        let status = resp.status();
        if status.is_success() {
            return Ok(resp.json::<TokenResponse>().await?);
        }
        let message = resp
            .json::<OAuthErrorBody>()
            .await
            .map(|b| b.error)
            .unwrap_or_default();
        Err(GoogleError::Api {
            status: status.as_u16(),
            message,
        })
    }

    /// 개발용: 갱신·401 재시도 경로를 바로 시험하기 위해 메모리의 access token을 조작한다.
    #[cfg(debug_assertions)]
    pub async fn debug_tamper(&self, mode: &str) -> Result<()> {
        let mut guard = self.session.lock().await;
        let session = guard.as_mut().ok_or(GoogleError::SignedOut)?;
        match mode {
            // 만료된 것으로 표시 → 다음 요청 전에 갱신.
            "expire" => {
                if let Some(a) = session.access.as_mut() {
                    a.expires_at = Instant::now();
                }
            }
            // 잘못된 토큰을 유효한 것처럼 둠 → API가 401 → 버리고 갱신 후 재시도.
            "corrupt" => {
                session.access = Some(AccessToken::new("invalid-token-for-test".into(), 3600));
            }
            _ => return Err(GoogleError::Other(format!("unknown mode {mode}"))),
        }
        Ok(())
    }
}

fn random_token(bytes: usize) -> Result<String> {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).map_err(|e| GoogleError::Other(format!("난수 생성 실패: {e}")))?;
    Ok(URL_SAFE_NO_PAD.encode(buf))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_verifier_is_valid_length() {
        let v = random_token(32).unwrap();
        assert_eq!(v.len(), 43);
        assert!(v.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    }

    #[test]
    fn pkce_challenge_matches_rfc_example() {
        // RFC 7636 부록 B의 예시 값.
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        assert_eq!(challenge, "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
    }
}
