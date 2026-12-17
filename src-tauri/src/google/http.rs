//! Google API 공통 HTTP: access token을 붙여 요청하고, 401이면 토큰을 버리고 갱신한 뒤 한 번 다시 시도한다.
//! Tasks·(나중에) Calendar 모듈은 이것만 쓰면 된다.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use reqwest::{Method, StatusCode};
use serde::Serialize;
use serde::de::DeserializeOwned;

use super::auth::Auth;
use super::error::{GoogleError, Result};

pub fn build_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(concat!("TaskDock/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build()
        .expect("HTTP client")
}

#[derive(serde::Deserialize)]
struct ErrorBody {
    error: ErrorDetail,
}

#[derive(serde::Deserialize)]
struct ErrorDetail {
    #[serde(default)]
    message: String,
}

pub struct Api {
    http: reqwest::Client,
    auth: Arc<Auth>,
    /// 마지막 요청이 실패했는지. 언제 다시 되기 시작했는지 로그에 남기는 데 쓴다.
    failing: AtomicBool,
}

impl Api {
    pub fn new(http: reqwest::Client, auth: Arc<Auth>) -> Self {
        Self { http, auth, failing: AtomicBool::new(false) }
    }

    pub async fn get<T: DeserializeOwned>(&self, url: &str) -> Result<T> {
        self.send(Method::GET, url, None::<&()>).await
    }

    /// JSON 본문(있으면)을 보내고 JSON 응답을 받는다. 본문 없는 응답(204)은 `null`로 해석한다.
    pub async fn send<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: Method,
        url: &str,
        body: Option<&B>,
    ) -> Result<T> {
        let result = self.request(method.clone(), url, body).await;
        // 주소에는 목록·할 일 id가 들어 있어 적지 않는다.
        match &result {
            Ok(_) if self.failing.swap(false, Ordering::SeqCst) => log!("[api] 다시 됨"),
            Ok(_) => {}
            Err(e) => {
                self.failing.store(true, Ordering::SeqCst);
                log!("[api] {method} 실패: {}", e.log_text());
            }
        }
        result
    }

    async fn request<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        method: Method,
        url: &str,
        body: Option<&B>,
    ) -> Result<T> {
        let mut retried = false;
        loop {
            let token = self.auth.access_token().await?;
            let mut req = self.http.request(method.clone(), url).bearer_auth(&token);
            if let Some(b) = body {
                req = req.json(b);
            }
            let resp = req.send().await?;
            let status = resp.status();

            if status == StatusCode::UNAUTHORIZED && !retried {
                // 서버 쪽에서 토큰이 무효화됨(만료 시각 전이라도): 버리고 갱신해서 한 번 더.
                log!("[api] 401: 토큰을 새로 받아 다시 시도");
                self.auth.invalidate(&token).await;
                retried = true;
                continue;
            }
            if status.is_success() {
                let bytes = resp.bytes().await?;
                let slice: &[u8] = if bytes.is_empty() { b"null" } else { &bytes };
                return serde_json::from_slice(slice)
                    .map_err(|e| GoogleError::Other(format!("응답 해석 실패: {e}")));
            }
            let message = resp
                .json::<ErrorBody>()
                .await
                .map(|b| b.error.message)
                .unwrap_or_default();
            return Err(GoogleError::Api {
                status: status.as_u16(),
                message,
            });
        }
    }
}
