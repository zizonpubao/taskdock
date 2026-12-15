#[cfg(windows)]
mod desktop;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
