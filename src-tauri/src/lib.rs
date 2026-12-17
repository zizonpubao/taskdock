// log! 매크로를 다른 모듈에서 쓰므로 가장 먼저.
#[macro_use]
mod logfile;

#[cfg(windows)]
mod desktop;
mod google;
#[cfg(windows)]
mod placement;
#[cfg(windows)]
mod power;
#[cfg(windows)]
mod settings;
mod strings;
#[cfg(windows)]
mod tray;
#[cfg(windows)]
mod widget;

#[cfg(windows)]
use tauri::Manager;
use tauri::RunEvent;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut context = tauri::generate_context!();
    if tauri::is_dev() {
        // 설치해서 쓰는 위젯과 개발용을 함께 켤 수 있게 중복 실행 확인·설정 파일·웹뷰 저장소를 나눈다.
        // 로그인은 공유한다 (google::store의 이름은 그대로).
        context.config_mut().identifier.push_str(".dev");
    }
    let builder = tauri::Builder::default();
    // 다른 것보다 먼저 등록해야 두 번째 실행이 창을 만들기 전에 끝난다.
    #[cfg(windows)]
    let builder = builder
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            log!("[app] 이미 켜져 있는데 다시 실행함");
            widget::reveal(app);
        }))
        .on_window_event(|window, event| {
            // Alt+F4는 끝내지 않고 트레이로 숨긴다. 끝내기는 트레이 메뉴에서.
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                widget::hide(window.app_handle());
            }
        });
    builder
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            logfile::init(app.handle());
            google::init(app.handle());
            #[cfg(windows)]
            {
                power::init(app.handle());
                settings::init(app.handle());
                if let Some(window) = app.get_webview_window("main") {
                    widget::init(app.handle(), &window);
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            #[cfg(windows)]
            desktop::desktop_status,
            #[cfg(windows)]
            desktop::desktop_set_method,
            #[cfg(windows)]
            desktop::desktop_input_mode,
            #[cfg(windows)]
            widget::widget_state,
            #[cfg(windows)]
            widget::widget_set_on_top,
            #[cfg(windows)]
            widget::widget_set_dock,
            #[cfg(windows)]
            widget::widget_set_autostart,
            #[cfg(windows)]
            widget::widget_hide,
            #[cfg(windows)]
            widget::widget_resize,
            logfile::log_ui,
            google::auth_status,
            google::auth_login,
            google::auth_cancel,
            google::auth_logout,
            google::auth_verify,
            google::tasks_lists,
            google::tasks_list,
            google::tasks_add,
            google::tasks_set_completed,
            google::tasks_update,
            google::tasks_delete,
            #[cfg(debug_assertions)]
            google::auth_debug_tamper,
        ])
        .build(context)
        .expect("error while running tauri application")
        .run(|_app, event| {
            if let RunEvent::Exit = event {
                log!("[app] 종료");
            }
        });
}
