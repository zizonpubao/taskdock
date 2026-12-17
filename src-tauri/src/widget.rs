//! 위젯 창의 보이기·항상 위·자리·자동 실행. 트레이 메뉴와 화면의 ⋯ 메뉴가 함께 쓴다.

use auto_launch::{AutoLaunch, AutoLaunchBuilder, WindowsEnableMode};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::placement::{self, Monitor, Placement, Rect};
use crate::{desktop, settings, tray};

pub const EVENT: &str = "widget-state";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct WidgetState {
    pub visible: bool,
    pub always_on_top: bool,
    /// None이면 이 빌드에서는 켤 수 없음 (개발 빌드는 개발 서버 없이 뜨지 않는다).
    pub autostart: Option<bool>,
}

/// 자동 실행 등록 담당. 개발 빌드에서는 None.
struct Launcher(Option<AutoLaunch>);

pub fn init(app: &AppHandle, window: &WebviewWindow) {
    app.manage(Launcher(launcher(app)));
    if let Err(e) = desktop::init(app, window, settings::get(app).always_on_top) {
        eprintln!("[desktop] init failed: {e}");
    }
    restore_position(app);
    if let Err(e) = tray::init(app) {
        eprintln!("[tray] init failed: {e}");
    }
    publish(app);

    // 실행 파일을 옮겼거나 새로 설치했으면 등록된 경로를 지금 것으로 고친다.
    if let Some(auto) = &app.state::<Launcher>().0
        && auto.is_enabled().unwrap_or(false)
        && let Err(e) = auto.enable()
    {
        eprintln!("[autostart] 경로 갱신 실패: {e}");
    }
}

fn launcher(app: &AppHandle) -> Option<AutoLaunch> {
    if tauri::is_dev() {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    AutoLaunchBuilder::new()
        .set_app_name(&app.package_info().name)
        .set_app_path(exe.to_str()?)
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .build()
        .inspect_err(|e| eprintln!("[autostart] 준비 실패: {e}"))
        .ok()
}

pub fn state(app: &AppHandle) -> WidgetState {
    WidgetState {
        visible: desktop::is_visible(),
        always_on_top: settings::get(app).always_on_top,
        // 작업 관리자에서 끌 수도 있으므로 매번 읽는다.
        autostart: (app.state::<Launcher>().0.as_ref()).map(|a| a.is_enabled().unwrap_or(false)),
    }
}

/// 트레이 메뉴와 화면에 지금 상태를 알린다.
pub fn publish(app: &AppHandle) -> WidgetState {
    let now = state(app);
    tray::sync(app, &now);
    let _ = app.emit(EVENT, now);
    now
}

/// 보이게 하고 잠깐 다른 창 위로 올린다. 바탕화면에 붙어 있으면 열린 창에 가려져 있기 쉽다.
pub fn reveal(app: &AppHandle) {
    desktop::set_visible(true);
    desktop::peek();
    publish(app);
}

pub fn hide(app: &AppHandle) {
    desktop::set_visible(false);
    publish(app);
}

pub fn set_on_top(app: &AppHandle, on: bool) {
    settings::update(app, |s| s.always_on_top = on);
    desktop::set_on_top(on);
    publish(app);
}

pub fn set_autostart(app: &AppHandle, on: bool) {
    if let Some(auto) = &app.state::<Launcher>().0
        && let Err(e) = if on { auto.enable() } else { auto.disable() }
    {
        eprintln!("[autostart] 바꾸지 못함: {e}");
    }
    publish(app);
}

// ---- 자리 ----

fn monitors(app: &AppHandle) -> Vec<Monitor> {
    let primary = app.primary_monitor().ok().flatten();
    let rect = |p: &tauri::PhysicalPosition<i32>, s: &tauri::PhysicalSize<u32>| {
        Rect::new(p.x, p.y, s.width as i32, s.height as i32)
    };
    (app.available_monitors().unwrap_or_default().iter())
        .map(|m| Monitor {
            name: m.name().cloned().unwrap_or_default(),
            bounds: rect(m.position(), m.size()),
            work: rect(&m.work_area().position, &m.work_area().size),
            scale: m.scale_factor(),
            primary: primary.as_ref().is_some_and(|p| p.name() == m.name()),
        })
        .collect()
}

/// 저장된 자리로 옮긴다. 시작할 때와 모니터 구성이 바뀌었을 때.
pub fn restore_position(app: &AppHandle) {
    let saved = settings::get(app).placement;
    if let Some(rect) = placement::resolve(saved.as_ref(), &monitors(app)) {
        desktop::move_to(rect);
        eprintln!("[widget] placed at {rect:?}");
    }
}

/// 사용자가 놓은 자리를 저장한다.
pub fn remember_position(app: &AppHandle) {
    let Some(rect) = desktop::window_rect() else { return };
    if let Some(m) = placement::monitor_of(&rect, &monitors(app)) {
        settings::update(app, |s| s.placement = Some(Placement::new(rect, m)));
    }
}

// ---- 명령 ----

#[tauri::command]
pub fn widget_state(app: AppHandle) -> WidgetState {
    state(&app)
}

#[tauri::command]
pub fn widget_set_on_top(app: AppHandle, on: bool) {
    set_on_top(&app, on);
}

#[tauri::command]
pub fn widget_set_autostart(app: AppHandle, on: bool) {
    set_autostart(&app, on);
}

#[tauri::command]
pub fn widget_hide(app: AppHandle) {
    hide(&app);
}

/// 아래쪽 가장자리를 끌어 높이를 바꾼다. height는 배율 1 기준, done이면 저장한다.
#[tauri::command]
pub fn widget_resize(app: AppHandle, height: f64, done: bool) {
    let Some(rect) = desktop::window_rect() else { return };
    if let Some(m) = placement::monitor_of(&rect, &monitors(&app)) {
        desktop::move_to(placement::with_height(rect, height, m));
    }
    if done {
        remember_position(&app);
    }
}
