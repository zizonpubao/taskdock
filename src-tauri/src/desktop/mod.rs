//! 위젯 창을 바탕화면 레이어에 고정한다 (Windows 전용).
//!
//! 방식은 ① owner → ② parent → ③ bottom 순서로 시도하고, 앞의 방식이 실패하면 다음으로 넘어간다.
//! 탐색기가 다시 뜨면(`TaskbarCreated`) 또는 바탕화면 창 구조가 바뀌면 다시 붙인다.
//! "항상 위"는 ① owner 연결을 유지한 채 z-order만 맨 위로 올린 상태다. ②·③은 맨 위에 둘 수 없어 쓰지 않는다.
//! 시험 결과와 선택 이유는 docs/ROADMAP.md 1단계 메모 참고.

pub mod calendar;
mod hook;
mod pin;
mod shell;

use std::sync::atomic::Ordering;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, WebviewWindow};
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, GetWindowRect, IsWindow, IsWindowVisible, SW_HIDE, SW_SHOWNOACTIVATE, ShowWindow,
};

use crate::placement::Rect;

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

/// 트레이에서 부르면 이 시간 동안 다른 창 위에 보여 준다. 마우스가 위젯 위에 있으면 더 기다린다.
const PEEK: Duration = Duration::from_secs(4);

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
    on_top: bool,
    /// 잠깐 앞으로 나와 있는 중이면 다시 내려갈 시각.
    peek_until: Option<Instant>,
    /// 마지막으로 본 `hook::DISPLAY_CHANGES`. 바뀐 뒤 한 번 더 확인해 조용해지면 자리를 다시 맞춘다.
    display_seen: u32,
    display_pending: bool,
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
pub fn init(app: &AppHandle, window: &WebviewWindow, on_top: bool) -> Result<(), String> {
    let hwnd = window.hwnd().map_err(|e| e.to_string())?;
    let _ = APP.set(app.clone());

    let on_shell_restart = || {
        // 탐색기가 막 다시 뜬 순간에는 바탕화면 창이 아직 없을 수 있다. 감시 루프도 계속 확인한다.
        eprintln!("[desktop] TaskbarCreated: explorer restarted");
        schedule_tick();
    };
    let on_dragged = || {
        // 창 프로시저 안이므로 저장은 빠져나간 뒤에 한다.
        std::thread::spawn(|| {
            if let Some(app) = APP.get() {
                let _ = app.run_on_main_thread(|| {
                    hook::DRAGGING.store(false, Ordering::SeqCst);
                    crate::widget::dropped(app);
                });
            }
        });
    };
    hook::install(hwnd, on_shell_restart, on_dragged);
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
        on_top,
        peek_until: None,
        display_seen: hook::DISPLAY_CHANGES.load(Ordering::SeqCst),
        display_pending: false,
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

/// 1초마다: 바탕화면 창이 바뀌었으면 다시 붙이고, 잠깐 올린 위젯을 내리고, 모니터가 바뀌었으면 자리를 맞추고,
/// 캘린더 옆에 붙거나 떨어질 때인지 본다.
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

    if st.peek_until.is_some_and(|t| Instant::now() >= t)
        && !hook::INPUT_MODE.load(Ordering::SeqCst)
        && !cursor_over(st.hwnd())
    {
        end_peek(st);
    }

    let changes = hook::DISPLAY_CHANGES.load(Ordering::SeqCst);
    let settled = if changes != st.display_seen {
        st.display_seen = changes;
        st.display_pending = true;
        false
    } else {
        std::mem::take(&mut st.display_pending)
    };
    drop(guard);

    let Some(app) = APP.get() else { return };
    if settled {
        eprintln!("[desktop] display changed");
        crate::widget::restore_position(app);
    }
    crate::widget::check_dock(app);
}

