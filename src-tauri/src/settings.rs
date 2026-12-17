//! 설정 파일(`app_config_dir/settings.json`). Rust가 알아야 하는 설정만 둔다.
//! 화면 쪽 선택(고른 목록·완료 펼침·배경)은 웹뷰 localStorage에 있다 (docs/DECISIONS.md).

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

use crate::placement::Placement;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub always_on_top: bool,
    /// 캘린더 위젯이 있으면 그 옆에 붙는다.
    pub dock_calendar: bool,
    /// 붙이기는 켜 두고 위젯만 끌어서 떼어 둔 상태. 캘린더 옆에 다시 놓으면 풀린다.
    pub apart: bool,
    /// 사용자가 마지막으로 놓은 자리. 모니터가 빠져 잠시 옮겨진 자리와 캘린더 옆에 붙은 자리는 저장하지 않는다.
    pub placement: Option<Placement>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            always_on_top: false,
            dock_calendar: true,
            apart: false,
            placement: None,
        }
    }
}

pub struct Store {
    path: Option<PathBuf>,
    current: Mutex<Settings>,
}

pub fn init(app: &AppHandle) {
    let path = app
        .path()
        .app_config_dir()
        .map(|dir| dir.join("settings.json"))
        .inspect_err(|e| log!("[settings] 설정 폴더를 찾지 못함: {e}"))
        .ok();
    let current = path.as_deref().map(load).unwrap_or_default();
    app.manage(Store {
        path,
        current: Mutex::new(current),
    });
}

pub fn get(app: &AppHandle) -> Settings {
    app.state::<Store>().current.lock().unwrap().clone()
}

/// 바꾸고 바로 파일에 쓴다. 쓰지 못해도 이번 실행 동안은 바뀐 값을 쓴다.
pub fn update(app: &AppHandle, change: impl FnOnce(&mut Settings)) {
    let store = app.state::<Store>();
    let mut current = store.current.lock().unwrap();
    let before = current.clone();
    change(&mut current);
    if *current == before {
        return;
    }
    if let Some(path) = &store.path
        && let Err(e) = save(path, &current)
    {
        log!("[settings] 저장 실패: {e}");
    }
}

/// 파일이 없거나 깨졌으면 기본값.
fn load(path: &Path) -> Settings {
    let Ok(text) = fs::read_to_string(path) else {
        return Settings::default();
    };
    serde_json::from_str(&text).unwrap_or_else(|e| {
        log!("[settings] 설정 파일을 읽지 못해 기본값을 씀: {e}");
        Settings::default()
    })
}

/// 쓰는 도중 꺼져도 파일이 깨지지 않게 옆에 쓴 뒤 바꿔 끼운다.
fn save(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(settings)?)?;
    fs::rename(&tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::placement::Rect;

    #[test]
    fn saves_and_loads_and_survives_bad_files() {
        let dir = std::env::temp_dir().join(format!("taskdock-test-{}", std::process::id()));
        let path = dir.join("settings.json");
        assert_eq!(load(&path), Settings::default(), "파일 없음");

        let want = Settings {
            always_on_top: true,
            dock_calendar: false,
            apart: true,
            placement: Some(Placement {
                x: -1200,
                y: 40,
                height: 700.0,
                monitor: r"\\.\DISPLAY2".into(),
                bounds: Rect::new(-1920, 0, 1920, 1080),
                scale: 1.25,
            }),
        };
        save(&path, &want).unwrap();
        save(&path, &want).unwrap(); // 덮어쓰기
        assert_eq!(load(&path), want);

        fs::write(&path, r#"{"always_on_top":true,"나중에 생긴 항목":1}"#).unwrap();
        assert!(load(&path).always_on_top, "모르는 항목은 무시");
        assert!(load(&path).dock_calendar && !load(&path).apart, "예전 파일에 없는 항목은 기본값");
        fs::write(&path, "{").unwrap();
        assert_eq!(load(&path), Settings::default(), "깨진 파일");
        fs::remove_dir_all(dir).unwrap();
    }
}
