//! 위젯 창을 바탕화면 레이어에 고정한다 (Windows 전용).
//!
//! 방식은 ① owner → ② parent → ③ bottom 순서로 시도하고, 앞의 방식이 실패하면 다음으로 넘어간다.
//! 탐색기가 다시 뜨면(`TaskbarCreated`) 또는 바탕화면 창 구조가 바뀌면 다시 붙인다.
//! 시험 결과와 선택 이유는 docs/ROADMAP.md 1단계 메모 참고.

mod hook;
mod pin;
mod shell;

use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, WebviewWindow};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::IsWindow;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PinMethod {
    /// ① 바탕화면 아이콘 목록 창(SysListView32)을 owner로 지정.
    Owner,
    /// ② Progman/WorkerW의 자식 창으로 넣음.
    Parent,
    /// ③ 일반 창으로 두고 z-order만 맨 아래로 유지.
    Bottom,
}

impl PinMethod {
    fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "owner" => Some(Self::Owner),
            "parent" => Some(Self::Parent),
            "bottom" => Some(Self::Bottom),
            _ => None,
        }
    }
}

const ORDER: [PinMethod; 3] = [PinMethod::Owner, PinMethod::Parent, PinMethod::Bottom];

/// 프런트에 보내는 현재 상태 (검증 화면 표시용).
#[derive(Clone, Debug, Serialize)]
pub struct PinStatus {
    /// None이면 자동(①부터 시도).
    pub requested: Option<PinMethod>,
    pub active: Option<PinMethod>,
    /// "progman"(24H2 이후 구조) / "workerw"(이전 구조) / None(바탕화면 창 없음)
    pub layout: Option<&'static str>,
    /// 실패한 방식과 이유.
    pub failures: Vec<String>,
    pub input_mode: bool,
}

struct State {
    hwnd: isize,
    requested: Option<PinMethod>,
    active: Option<PinMethod>,
    /// 살아 있는지 지켜볼 owner/parent 창. 0이면 없음.
    target: isize,
    desk_key: Option<(isize, isize)>,
    layout: Option<&'static str>,
    failures: Vec<String>,
}

impl State {
    fn hwnd(&self) -> HWND {
        HWND(self.hwnd as _)
    }

    fn status(&self) -> PinStatus {
        PinStatus {
            requested: self.requested,
            active: self.active,
            layout: self.layout,
            failures: self.failures.clone(),
            input_mode: hook::INPUT_MODE.load(Ordering::SeqCst),
        }
    }
}

static STATE: Mutex<Option<State>> = Mutex::new(None);
static APP: OnceLock<AppHandle> = OnceLock::new();

pub const STATUS_EVENT: &str = "desktop-status";

/// 메인 스레드에서 한 번 호출한다.
pub fn init(app: &AppHandle, window: &WebviewWindow) -> Result<(), String> {
    let hwnd = window.hwnd().map_err(|e| e.to_string())?;
    let _ = APP.set(app.clone());

    hook::install(hwnd, || {
        // 탐색기가 막 다시 뜬 순간에는 바탕화면 창이 아직 없을 수 있다. 감시 루프도 계속 확인한다.
        eprintln!("[desktop] TaskbarCreated: explorer restarted");
        schedule_tick();
    });
    hook::refresh_exstyle(hwnd);

    let requested = std::env::var("TASKDOCK_PIN")
        .ok()
        .and_then(|s| PinMethod::parse(&s));
    let mut st = State {
        hwnd: hwnd.0 as isize,
        requested,
        active: None,
        target: 0,
        desk_key: None,
        layout: None,
        failures: Vec::new(),
    };
    repin(&mut st);
    *STATE.lock().unwrap() = Some(st);

    std::thread::spawn(|| {
        loop {
            std::thread::sleep(Duration::from_millis(1000));
            schedule_tick();
        }
    });
    Ok(())
}

fn schedule_tick() {
    if let Some(app) = APP.get() {
        let _ = app.run_on_main_thread(tick);
    }
}

/// 바탕화면 창이 바뀌었거나 붙어 있던 창이 사라졌으면 다시 붙인다.
fn tick() {
    let Ok(mut guard) = STATE.try_lock() else {
        return;
    };
    let Some(st) = guard.as_mut() else { return };

    // ② 방식에서 탐색기가 죽으면 자식 창인 위젯도 함께 파괴된다. 그 뒤로는 할 일이 없다.
    if !unsafe { IsWindow(Some(st.hwnd())) }.as_bool() {
        eprintln!("[desktop] widget window was destroyed (active={:?})", st.active);
        *guard = None;
        return;
    }

    let key = shell::find().map(|d| d.key());
    let target_gone = st.target != 0 && !unsafe { IsWindow(Some(HWND(st.target as _))) }.as_bool();
    if key != st.desk_key || target_gone {
        eprintln!(
            "[desktop] desktop changed (key {:?} -> {:?}, target_gone={target_gone}); re-pinning",
            st.desk_key, key
        );
        repin(st);
        emit(st);
    }
}

fn repin(st: &mut State) {
    let hwnd = st.hwnd();
    if let Some(m) = st.active.take() {
        pin::remove(hwnd, m);
    }
    st.target = 0;
    st.failures.clear();

    let desk = shell::find();
    st.desk_key = desk.map(|d| d.key());
    st.layout = desk.map(|d| d.layout.label());

    let start = st
        .requested
        .and_then(|r| ORDER.iter().position(|m| *m == r))
        .unwrap_or(0);
    for &m in &ORDER[start..] {
        match pin::apply(hwnd, m, desk.as_ref()) {
            Ok(target) => {
                st.active = Some(m);
                st.target = target;
                break;
            }
            Err(e) => st.failures.push(format!("{m:?}: {e}")),
        }
    }
    hook::refresh_exstyle(hwnd);
    eprintln!(
        "[desktop] layout={:?} active={:?} failures={:?}",
        st.layout, st.active, st.failures
    );
}

fn emit(st: &State) {
    if let Some(app) = APP.get() {
        let _ = app.emit(STATUS_EVENT, st.status());
    }
}

// ---- 명령 (동기 명령은 메인 스레드에서 실행됨) ----

#[tauri::command]
pub fn desktop_status() -> Option<PinStatus> {
    STATE.lock().unwrap().as_ref().map(State::status)
}

/// 고정 방식을 바꾼다 (검증용). `None`이면 자동.
#[tauri::command]
pub fn desktop_set_method(method: Option<PinMethod>) -> Option<PinStatus> {
    let mut guard = STATE.lock().unwrap();
    let st = guard.as_mut()?;
    st.requested = method;
    repin(st);
    Some(st.status())
}

/// 입력창을 쓰는 동안만 WS_EX_NOACTIVATE를 빼서 키보드·IME 포커스를 받는다.
#[tauri::command]
pub fn desktop_input_mode(window: WebviewWindow, active: bool) {
    let guard = STATE.lock().unwrap();
    let Some(st) = guard.as_ref() else { return };
    let hwnd = st.hwnd();
    let method = st.active;
    drop(guard);

    hook::INPUT_MODE.store(active, Ordering::SeqCst);
    hook::refresh_exstyle(hwnd);
    if active {
        let _ = window.set_focus();
    } else if matches!(method, Some(PinMethod::Owner | PinMethod::Bottom)) {
        // 입력하느라 활성화되면서 다른 앱 창 위로 올라왔으니 다시 바탕화면 바로 위로 내린다.
        pin::push_bottom(hwnd);
    }
}
