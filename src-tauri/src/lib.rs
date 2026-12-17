#[cfg(windows)]
mod desktop;
mod google;
#[cfg(windows)]
mod power;
mod strings;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            google::init(app.handle());
            #[cfg(windows)]
            power::init(app.handle());
            #[cfg(windows)]
            if let Some(window) = app.get_webview_window("main")
                && let Err(e) = desktop::init(app.handle(), &window)
            {
                eprintln!("[desktop] init failed: {e}");
            }
            #[cfg(not(windows))]
            let _ = app;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            #[cfg(windows)]
            desktop::desktop_status,
            #[cfg(windows)]
            desktop::desktop_set_method,
            #[cfg(windows)]
            desktop::desktop_input_mode,
            google::auth_status,
            google::auth_login,
            google::auth_cancel,
            google::auth_logout,
            google::auth_verify,
            google::tasks_lists,
            google::tasks_list,
            google::tasks_add,
            google::tasks_set_completed,
            #[cfg(debug_assertions)]
            google::auth_debug_tamper,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
