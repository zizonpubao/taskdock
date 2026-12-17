//! 로그 파일(`app_log_dir/taskdock.log`). 릴리스 빌드에는 콘솔이 없으므로 원인 파악은 이 파일로 한다.
//!
//! 우리가 `log!`로 적은 줄만 들어간다. 다른 크레이트의 로그는 받지 않는다(요청 주소 등이 섞이지 않게).
//! 토큰·client secret·할 일 내용·목록 이름은 절대 적지 않는다. 구글 쪽 오류는 `GoogleError::log_text`로,
//! 화면 쪽에서 오는 것은 `UiEvent`로만 받아 자유로운 글이 들어올 길을 막는다.

use std::fmt::Arguments;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Deserialize;
use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

/// 이만큼 차면 `taskdock.old.log`로 넘기고 새로 쓴다. 파일은 두 개까지만 남는다.
const MAX_BYTES: u64 = 512 * 1024;

static LOG: Mutex<Option<LogFile>> = Mutex::new(None);

/// `eprintln!`처럼 쓴다. 줄 앞에 `[분류]`를 붙인다.
macro_rules! log {
    ($($arg:tt)*) => { $crate::logfile::write(format_args!($($arg)*)) };
}

/// 다른 것보다 먼저 부른다. 실패해도 앱은 그대로 돈다.
pub fn init(app: &AppHandle) {
    match app.path().app_log_dir().map(|dir| LogFile::open(&dir, MAX_BYTES)) {
        Ok(Ok(file)) => *LOG.lock().unwrap() = Some(file),
        Ok(Err(e)) => eprintln!("[app] 로그 파일을 열지 못함: {e}"),
        Err(e) => eprintln!("[app] 로그 폴더를 찾지 못함: {e}"),
    }
    let build = if cfg!(debug_assertions) { "개발" } else { "릴리스" };
    log!("[app] 시작 {} ({build} 빌드)", app.package_info().version);

    // 릴리스 빌드는 패닉이 나면 바로 꺼진다. 메시지에는 다루던 글이 들어갈 수 있어 위치만 남긴다.
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(at) = info.location() {
            log!("[app] 오류로 꺼짐: {}:{}", short_path(at.file()), at.line());
        }
        default(info);
    }));
}

pub fn write(line: Arguments) {
    if cfg!(debug_assertions) {
        eprintln!("{line}");
    }
    // 로그를 쓰는 도중에 난 패닉이면 잠금을 기다리다 멈추므로, 패닉 중에는 기다리지 않는다.
    let guard = if std::thread::panicking() { LOG.try_lock().ok() } else { LOG.lock().ok() };
    if let Some(mut guard) = guard
        && let Some(file) = guard.as_mut()
    {
        let _ = file.push(&now(), &line.to_string());
    }
}

/// 탐색기로 로그 폴더를 연다.
pub fn open_folder(app: &AppHandle) {
    log!("[app] 로그 폴더 열기");
    let opened = (app.path().app_log_dir().map_err(|e| e.to_string())).and_then(|dir| {
        let dir = dir.to_string_lossy().into_owned();
        app.opener().open_path(dir, None::<&str>).map_err(|e| e.to_string())
    });
    if let Err(e) = opened {
        log!("[app] 로그 폴더를 열지 못함: {e}");
    }
}

struct LogFile {
    path: PathBuf,
    file: File,
    size: u64,
    max: u64,
    /// 같은 줄이 이어지면(인터넷이 끊긴 동안 등) 한 번만 쓰고 횟수를 센다.
    last: String,
    repeats: u32,
    last_at: String,
}

impl LogFile {
    fn open(dir: &Path, max: u64) -> io::Result<Self> {
        fs::create_dir_all(dir)?;
        let path = dir.join("taskdock.log");
        let file = append(&path)?;
        let size = file.metadata()?.len();
        Ok(Self { path, file, size, max, last: String::new(), repeats: 0, last_at: String::new() })
    }

    fn push(&mut self, at: &str, line: &str) -> io::Result<()> {
        if line == self.last {
            self.repeats += 1;
            self.last_at = at.into();
            return Ok(());
        }
        if self.repeats > 0 {
            let (n, until) = (self.repeats, std::mem::take(&mut self.last_at));
            self.repeats = 0;
            self.put(&until, &format!("  ↑ 같은 줄이 {n}번 더"))?;
        }
        self.last = line.into();
        self.put(at, line)
    }

    fn put(&mut self, at: &str, line: &str) -> io::Result<()> {
        // 오류 메시지에 줄바꿈이 있어도 한 줄로 남긴다.
        let text = format!("{at} {}\r\n", line.replace(['\r', '\n'], " "));
        if self.size > 0 && self.size + text.len() as u64 > self.max {
            self.rotate()?;
        }
        self.file.write_all(text.as_bytes())?;
        self.size += text.len() as u64;
        Ok(())
    }

