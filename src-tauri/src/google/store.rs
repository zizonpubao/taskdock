//! refresh token 저장소: Windows 자격 증명 관리자(일반 자격 증명)에만 둔다.
//! 평문 파일·로그에 쓰지 않는다. access token은 메모리에만 있다.

use serde::{Deserialize, Serialize};

#[cfg_attr(not(windows), allow(unused_imports))]
use super::error::{GoogleError, Result};

/// 자격 증명 관리자에 저장하는 내용.
#[derive(Serialize, Deserialize)]
pub struct Saved {
    pub refresh_token: String,
    /// 동의받은 권한(공백 구분). 나중에 캘린더 권한이 추가되면 재동의가 필요한지 판단하는 데 쓴다.
    pub scope: String,
}

#[cfg(windows)]
mod imp {
    use std::collections::HashMap;
    use std::sync::{Arc, OnceLock};

    use keyring_core::{CredentialStore, Entry, Error as KeyError};

    use super::{GoogleError, Result, Saved};

    /// 자격 증명 관리자에 보이는 이름. identifier(`com.taskdock.widget`, 가칭)를 바꾸면 이 항목도 옮겨야 한다.
    const TARGET: &str = "com.taskdock.widget/google";
    const SERVICE: &str = "com.taskdock.widget";
    const USER: &str = "google";

    fn store() -> Result<&'static Arc<CredentialStore>> {
        static STORE: OnceLock<std::result::Result<Arc<CredentialStore>, String>> = OnceLock::new();
        STORE
            .get_or_init(|| {
                windows_native_keyring_store::Store::new()
                    .map(|s| s as Arc<CredentialStore>)
                    .map_err(|e| e.to_string())
            })
            .as_ref()
            .map_err(|e| GoogleError::Store(e.clone()))
    }

    fn entry() -> Result<Entry> {
        // Local: 이 PC에만 저장 (도메인 계정 로밍 안 함).
        let mods = HashMap::from([("target", TARGET), ("persistence", "Local")]);
        Entry::new_in_store_with_modifiers(store()?, SERVICE, USER, &mods)
            .map_err(|e| GoogleError::Store(e.to_string()))
    }

    pub fn load() -> Result<Option<Saved>> {
        match entry()?.get_password() {
            Ok(json) => match serde_json::from_str::<Saved>(&json) {
                Ok(saved) => Ok(Some(saved)),
                // 형식이 깨졌으면 없는 것으로 본다 (다시 로그인).
                Err(_) => Ok(None),
            },
            Err(KeyError::NoEntry) => Ok(None),
            Err(e) => Err(GoogleError::Store(e.to_string())),
        }
    }

    pub fn save(saved: &Saved) -> Result<()> {
        let json = serde_json::to_string(saved).map_err(|e| GoogleError::Other(e.to_string()))?;
        entry()?
            .set_password(&json)
            .map_err(|e| GoogleError::Store(e.to_string()))
    }

    pub fn delete() -> Result<()> {
        match entry()?.delete_credential() {
            Ok(()) | Err(KeyError::NoEntry) => Ok(()),
            Err(e) => Err(GoogleError::Store(e.to_string())),
        }
    }
}

#[cfg(not(windows))]
mod imp {
    //! 대상은 Windows뿐이다. 다른 OS에서는 저장하지 않는다(매번 로그인).
    use super::{Result, Saved};

    pub fn load() -> Result<Option<Saved>> {
        Ok(None)
    }
    pub fn save(_: &Saved) -> Result<()> {
        Ok(())
    }
    pub fn delete() -> Result<()> {
        Ok(())
    }
}

pub use imp::{delete, load, save};
