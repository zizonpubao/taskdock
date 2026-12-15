//! 루프백 리디렉션 수신: 127.0.0.1 임의 포트에서 브라우저가 돌려보내는 `?code=...&state=...`를 한 번 받는다.

use std::time::Duration;

use reqwest::Url;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

use super::error::{GoogleError, Result};
use crate::strings;

/// 한 연결에서 요청 헤더를 읽는 최대 시간·크기.
const READ_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_REQUEST: usize = 16 * 1024;

pub struct Listener {
    inner: TcpListener,
    pub redirect_uri: String,
}

pub async fn bind() -> Result<Listener> {
    // IPv4 루프백만 연다 (외부에서 접속 불가). 포트는 OS가 고른다.
    let inner = TcpListener::bind(("127.0.0.1", 0))
        .await
        .map_err(|e| GoogleError::Other(format!("루프백 포트 열기 실패: {e}")))?;
    let port = inner
        .local_addr()
        .map_err(|e| GoogleError::Other(e.to_string()))?
        .port();
    Ok(Listener {
        inner,
        redirect_uri: format!("http://127.0.0.1:{port}/"),
    })
}

enum Outcome {
    Code(String),
    Error(String),
    /// favicon 요청, state 불일치 등: 무시하고 계속 기다린다.
    Ignore,
}

impl Listener {
    /// 올바른 state를 가진 리디렉션이 올 때까지 기다리고 인가 코드를 돌려준다.
    pub async fn wait_for_code(self, expected_state: &str) -> Result<String> {
        loop {
            let (stream, _) = self
                .inner
                .accept()
                .await
                .map_err(|e| GoogleError::Other(format!("루프백 연결 실패: {e}")))?;
            match handle(stream, expected_state).await {
                Outcome::Code(code) => return Ok(code),
                Outcome::Error(err) if err == "access_denied" => return Err(GoogleError::Cancelled),
                Outcome::Error(err) => {
                    return Err(GoogleError::Api { status: 400, message: err });
                }
                Outcome::Ignore => continue,
            }
        }
    }
}

async fn handle(mut stream: TcpStream, expected_state: &str) -> Outcome {
    let Ok(Some(target)) = tokio::time::timeout(READ_TIMEOUT, read_target(&mut stream))
        .await
        .map_err(|_| ())
    else {
        return Outcome::Ignore;
    };

    let outcome = parse_target(&target, expected_state);
    let (status, title, body) = match &outcome {
        Outcome::Code(_) => ("200 OK", strings::LOGIN_DONE_TITLE, strings::LOGIN_DONE_BODY),
        Outcome::Error(_) => ("200 OK", strings::LOGIN_FAILED_TITLE, strings::LOGIN_FAILED_BODY),
        Outcome::Ignore => ("404 Not Found", strings::LOGIN_FAILED_TITLE, ""),
    };
    let html = format!(
        "<!doctype html><html lang=\"ko\"><head><meta charset=\"utf-8\"><title>{title}</title></head>\
         <body style=\"font-family:'Segoe UI','Malgun Gothic',sans-serif;padding:48px;text-align:center\">\
         <h2>{title}</h2><p>{body}</p></body></html>"
    );
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\n\
         Cache-Control: no-store\r\nConnection: close\r\n\r\n{html}",
        html.len()
    );
    let _ = stream.write_all(response.as_bytes()).await;
    let _ = stream.shutdown().await;
    outcome
}

/// 요청 줄(`GET /?code=... HTTP/1.1`)의 대상 경로만 읽는다.
async fn read_target(stream: &mut TcpStream) -> Option<String> {
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 2048];
    loop {
        let n = stream.read(&mut chunk).await.ok()?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() > MAX_REQUEST {
            break;
        }
    }
    let text = String::from_utf8_lossy(&buf);
    let line = text.lines().next()?;
    let mut parts = line.split_whitespace();
    (parts.next()? == "GET").then_some(())?;
    parts.next().map(str::to_string)
}

fn parse_target(target: &str, expected_state: &str) -> Outcome {
    let Ok(url) = Url::parse(&format!("http://127.0.0.1{target}")) else {
        return Outcome::Ignore;
    };
    if url.path() != "/" {
        return Outcome::Ignore;
    }
    let mut code = None;
    let mut error = None;
    let mut state = None;
    for (k, v) in url.query_pairs() {
        match k.as_ref() {
            "code" => code = Some(v.into_owned()),
            "error" => error = Some(v.into_owned()),
            "state" => state = Some(v.into_owned()),
            _ => {}
        }
    }
    // state가 다르면 이 로그인 시도에서 온 응답이 아니다 (CSRF 방지). 무시하고 계속 기다린다.
    if state.as_deref() != Some(expected_state) {
        return Outcome::Ignore;
    }
    match (code, error) {
        (_, Some(err)) => Outcome::Error(err),
        (Some(code), None) if !code.is_empty() => Outcome::Code(code),
        _ => Outcome::Ignore,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_code_with_matching_state() {
        match parse_target("/?state=abc&code=4%2F0Ab&scope=x", "abc") {
            Outcome::Code(c) => assert_eq!(c, "4/0Ab"),
            _ => panic!("expected code"),
        }
    }

    #[test]
    fn ignores_wrong_state_and_other_paths() {
        assert!(matches!(parse_target("/?state=zzz&code=1", "abc"), Outcome::Ignore));
        assert!(matches!(parse_target("/favicon.ico", "abc"), Outcome::Ignore));
    }

    #[test]
    fn reports_denied() {
        match parse_target("/?error=access_denied&state=abc", "abc") {
            Outcome::Error(e) => assert_eq!(e, "access_denied"),
            _ => panic!("expected error"),
        }
    }
}
