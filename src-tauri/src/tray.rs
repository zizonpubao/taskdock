//! 트레이 아이콘과 메뉴. 왼쪽 클릭은 위젯을 잠깐 앞으로, 오른쪽 클릭은 메뉴.

use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, Wry};

use crate::strings as s;
use crate::widget::{self, WidgetState};

struct Items {
    show: MenuItem<Wry>,
    on_top: CheckMenuItem<Wry>,
    dock: CheckMenuItem<Wry>,
    autostart: CheckMenuItem<Wry>,
}

pub fn init(app: &AppHandle) -> tauri::Result<()> {
    let none = None::<&str>;
    let items = Items {
        show: MenuItem::with_id(app, "show", s::TRAY_HIDE, true, none)?,
        on_top: CheckMenuItem::with_id(app, "on_top", s::TRAY_ON_TOP, true, false, none)?,
        dock: CheckMenuItem::with_id(app, "dock", s::TRAY_DOCK, true, false, none)?,
        autostart: CheckMenuItem::with_id(app, "autostart", s::TRAY_AUTOSTART, true, false, none)?,
    };
    let menu = Menu::with_items(
        app,
        &[
            &items.show,
            &items.on_top,
            &items.dock,
            &items.autostart,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "logs", s::TRAY_LOGS, true, none)?,
            &MenuItem::with_id(app, "quit", s::TRAY_QUIT, true, none)?,
        ],
    )?;
    app.manage(items);

    let mut tray = TrayIconBuilder::new()
        .tooltip(if tauri::is_dev() { s::TRAY_TIP_DEV } else { s::TRAY_TIP })
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| {
            let now = widget::state(app);
            match e.id().as_ref() {
                "show" if now.visible => widget::hide(app),
                "show" => widget::reveal(app),
                "on_top" => widget::set_on_top(app, !now.always_on_top),
                "dock" => widget::set_dock(app, !now.dock),
                "autostart" => widget::set_autostart(app, now.autostart != Some(true)),
                "logs" => crate::logfile::open_folder(app),
                "quit" => app.exit(0),
                _ => {}
            }
        })
        .on_tray_icon_event(|tray, e| match e {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } => widget::reveal(tray.app_handle()),
            // 메뉴를 열기 전에 맞춰 둔다: 자동 실행은 작업 관리자에서도 바뀐다.
            TrayIconEvent::Enter { .. } => {
                widget::publish(tray.app_handle());
            }
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn sync(app: &AppHandle, now: &WidgetState) {
    let Some(items) = app.try_state::<Items>() else { return };
    let _ = items.show.set_text(if now.visible { s::TRAY_HIDE } else { s::TRAY_SHOW });
    let _ = items.on_top.set_checked(now.always_on_top);
    let _ = items.dock.set_checked(now.dock);
    let _ = items.autostart.set_checked(now.autostart == Some(true));
    let _ = items.autostart.set_enabled(now.autostart.is_some());
}