/// 위젯을 끌고 있거나 이 모듈이 창을 만지는 중이라 지금은 옮기면 안 되는지.
/// 창을 만지는 도중에도 캘린더 이벤트가 같은 스레드로 들어올 수 있어 잠금을 기다리면 멈춘다.
pub fn is_busy() -> bool {
    hook::DRAGGING.load(Ordering::SeqCst) || STATE.try_lock().is_err()
}

fn cursor_over(hwnd: HWND) -> bool {
    let (mut p, mut rc) = (POINT::default(), RECT::default());
    let read = unsafe { GetCursorPos(&mut p).is_ok() && GetWindowRect(hwnd, &mut rc).is_ok() };
    read && (rc.left..rc.right).contains(&p.x)
        && (rc.top..rc.bottom).contains(&p.y)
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
    // 항상 위일 때 ①이 안 되면 고정 없이 맨 위에만 둔다.
    let methods = if st.on_top { &ORDER[..1] } else { &ORDER[start..] };
    for &m in methods {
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
    settle(st);
    eprintln!(
        "[desktop] layout={:?} active={:?} on_top={} failures={:?}",
        st.layout, st.active, st.on_top, st.failures
    );
}

/// 지금 상태에 맞는 z-order로 둔다.
fn settle(st: &State) {
    let raised = st.on_top || st.peek_until.is_some();
    hook::BOTTOM_MODE.store(
        st.active == Some(PinMethod::Bottom) && !raised,
        Ordering::SeqCst,
    );
    match st.active {
        Some(PinMethod::Parent) => {} // 바탕화면의 자식이라 다른 창과 순서를 다투지 않는다.
        _ if raised => pin::push_top(st.hwnd()),
        _ => pin::push_bottom(st.hwnd()),
    }
}

fn end_peek(st: &mut State) {
    if st.peek_until.take().is_some() {
        settle(st);
    }
}

fn emit(st: &State) {
    if let Some(app) = APP.get() {
        let _ = app.emit(STATUS_EVENT, st.status());
    }
}

// ---- 창 조작 (메인 스레드에서 부른다) ----

fn with_state<T>(f: impl FnOnce(&mut State) -> T) -> Option<T> {
    STATE.lock().unwrap().as_mut().map(f)
}

pub fn set_on_top(on: bool) {
    with_state(|st| {
        st.on_top = on;
        st.peek_until = None;
        repin(st);
        emit(st);
    });
}

/// 포커스를 뺏지 않고 잠깐 다른 창 위로 올린다.
pub fn peek() {
    with_state(|st| {
        st.peek_until = Some(Instant::now() + PEEK);
        settle(st);
    });
}

/// tao는 보이기를 할 때 창을 활성화하므로 직접 부른다.
pub fn set_visible(visible: bool) {
    with_state(|st| {
        if !visible {
            end_peek(st);
        }
        let cmd = if visible { SW_SHOWNOACTIVATE } else { SW_HIDE };
        let _ = unsafe { ShowWindow(st.hwnd(), cmd) };
    });
}

pub fn is_visible() -> bool {
    with_state(|st| unsafe { IsWindowVisible(st.hwnd()) }.as_bool()).unwrap_or(false)
}

/// 화면 픽셀 기준 창 위치와 크기.
pub fn window_rect() -> Option<Rect> {
    with_state(|st| {
        let mut rc = RECT::default();
        unsafe { GetWindowRect(st.hwnd(), &mut rc) }.ok()?;
        Some(Rect::new(rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top))
    })?
}

pub fn move_to(rect: Rect) {
    with_state(|st| pin::move_to(st.hwnd(), rect));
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

    hook::INPUT_MODE.store(active, Ordering::SeqCst);
    hook::refresh_exstyle(st.hwnd());
    if active {
        drop(guard);
        let _ = window.set_focus();
    } else {
        // 입력하느라 활성화되면서 다른 앱 창 위로 올라왔으니 원래 순서로 되돌린다.
        settle(st);
    }
}
