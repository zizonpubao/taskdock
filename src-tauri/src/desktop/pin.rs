//! 고정 방식 세 가지의 적용·해제.

use std::sync::atomic::{AtomicIsize, Ordering};

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::MapWindowPoints;
use windows::Win32::UI::WindowsAndMessaging::{
    GA_PARENT, GW_OWNER, GWL_STYLE, GWLP_HWNDPARENT, GetAncestor, GetWindow, GetWindowLongPtrW,
    GetWindowRect, HWND_BOTTOM, HWND_TOP, HWND_TOPMOST, SWP_FRAMECHANGED, SWP_NOACTIVATE,
    SWP_NOMOVE, SWP_NOOWNERZORDER, SWP_NOSIZE, SWP_NOZORDER, SetParent, SetWindowLongPtrW,
    SetWindowPos, WS_CHILD, WS_POPUP,
};

use super::PinMethod;
use super::hook::{BOTTOM_MODE, PARENT_MODE};
use super::shell::Desktop;
use crate::placement::Rect;

/// ② 방식 적용 전의 GWL_STYLE (해제할 때 되돌림).
static SAVED_STYLE: AtomicIsize = AtomicIsize::new(0);

/// z-order는 건드리지 않는다. owner만 바꾸면 다른 앱 창 위에 남으므로 부른 쪽에서 이어서 정한다.
/// 성공하면 살아 있는지 지켜볼 창(owner 또는 parent)을 돌려준다. 없으면 0.
pub fn apply(hwnd: HWND, method: PinMethod, desk: Option<&Desktop>) -> Result<isize, String> {
    match method {
        PinMethod::Owner => {
            let d = desk.ok_or("desktop windows not found")?;
            set_owner(hwnd, d.listview)?;
            Ok(d.listview.0 as isize)
        }
        PinMethod::Parent => {
            let d = desk.ok_or("desktop windows not found")?;
            set_parent(hwnd, d.defview_host)?;
            Ok(d.defview_host.0 as isize)
        }
        PinMethod::Bottom => {
            BOTTOM_MODE.store(true, Ordering::SeqCst);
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

/// 바탕화면 바로 위로 내린다 (항상 위 상태도 함께 풀린다).
pub fn push_bottom(hwnd: HWND) {
    set_order(hwnd, HWND_BOTTOM);
}

/// 다른 창들 위에 둔다. owner(바탕화면)는 그대로 둔다.
pub fn push_top(hwnd: HWND) {
    set_order(hwnd, HWND_TOPMOST);
}

fn set_order(hwnd: HWND, after: HWND) {
    let flags = SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
    if let Err(e) = unsafe { SetWindowPos(hwnd, Some(after), 0, 0, 0, 0, flags) } {
        eprintln!("[desktop] SetWindowPos(z-order): {e}");
    }
}

/// 화면 좌표로 옮기고 크기를 맞춘다.
pub fn move_to(hwnd: HWND, r: Rect) {
    unsafe {
        let mut pts = [POINT { x: r.x, y: r.y }];
        if GetWindowLongPtrW(hwnd, GWL_STYLE) as u32 & WS_CHILD.0 != 0 {
            // ② 방식: 자식 창의 위치는 부모 기준 좌표다.
            MapWindowPoints(None, Some(GetAncestor(hwnd, GA_PARENT)), &mut pts);
        }
        // 배율이 다른 모니터로 가면 첫 번째 이동 중에 tao가 크기를 다시 맞추므로 한 번 더 확정한다.
        for _ in 0..2 {
            let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER;
            if let Err(e) = SetWindowPos(hwnd, None, pts[0].x, pts[0].y, r.w, r.h, flags) {
                eprintln!("[desktop] SetWindowPos(move): {e}");
            }
        }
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
            SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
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
