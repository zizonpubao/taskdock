//! 설치된 캘린더 위젯(`CalendarView`, WPF) 창을 찾아 지켜본다.
//!
//! 다른 프로그램의 창이므로 위치와 상태를 읽기만 한다. 움직임은 `SetWinEventHook`으로 그 창의 스레드 것만
//! 받고(그 프로세스에 코드를 넣지 않는 방식), 나타나고 사라지는 것은 1초 감시 루프가 `refresh`로 확인한다.
//! 창 이름이나 구조가 바뀌어 못 찾으면 캘린더가 없는 것과 같다.

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{Mutex, OnceLock};

use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_SHOW, EnumWindows, GW_OWNER, GWL_EXSTYLE,
    GetClassNameW, GetWindow, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, OBJID_WINDOW, WINEVENT_OUTOFCONTEXT, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};
use windows::core::BOOL;

use crate::placement::Rect;

/// WPF 창의 클래스 이름은 `HwndWrapper[<프로그램>;<스레드>;<매번 바뀌는 GUID>]`이다. 창 제목은 비어 있다.
const CLASS_PREFIX: &str = "HwndWrapper[CalendarView";
/// 이보다 작으면 달력이 아니라 알림이나 말풍선으로 본다 (화면 픽셀).
const MIN_SIZE: i32 = 200;

/// 지켜보는 캘린더 창. 0이면 없음.
static TARGET: AtomicIsize = AtomicIsize::new(0);
static HOOKS: Mutex<Vec<isize>> = Mutex::new(Vec::new());

/// 보이는 캘린더 창의 위치와 크기.
pub fn rect() -> Option<Rect> {
    let hwnd = HWND(TARGET.load(Ordering::SeqCst) as _);
    shown(hwnd).then(|| window_rect(hwnd))?
}

/// 지켜보던 창이 안 보이면 다시 찾는다. 메인 스레드에서 부른다 (이벤트가 부른 스레드로 온다).
pub fn refresh() {
    let current = TARGET.load(Ordering::SeqCst);
    if shown(HWND(current as _)) {
        return;
    }
    // 못 찾으면 보던 창을 그대로 둔다. 숨었을 뿐이면 다시 나올 때 바로 알 수 있다.
    if let Some(found) = find()
        && found.0 as isize != current
    {
        watch(found);
    }
}

pub fn stop() {
    TARGET.store(0, Ordering::SeqCst);
    for hook in HOOKS.lock().unwrap().drain(..) {
        let _ = unsafe { UnhookWinEvent(HWINEVENTHOOK(hook as _)) };
    }
}

fn watch(hwnd: HWND) {
    stop();
    TARGET.store(hwnd.0 as isize, Ordering::SeqCst);
    let mut pid = 0;
    let thread = unsafe { GetWindowThreadProcessId(hwnd, Some(&mut pid)) };
    let hooks: Vec<isize> = [EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_SHOW]
        .iter()
        .map(|&e| unsafe {
            SetWinEventHook(e, e, None, Some(on_event), pid, thread, WINEVENT_OUTOFCONTEXT).0 as isize
        })
        .filter(|&h| h != 0)
        .collect();
    // 이벤트를 못 받아도 1초 감시 루프가 따라가게 한다.
    eprintln!("[calendar] found {:?} (event hooks: {})", window_rect(hwnd), hooks.len());
    *HOOKS.lock().unwrap() = hooks;
}

unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    _event: u32,
    hwnd: HWND,
    object: i32,
    _child: i32,
    _thread: u32,
    _time: u32,
) {
    if object != OBJID_WINDOW.0 || hwnd.0 as isize != TARGET.load(Ordering::SeqCst) {
        return;
    }
    // 바쁠 때 놓친 움직임은 다음 이벤트나 1초 감시 루프가 맞춘다.
    if !super::is_busy()
        && let Some(app) = super::APP.get()
    {
        crate::widget::follow(app);
    }
}

fn find() -> Option<HWND> {
    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let best = unsafe { &mut *(lparam.0 as *mut Option<(i64, HWND)>) };
        if shown(hwnd)
            && is_widget(hwnd)
            && let Some(r) = window_rect(hwnd)
            && r.w >= MIN_SIZE
            && r.h >= MIN_SIZE
        {
            let area = i64::from(r.w) * i64::from(r.h);
            if best.is_none_or(|(a, _)| area > a) {
                *best = Some((area, hwnd));
            }
        }
        BOOL(1)
    }

    let mut best: Option<(i64, HWND)> = None;
    let _ = unsafe { EnumWindows(Some(visit), LPARAM(&mut best as *mut _ as isize)) };
    best.map(|(_, hwnd)| hwnd)
}

/// 캘린더 프로그램의 창이고 지금 보이는지. 창이 사라졌거나 번호가 다른 창에 다시 쓰였으면 false.
fn shown(hwnd: HWND) -> bool {
    !hwnd.0.is_null()
        && unsafe { IsWindowVisible(hwnd) }.as_bool()
        && !unsafe { IsIconic(hwnd) }.as_bool()
        && is_calendar_class(hwnd)
}

/// 바탕화면에 붙어 있는 본체인지. 설정 창(일반 창)과 본체에 딸린 팝업은 아니다.
/// WPF는 작업 표시줄에 안 뜨는 창에 숨은 owner를 붙이므로, owner가 보이는 캘린더 창일 때만 팝업으로 본다.
/// owner가 바탕화면인지는 보지 않는다. 탐색기가 다시 뜬 뒤에는 죽은 owner를 들고 있다.
fn is_widget(hwnd: HWND) -> bool {
    let style = unsafe { GetWindowLongPtrW(hwnd, GWL_EXSTYLE) } as u32;
    let widget = WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0;
    let owner = unsafe { GetWindow(hwnd, GW_OWNER) }.unwrap_or_default();
    style & widget == widget && !shown(owner)
}

fn is_calendar_class(hwnd: HWND) -> bool {
    let mut buf = [0u16; 64];
    let len = unsafe { GetClassNameW(hwnd, &mut buf) } as usize;
    String::from_utf16_lossy(&buf[..len]).starts_with(class_prefix())
}

/// 개발 빌드는 환경 변수 `TASKDOCK_CALENDAR`로 가짜 캘린더 창을 보게 할 수 있다.
fn class_prefix() -> &'static str {
    static PREFIX: OnceLock<String> = OnceLock::new();
    PREFIX.get_or_init(|| {
        let fake = std::env::var("TASKDOCK_CALENDAR").ok();
        fake.filter(|_| cfg!(debug_assertions)).unwrap_or_else(|| CLASS_PREFIX.into())
    })
}

fn window_rect(hwnd: HWND) -> Option<Rect> {
    let mut rc = RECT::default();
    unsafe { GetWindowRect(hwnd, &mut rc) }.ok()?;
    Some(Rect::new(rc.left, rc.top, rc.right - rc.left, rc.bottom - rc.top))
}
