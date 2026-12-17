//! 위젯 창 서브클래스: 스타일 강제, 맨 아래 z-order 유지, 탐색기 재시작·화면 구성 변경·끌어 옮기기 감지.
//!
//! 이 프로시저 안에서는 `super::STATE` 잠금을 잡지 않는다. 메인 스레드가 잠금을 쥔 채
//! SetWindowPos 등을 부르면 같은 스레드에서 이 프로시저가 바로 불리기 때문이다.
//! 그래서 필요한 값은 원자 변수로만 주고받는다.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetWindowLongPtrW, HWND_BOTTOM, RegisterWindowMessageW, STYLESTRUCT,
    SWP_NOZORDER, SetWindowLongPtrW, WINDOWPOS, WM_DISPLAYCHANGE, WM_ENDSESSION, WM_ENTERSIZEMOVE,
    WM_EXITSIZEMOVE, WM_STYLECHANGING, WM_WINDOWPOSCHANGING, WS_CHILD, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_POPUP,
};
use windows::core::w;

/// ③ 방식 사용 중: z-order가 바뀔 때마다 맨 아래로 돌린다.
pub static BOTTOM_MODE: AtomicBool = AtomicBool::new(false);
/// ② 방식 사용 중: tao가 스타일을 덮어써도 WS_CHILD를 유지한다.
pub static PARENT_MODE: AtomicBool = AtomicBool::new(false);
/// 입력 중: WS_EX_NOACTIVATE를 빼서 키보드 포커스(IME 포함)를 받을 수 있게 한다.
pub static INPUT_MODE: AtomicBool = AtomicBool::new(false);

/// 사용자가 위젯을 끌고 있음. 놓은 뒤 처리까지 끝나야(`widget::dropped`) 풀린다.
/// 놓자마자 풀면 그 사이에 캘린더 옆으로 되돌려져 떼어 낼 수 없다.
pub static DRAGGING: AtomicBool = AtomicBool::new(false);

/// 해상도·배율·모니터 구성이 바뀔 때마다 1씩 늘어난다.
pub static DISPLAY_CHANGES: AtomicU32 = AtomicU32::new(0);

type Callback = Box<dyn Fn() + Send + Sync>;
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
static ON_SHELL_RESTART: OnceLock<Callback> = OnceLock::new();
static ON_DRAGGED: OnceLock<Callback> = OnceLock::new();

const SUBCLASS_ID: usize = 0x7A5C;

/// on_dragged는 사용자가 끌어 옮기고 놓았을 때만 불린다. 코드로 옮긴 것은 해당하지 않는다.
pub fn install(
    hwnd: HWND,
    on_shell_restart: impl Fn() + Send + Sync + 'static,
    on_dragged: impl Fn() + Send + Sync + 'static,
) {
    let _ = ON_SHELL_RESTART.set(Box::new(on_shell_restart));
    let _ = ON_DRAGGED.set(Box::new(on_dragged));
    unsafe {
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::SeqCst);
        let _ = SetWindowSubclass(hwnd, Some(subclass_proc), SUBCLASS_ID, 0);
    }
}

/// 위젯에 항상 있어야 하는 확장 스타일.
/// TOOLWINDOW: Alt+Tab·작업 표시줄에서 숨김. NOACTIVATE: 클릭해도 앞으로 튀어나오지 않음(입력 중 제외).
fn desired_exstyle(cur: u32) -> u32 {
    let mut s = (cur | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0;
    if INPUT_MODE.load(Ordering::SeqCst) {
        s &= !WS_EX_NOACTIVATE.0;
    } else {
        s |= WS_EX_NOACTIVATE.0;
    }
    s
}

fn desired_style(cur: u32) -> u32 {
    if PARENT_MODE.load(Ordering::SeqCst) {
        (cur & !WS_POPUP.0) | WS_CHILD.0
    } else {
        cur
    }
}

/// 원자 변수 값에 맞춰 확장 스타일을 다시 적용한다.
pub fn refresh_exstyle(hwnd: HWND) {
    unsafe {
        let cur = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let want = desired_exstyle(cur);
        if want != cur {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, want as isize);
        }
    }
}

unsafe extern "system" fn subclass_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    match msg {
        WM_WINDOWPOSCHANGING if BOTTOM_MODE.load(Ordering::SeqCst) => {
            let pos = unsafe { &mut *(lparam.0 as *mut WINDOWPOS) };
            if !pos.flags.contains(SWP_NOZORDER) {
                pos.hwndInsertAfter = HWND_BOTTOM;
            }
        }
        WM_STYLECHANGING => {
            let ss = unsafe { &mut *(lparam.0 as *mut STYLESTRUCT) };
            let which = wparam.0 as i32;
            if which == GWL_EXSTYLE.0 {
                ss.styleNew = desired_exstyle(ss.styleNew);
            } else if which == GWL_STYLE.0 {
                ss.styleNew = desired_style(ss.styleNew);
            }
        }
        WM_DISPLAYCHANGE => {
            DISPLAY_CHANGES.fetch_add(1, Ordering::SeqCst);
        }
        // 이 뒤로는 "[app] 종료"를 남길 틈이 없다.
        WM_ENDSESSION if wparam.0 != 0 => log!("[app] Windows 종료·로그오프"),
        WM_ENTERSIZEMOVE => DRAGGING.store(true, Ordering::SeqCst),
        WM_EXITSIZEMOVE => {
            if let Some(cb) = ON_DRAGGED.get() {
                cb();
            }
        }
        m if m != 0 && m == TASKBAR_CREATED.load(Ordering::SeqCst) => {
            if let Some(cb) = ON_SHELL_RESTART.get() {
                cb();
            }
        }
        _ => {}
    }
    unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
}
