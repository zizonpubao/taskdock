//! 위젯 창의 보이기·항상 위·자리·자동 실행. 트레이 메뉴와 화면의 ⋯ 메뉴가 함께 쓴다.

use std::sync::atomic::{AtomicBool, Ordering};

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
    /// "캘린더 옆에 붙이기"가 켜져 있는지.
    pub dock: bool,
    /// 지금 실제로 붙어 있는지. 캘린더가 없거나 옆에 자리가 없으면 켜져 있어도 false.
    pub docked: bool,
    /// 켜 둔 채로 끌어서 떼어 놓은 상태.
    pub apart: bool,
    /// None이면 이 빌드에서는 켤 수 없음 (개발 빌드는 개발 서버 없이 뜨지 않는다).
    pub autostart: Option<bool>,
}

/// 자동 실행 등록 담당. 개발 빌드에서는 None.
struct Launcher(Option<AutoLaunch>);

static DOCKED: AtomicBool = AtomicBool::new(false);

pub fn init(app: &AppHandle, window: &WebviewWindow) {
    app.manage(Launcher(launcher(app)));
    if let Err(e) = desktop::init(app, window, settings::get(app).always_on_top) {
        log!("[desktop] 준비 실패: {e}");
    }
    if wants_dock(app) {
        desktop::calendar::refresh();
    }
    restore_position(app);
    if let Err(e) = tray::init(app) {
        log!("[tray] 준비 실패: {e}");
    }
    publish(app);

    // 실행 파일을 옮겼거나 새로 설치했으면 등록된 경로를 지금 것으로 고친다.
    if let Some(auto) = &app.state::<Launcher>().0
        && auto.is_enabled().unwrap_or(false)
        && let Err(e) = auto.enable()
    {
        log!("[autostart] 경로 갱신 실패: {e}");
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
        .inspect_err(|e| log!("[autostart] 준비 실패: {e}"))
        .ok()
}

pub fn state(app: &AppHandle) -> WidgetState {
    let saved = settings::get(app);
    WidgetState {
        visible: desktop::is_visible(),
        always_on_top: saved.always_on_top,
        dock: saved.dock_calendar,
        docked: DOCKED.load(Ordering::SeqCst),
        apart: saved.dock_calendar && saved.apart,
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
    if !desktop::is_visible() {
        log!("[widget] 다시 보임");
    }
    desktop::set_visible(true);
    desktop::peek();
    publish(app);
}

pub fn hide(app: &AppHandle) {
    log!("[widget] 숨김");
    desktop::set_visible(false);
    publish(app);
}

pub fn set_on_top(app: &AppHandle, on: bool) {
    log!("[widget] 항상 위: {on}");
    settings::update(app, |s| s.always_on_top = on);
    desktop::set_on_top(on);
    publish(app);
}

pub fn set_autostart(app: &AppHandle, on: bool) {
    log!("[autostart] 자동 실행: {on}");
    if let Some(auto) = &app.state::<Launcher>().0
        && let Err(e) = if on { auto.enable() } else { auto.disable() }
    {
        log!("[autostart] 바꾸지 못함: {e}");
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

/// 있어야 할 자리로 옮긴다: 캘린더 옆, 아니면 저장된 자리. 시작할 때와 모니터 구성이 바뀌었을 때.
pub fn restore_position(app: &AppHandle) {
    if !follow(app) {
        DOCKED.store(false, Ordering::SeqCst);
        restore_saved(app);
    }
}

fn restore_saved(app: &AppHandle) {
    let saved = settings::get(app).placement;
    if let Some(rect) = placement::resolve(saved.as_ref(), &monitors(app)) {
        desktop::move_to(rect);
        log!("[widget] 저장된 자리에 놓음 {rect:?}");
    }
}

/// 사용자가 놓은 자리를 저장한다.
fn remember_position(app: &AppHandle) {
    let Some(rect) = desktop::window_rect() else { return };
    if let Some(m) = placement::monitor_of(&rect, &monitors(app)) {
        settings::update(app, |s| s.placement = Some(Placement::new(rect, m)));
    }
}

// ---- 캘린더 옆에 붙기 ----
// 붙은 자리는 settings.placement에 저장하지 않는다. 그래서 붙이기를 끄면 원래 자리로 돌아간다.

/// 캘린더가 있으면 붙어야 하는지. 켜져 있어도 사용자가 떼어 두었으면 아니다.
fn wants_dock(app: &AppHandle) -> bool {
    let saved = settings::get(app);
    saved.dock_calendar && !saved.apart
}

fn dock_spot(app: &AppHandle) -> Option<Rect> {
    placement::beside(desktop::calendar::rect()?, &monitors(app))
}

/// 캘린더 옆자리로 옮긴다. 붙을 수 없으면 아무것도 하지 않고 false. 캘린더가 움직일 때마다 불린다.
pub fn follow(app: &AppHandle) -> bool {
    if !wants_dock(app) {
        return false;
    }
    let Some(spot) = dock_spot(app) else { return false };
    if desktop::window_rect() != Some(spot) {
        desktop::move_to(spot);
    }
    if !DOCKED.swap(true, Ordering::SeqCst) {
        log!("[widget] 캘린더 옆에 붙음 {spot:?}");
        publish(app);
    }
    true
}

/// 1초마다: 캘린더가 나타났으면 붙고, 없어졌으면 그 자리에 남고, 옆에 자리가 없으면 원래 자리로 돌아간다.
/// 떨어지는 것은 여기서만 정한다. 캘린더가 잠깐 숨었다 나올 때 위젯이 튀지 않게.
pub fn check_dock(app: &AppHandle) {
    if desktop::is_busy() || !wants_dock(app) {
        return;
    }
    desktop::calendar::refresh();
    if !follow(app) && DOCKED.swap(false, Ordering::SeqCst) {
        let gone = desktop::calendar::rect().is_none();
        log!("[widget] 떨어짐: {}", if gone { "캘린더가 없어짐" } else { "옆에 자리가 없음" });
        if !gone {
            restore_saved(app); // 그대로 두면 옮겨 온 캘린더와 겹친다.
        }
        publish(app);
    }
}

pub fn set_dock(app: &AppHandle, on: bool) {
    log!("[widget] 캘린더 옆에 붙이기: {on}");
    settings::update(app, |s| {
        s.dock_calendar = on;
        s.apart = false;
    });
    if on {
        desktop::calendar::refresh();
        follow(app);
    } else {
        desktop::calendar::stop();
        if DOCKED.swap(false, Ordering::SeqCst) {
            restore_saved(app);
        }
    }
    publish(app);
}

/// 사용자가 위젯을 끌어다 놓았다. 붙어 있던 것을 멀리 놓으면 떼어 두고, 떼어 둔 것을 캘린더 옆에 놓으면
/// 다시 붙인다. "붙이기" 설정은 켜진 채로 둔다.
pub fn dropped(app: &AppHandle) {
    if rejoin(app) {
        return;
    }
    if DOCKED.load(Ordering::SeqCst)
        && let Some(rect) = desktop::window_rect()
    {
        let monitors = monitors(app);
        if let Some(spot) = dock_spot(app) {
            if placement::near_spot(&rect, &spot, &monitors) {
                follow(app);
                return;
            }
            log!("[widget] 끌어서 떼어 냄");
            settings::update(app, |s| s.apart = true);
            desktop::calendar::stop();
        }
        DOCKED.store(false, Ordering::SeqCst);
        // 캘린더에 맞췄던 높이는 두고 온다.
        let height = settings::get(app).placement.map_or(placement::DEFAULT_HEIGHT, |p| p.height);
        if let Some(m) = placement::monitor_of(&rect, &monitors) {
            desktop::move_to(placement::with_height(rect, height, m));
        }
        publish(app);
    }
    remember_position(app);
}

/// 떼어 둔 위젯이 캘린더 옆자리 가까이에 놓였으면 붙인다.
fn rejoin(app: &AppHandle) -> bool {
    let saved = settings::get(app);
    if !(saved.dock_calendar && saved.apart) {
        return false;
    }
    desktop::calendar::refresh(); // 떼어 둔 동안은 캘린더를 지켜보지 않는다.
    let near = desktop::window_rect()
        .zip(dock_spot(app))
        .is_some_and(|(rect, spot)| placement::near_spot(&rect, &spot, &monitors(app)));
    if !near {
        desktop::calendar::stop();
        return false;
    }
    settings::update(app, |s| s.apart = false);
    follow(app)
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
pub fn widget_set_dock(app: AppHandle, on: bool) {
    set_dock(&app, on);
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
/// 캘린더 옆에 붙어 있을 때는 캘린더 높이를 따르므로 바꾸지 않는다.
#[tauri::command]
pub fn widget_resize(app: AppHandle, height: f64, done: bool) {
    if DOCKED.load(Ordering::SeqCst) {
        return;
    }
    let Some(rect) = desktop::window_rect() else { return };
    if let Some(m) = placement::monitor_of(&rect, &monitors(&app)) {
        desktop::move_to(placement::with_height(rect, height, m));
    }
    if done {
        remember_position(&app);
    }
}
