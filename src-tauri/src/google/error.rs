//! Google 연동 공통 오류. 프런트에는 `code`(+ 짧은 설명)만 보낸다.
//! 어떤 변형에도 토큰·secret을 담지 않는다.

use std::fmt;

use serde::ser::SerializeStruct;
use serde::{Serialize, Serializer};

#[derive(Debug, Clone)]
pub enum GoogleError {
    /// 빌드에 클라이언트 ID·secret이 없음 (.env 미설정).
    NotConfigured,
    /// 로그인돼 있지 않음 (또는 갱신 실패로 로그아웃됨).
    SignedOut,
    /// 사용자가 동의 화면에서 거부했거나 로그인 취소.
    Cancelled,
    /// 로그인 대기 시간 초과.
    Timeout,
    /// 동의 화면에서 Tasks 권한을 체크 해제함.
    ScopeDenied,
    /// 네트워크 오류 (오프라인 등). 로그인 상태는 유지한다.
    Network(String),
    /// 자격 증명 관리자 오류.
    Store(String),
    /// Google이 돌려준 오류 (OAuth `error` 코드 또는 API 상태 코드와 메시지).
    Api { status: u16, message: String },
    /// 요청 전에 걸러낸 잘못된 입력. 값은 어느 항목인지(예: `title`, `due`).
    InvalidInput(String),
    Other(String),
}

impl GoogleError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::NotConfigured => "not_configured",
            Self::SignedOut => "signed_out",
            Self::Cancelled => "cancelled",
            Self::Timeout => "timeout",
            Self::ScopeDenied => "scope_denied",
            Self::Network(_) => "network",
            Self::Store(_) => "store",
            Self::Api { .. } => "api",
            Self::InvalidInput(_) => "invalid_input",
            Self::Other(_) => "other",
        }
    }

    /// 로그에 남길 글. 서버가 보낸 문장과 해석 오류에는 할 일 내용이 섞일 수 있어 빼고,
    /// 우리가 붙인 설명과 OAuth 오류 코드(`invalid_grant` 등)만 남긴다.
    pub fn log_text(&self) -> String {
        match self {
            Self::Network(m) | Self::Store(m) => format!("{}: {m}", self.code()),
            Self::Api { status, message } => {
                let oauth = !message.is_empty()
                    && message.chars().all(|c| c.is_ascii_lowercase() || c == '_');
                format!("api {status}{}", if oauth { format!(" {message}") } else { String::new() })
            }
            Self::Other(m) => format!("other: {}", m.split(':').next().unwrap_or_default()),
            _ => self.code().into(),
        }
    }

    fn detail(&self) -> Option<String> {
        match self {
            Self::Network(m) | Self::Store(m) | Self::InvalidInput(m) | Self::Other(m) => {
                Some(m.clone())
            }
            Self::Api { status, message } => Some(format!("{status} {message}")),
            _ => None,
        }
    }
}

impl fmt::Display for GoogleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.detail() {
            Some(d) => write!(f, "{}: {d}", self.code()),
            None => f.write_str(self.code()),
        }
    }
}

impl std::error::Error for GoogleError {}

impl Serialize for GoogleError {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        let mut st = s.serialize_struct("GoogleError", 2)?;
        st.serialize_field("code", self.code())?;
        st.serialize_field("detail", &self.detail())?;
        st.end()
    }
}

impl From<reqwest::Error> for GoogleError {
    fn from(e: reqwest::Error) -> Self {
        // reqwest 오류 메시지에는 URL이 들어갈 수 있지만 토큰은 본문/헤더로만 보내므로 포함되지 않는다.
        if e.is_decode() {
            Self::Other(format!("응답 해석 실패: {}", e.without_url()))
        } else {
            Self::Network(causes(&e.without_url()))
        }
    }
}

/// reqwest는 겉 메시지만으로는 이름 찾기 실패인지 시간 초과인지 알 수 없어 안쪽 원인까지 잇는다.
fn causes(e: &dyn std::error::Error) -> String {
    let mut text = e.to_string();
    let mut next = e.source();
    while let Some(inner) = next {
        text = format!("{text} ← {inner}");
        next = inner.source();
    }
    text
}

pub type Result<T> = std::result::Result<T, GoogleError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn log_text_drops_anything_the_server_or_parser_said() {
        let api = |status, message: &str| GoogleError::Api { status, message: message.into() }.log_text();
        assert_eq!(api(400, "invalid_grant"), "api 400 invalid_grant");
        assert_eq!(api(400, "Invalid value at 'title': 장보기"), "api 400");
        assert_eq!(api(503, ""), "api 503");
        let parse = GoogleError::Other("응답 해석 실패: invalid type: string \"장보기\"".into());
        assert_eq!(parse.log_text(), "other: 응답 해석 실패");
        assert_eq!(GoogleError::InvalidInput("title".into()).log_text(), "invalid_input");
    }
}
