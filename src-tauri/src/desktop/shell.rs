//! 바탕화면(explorer) 창 구조 찾기.
//!
//! - 24H2 이후 (그리고 이전 버전에서 Win+D를 누르기 전): `Progman > SHELLDLL_DefView > SysListView32`
//! - 이전 버전에서 WorkerW가 생긴 뒤: `WorkerW > SHELLDLL_DefView > SysListView32` (최상위 WorkerW 중 하나)

use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, FindWindowExW, FindWindowW};
use windows::core::{BOOL, PCWSTR, w};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Layout {
    /// DefView가 Progman 바로 아래에 있음 (24H2 이후의 기본 구조).
    Progman,
    /// DefView가 최상위 WorkerW 아래에 있음 (24H2 이전 구조).
    WorkerW,
}

impl Layout {
    pub fn label(self) -> &'static str {
        match self {
            Layout::Progman => "progman",
            Layout::WorkerW => "workerw",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Desktop {
    /// SHELLDLL_DefView의 부모 (Progman 또는 WorkerW).
    pub defview_host: HWND,
    /// 바탕화면 아이콘 목록 창.
    pub listview: HWND,
    pub layout: Layout,
}

impl Desktop {
    /// 탐색기가 다시 뜨거나 구조가 바뀌었는지 비교할 때 쓰는 값.
    pub fn key(&self) -> (isize, isize) {
        (self.defview_host.0 as isize, self.listview.0 as isize)
    }
}

pub fn find() -> Option<Desktop> {
    unsafe {
        let progman = FindWindowW(w!("Progman"), PCWSTR::null()).ok()?;
        let (host, defview, layout) = match child(progman, w!("SHELLDLL_DefView")) {
            Some(dv) => (progman, dv, Layout::Progman),
            None => {
                let (host, dv) = find_workerw_with_defview()?;
                (host, dv, Layout::WorkerW)
            }
        };
        let listview = child(defview, w!("SysListView32"))?;
        Some(Desktop {
            defview_host: host,
            listview,
            layout,
        })
    }
}

unsafe fn child(parent: HWND, class: PCWSTR) -> Option<HWND> {
    unsafe { FindWindowExW(Some(parent), None, class, PCWSTR::null()) }
        .ok()
        .filter(|h| !h.0.is_null())
}

fn find_workerw_with_defview() -> Option<(HWND, HWND)> {
    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            let out = &mut *(lparam.0 as *mut Option<(HWND, HWND)>);
            if let Some(dv) = child(hwnd, w!("SHELLDLL_DefView")) {
                *out = Some((hwnd, dv));
                return BOOL(0); // 찾았으니 중단
            }
        }
        BOOL(1)
    }

    let mut found: Option<(HWND, HWND)> = None;
    // 콜백이 FALSE를 돌려 중단하면 Err가 나오지만 정상이다.
    let _ = unsafe { EnumWindows(Some(visit), LPARAM(&mut found as *mut _ as isize)) };
    found
}
