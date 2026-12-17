//! 화면 켜짐·꺼짐과 절전 해제를 프런트에 알린다 (Windows 전용). 5단계 자동 새로고침이 쓴다.
//!
//! 요즘 노트북의 "모던 대기"(S0)는 예전 절전(S3)과 달라서 절전 해제 알림만으로는 부족하다.
//! 화면이 켜지는 순간이 "사용자가 돌아온 때"이므로 화면 상태를 기본으로 보고, 절전 해제는 보조로 쓴다.
//! 창이 아니라 콜백으로 받으므로 바탕화면 고정 방식(창의 부모·owner)과 상관없이 동작한다.

use std::ffi::c_void;
use std::sync::OnceLock;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use windows::Win32::Foundation::{ERROR_SUCCESS, HANDLE, WIN32_ERROR};
use windows::Win32::System::Power::{
    DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS, POWERBROADCAST_SETTING,
    PowerRegisterSuspendResumeNotification, PowerSettingRegisterNotification,
};
use windows::Win32::System::SystemServices::GUID_SESSION_DISPLAY_STATUS;
use windows::Win32::UI::WindowsAndMessaging::{
    DEVICE_NOTIFY_CALLBACK, PBT_APMRESUMEAUTOMATIC, PBT_POWERSETTINGCHANGE,
};

pub const EVENT: &str = "power";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum PowerEvent {
    DisplayOn,
    DisplayOff,
    Resume,
}

static APP: OnceLock<AppHandle> = OnceLock::new();

/// 앱 시작 시 한 번 호출한다. 등록은 앱이 끝날 때까지 유지하므로 핸들은 보관하지 않는다.
/// 실패해도 주기 새로고침은 그대로 돌기 때문에 기록만 남긴다.
pub fn init(app: &AppHandle) {
    if APP.set(app.clone()).is_err() {
        return;
    }
    // Windows가 등록 정보를 계속 참조할 수 있으므로 해제하지 않는다.
    let params: &'static mut DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS =
        Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS {
            Callback: Some(on_power),
            Context: std::ptr::null_mut(),
        }));
    let recipient = HANDLE(std::ptr::from_mut(params).cast());
    let mut handle: *mut c_void = std::ptr::null_mut();
    // SAFETY: recipient는 해제되지 않는 DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS이고 콜백은 static 함수다.
    unsafe {
        log_failure(
            "display",
            PowerSettingRegisterNotification(
                &GUID_SESSION_DISPLAY_STATUS,
                DEVICE_NOTIFY_CALLBACK,
                recipient,
                &mut handle,
            ),
        );
        log_failure(
            "resume",
            PowerRegisterSuspendResumeNotification(DEVICE_NOTIFY_CALLBACK, recipient, &mut handle),
        );
    }
}

fn log_failure(what: &str, result: WIN32_ERROR) {
    if result != ERROR_SUCCESS {
        eprintln!("[power] {what} 알림 등록 실패: {}", result.0);
    }
}

unsafe extern "system" fn on_power(
    _context: *const c_void,
    kind: u32,
    setting: *const c_void,
) -> u32 {
    let display = if kind == PBT_POWERSETTINGCHANGE && !setting.is_null() {
        // SAFETY: PBT_POWERSETTINGCHANGE이면 setting은 POWERBROADCAST_SETTING을 가리킨다.
        let s = unsafe { &*setting.cast::<POWERBROADCAST_SETTING>() };
        (s.PowerSetting == GUID_SESSION_DISPLAY_STATUS && s.DataLength >= 1).then_some(s.Data[0])
    } else {
        None
    };
    if let (Some(event), Some(app)) = (classify(kind, display), APP.get()) {
        eprintln!("[power] {event:?}");
        let _ = app.emit(EVENT, event);
    }
    ERROR_SUCCESS.0
}

/// display: 0 꺼짐, 1 켜짐, 2 어두워짐(아직 보임).
fn classify(kind: u32, display: Option<u8>) -> Option<PowerEvent> {
    match (kind, display) {
        (PBT_APMRESUMEAUTOMATIC, _) => Some(PowerEvent::Resume),
        (PBT_POWERSETTINGCHANGE, Some(0)) => Some(PowerEvent::DisplayOff),
        (PBT_POWERSETTINGCHANGE, Some(1)) => Some(PowerEvent::DisplayOn),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_power_events() {
        let change = PBT_POWERSETTINGCHANGE;
        assert_eq!(classify(change, Some(0)), Some(PowerEvent::DisplayOff));
        assert_eq!(classify(change, Some(1)), Some(PowerEvent::DisplayOn));
        assert_eq!(classify(change, Some(2)), None, "어두워진 것은 켜진 상태");
        assert_eq!(classify(change, None), None);
        assert_eq!(classify(PBT_APMRESUMEAUTOMATIC, None), Some(PowerEvent::Resume));
    }
}
