//! 고정 방식 세 가지의 적용·해제.

use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::MapWindowPoints;
use windows::Win32::UI::WindowsAndMessaging::{
    GA_PARENT, GW_OWNER, GWL_STYLE, GWLP_HWNDPARENT, GetAncestor, GetWindow, GetWindowLongPtrW,
    GetWindowRect, HWND_BOTTOM, HWND_TOP, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE,
    SWP_NOSIZE, SWP_NOZORDER, SWP_SHOWWINDOW, SetParent, SetWindowLongPtrW, SetWindowPos,
    WS_CHILD, WS_POPUP,
};

use super::PinMethod;
use super::hook::{BOTTOM_MODE, PARENT_MODE};
use super::shell::Desktop;

/// ② 방식 적용 전의 GWL_STYLE (해제할 때 되돌림).
static SAVED_STYLE: AtomicIsize = AtomicIsize::new(0);

/// 성공하면 살아 있는지 지켜볼 창(owner 또는 parent)을 돌려준다. 없으면 0.
pub fn apply(hwnd: HWND, method: PinMethod, desk: Option<&Desktop>) -> Result<isize, String> {
    match method {
        PinMethod::Owner => {
            let d = desk.ok_or("desktop windows not found")?;
            set_owner(hwnd, d.listview)?;
            // owner만 바꾸면 z-order는 그대로라 다른 앱 창 위에 남는다. 바탕화면 바로 위로 내린다.
            push_bottom(hwnd);
            Ok(d.listview.0 as isize)
        }
        PinMethod::Parent => {
            let d = desk.ok_or("desktop windows not found")?;
            set_parent(hwnd, d.defview_host)?;
            Ok(d.defview_host.0 as isize)
        }
        PinMethod::Bottom => {
            BOTTOM_MODE.store(true, Ordering::SeqCst);
            push_bottom(hwnd);
            Ok(0)
        }
    }
}

pub fn remove(hwnd: HWND, method: PinMethod) {
    match method {
        PinMethod::Owner => unsafe {
            SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, 0);
        },
        PinMethod::Parent => clear_parent(hwnd),
        PinMethod::Bottom => BOTTOM_MODE.store(false, Ordering::SeqCst),
    }
}

pub fn push_bottom(hwnd: HWND) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_BOTTOM),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

/// ① 바탕화면 아이콘 목록 창을 owner로 지정. 설치된 캘린더 위젯과 같은 방식.
/// owner가 있는 창은 항상 owner 위에 놓이고, Win+D 때 owner와 함께 남는다.
fn set_owner(hwnd: HWND, owner: HWND) -> Result<(), String> {
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_HWNDPARENT, owner.0 as isize);
        match GetWindow(hwnd, GW_OWNER) {
            Ok(o) if !o.0.is_null() => Ok(()),
            _ => Err("owner was not set".into()),
        }
    }
}

/// ② DefView를 품은 창(Progman 또는 WorkerW)의 자식으로 넣고, 아이콘 위(HWND_TOP)에 둔다.
fn set_parent(hwnd: HWND, parent: HWND) -> Result<(), String> {
    unsafe {
        let mut rc = RECT::default();
        GetWindowRect(hwnd, &mut rc).map_err(|e| format!("GetWindowRect: {e}"))?;

        let old = GetWindowLongPtrW(hwnd, GWL_STYLE);
        SAVED_STYLE.store(old, Ordering::SeqCst);
        PARENT_MODE.store(true, Ordering::SeqCst);
        SetWindowLongPtrW(
            hwnd,
            GWL_STYLE,
            (old & !(WS_POPUP.0 as isize)) | WS_CHILD.0 as isize,
        );

        let _ = SetParent(hwnd, Some(parent));
        if GetAncestor(hwnd, GA_PARENT) != parent {
            PARENT_MODE.store(false, Ordering::SeqCst);
            SetWindowLongPtrW(hwnd, GWL_STYLE, old);
            return Err("SetParent failed".into());
        }

        // 화면 좌표 → 부모 클라이언트 좌표 (Progman은 가상 화면 전체를 덮으므로 음수 좌표도 있음)
        let mut pts = [POINT {
            x: rc.left,
            y: rc.top,
        }];
        MapWindowPoints(None, Some(parent), &mut pts);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOP),
            pts[0].x,
            pts[0].y,
            0,
            0,
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
        );
        Ok(())
    }
}

fn clear_parent(hwnd: HWND) {
    unsafe {
        let mut rc = RECT::default();
        let _ = GetWindowRect(hwnd, &mut rc);
        let _ = SetParent(hwnd, None);
        PARENT_MODE.store(false, Ordering::SeqCst);
        let saved = SAVED_STYLE.load(Ordering::SeqCst);
        if saved != 0 {
            SetWindowLongPtrW(hwnd, GWL_STYLE, saved);
        }
        let _ = SetWindowPos(
            hwnd,
            None,
            rc.left,
            rc.top,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
        );
    }
}
