mod commands;
mod host;
mod snapshot;
mod tray;
mod updater;
use tauri::WindowEvent;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(commands::AppState::default())
        .setup(|app| {
            tray::install(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_accounts,
            commands::read_usage,
            commands::save_usage,
            commands::delete_account,
            commands::update_account_meta,
            commands::set_ui_locale,
            commands::get_launch_at_login,
            commands::set_launch_at_login_enabled,
            commands::check_for_updates,
            commands::download_update,
            commands::install_update_and_relaunch
        ])
        .run(tauri::generate_context!())
        .expect("Antigravity Switcher dừng vì lỗi.");
}