    fn rotate(&mut self) -> io::Result<()> {
        // 누가 파일을 열어 두어 이름을 못 바꾸면 비우고 이어 쓴다. 크기 제한이 먼저다.
        if fs::rename(&self.path, self.path.with_extension("old.log")).is_ok() {
            self.file = append(&self.path)?;
        } else {
            self.file.set_len(0)?;
        }
        self.size = 0;
        Ok(())
    }
}

fn append(path: &Path) -> io::Result<File> {
    OpenOptions::new().create(true).append(true).open(path)
}

#[cfg(windows)]
fn now() -> String {
    let t = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

#[cfg(not(windows))]
fn now() -> String {
    String::new()
}

/// 크레이트 소스 경로에는 사용자 폴더 이름이 들어 있으므로 끝부분만 쓴다.
fn short_path(path: &str) -> String {
    let parts: Vec<&str> = path.split(['/', '\\']).collect();
    parts[parts.len().saturating_sub(3)..].join("/")
}

// ---- 화면 쪽에서만 아는 일 ----

/// 화면이 남길 수 있는 것은 이것뿐이다.
#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum UiEvent {
    /// 목록과 할 일을 전부 새로 받음. 적어도 30분마다 있어야 하므로 새로고침이 멈췄는지 알 수 있다.
    Loaded,
    /// 응답을 못 받은 추가가 서버에는 저장돼 있었음.
    AddFound,
    /// 화면 코드의 오류. 메시지는 받지 않는다(다루던 글이 들어갈 수 있다).
    Error { name: String, at: String },
}

#[tauri::command]
pub fn log_ui(event: UiEvent) {
    match event {
        UiEvent::Loaded => log!("[sync] 전부 새로 받음"),
        UiEvent::AddFound => log!("[sync] 응답을 못 받은 추가가 저장돼 있음을 확인"),
        UiEvent::Error { name, at } => log!("[ui] 화면 오류: {} ({})", code_only(&name), code_only(&at)),
    }
}

/// 오류 이름과 파일 위치에 쓰이는 글자만 남긴다.
fn code_only(s: &str) -> String {
    let allowed = |c: &char| c.is_ascii_alphanumeric() || "._-:/".contains(*c);
    s.chars().filter(allowed).take(80).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("taskdock-log-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn keeps_two_files_within_the_limit() {
        let dir = temp("rotate");
        let mut log = LogFile::open(&dir, 200).unwrap();
        for i in 0..50 {
            log.push("12:00:00", &format!("[test] {i}")).unwrap();
        }
        drop(log);
        let mut log = LogFile::open(&dir, 200).unwrap(); // 다시 켜면 이어 쓴다.
        log.push("12:00:01", "[test] 끝").unwrap();

        let mut names: Vec<_> = (fs::read_dir(&dir).unwrap())
            .map(|f| f.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, ["taskdock.log", "taskdock.old.log"]);
        for name in &names {
            assert!(fs::metadata(dir.join(name)).unwrap().len() <= 200, "{name}");
        }
        let text = ["taskdock.old.log", "taskdock.log"].map(|f| fs::read_to_string(dir.join(f)).unwrap()).concat();
        let tail = "12:00:00 [test] 48\r\n12:00:00 [test] 49\r\n12:00:01 [test] 끝\r\n";
        assert!(text.ends_with(tail), "{text}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn folds_repeated_lines() {
        let dir = temp("repeat");
        let mut log = LogFile::open(&dir, 10_000).unwrap();
        for at in ["1", "2", "3"] {
            log.push(at, "[api] 실패").unwrap();
        }
        log.push("4", "[api] 여러\n줄").unwrap();
        let text = fs::read_to_string(dir.join("taskdock.log")).unwrap();
        assert_eq!(text, "1 [api] 실패\r\n3   ↑ 같은 줄이 2번 더\r\n4 [api] 여러 줄\r\n");
        drop(log);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn ui_text_is_reduced_to_code() {
        assert_eq!(code_only("TypeError"), "TypeError");
        assert_eq!(code_only("app/nodes/2.js:10:4"), "app/nodes/2.js:10:4");
        assert_eq!(code_only("'장보기: 우유' is not valid"), ":isnotvalid");
        assert_eq!(code_only(&"a".repeat(500)).len(), 80);
        assert_eq!(short_path(r"C:\Users\me\.cargo\registry\x-1.0\src\a.rs"), "x-1.0/src/a.rs");
        assert_eq!(short_path(r"src\widget.rs"), "src/widget.rs");
    }
}
