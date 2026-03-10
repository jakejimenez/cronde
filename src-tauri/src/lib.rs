mod commands;
mod db;
mod notifications;
mod platform;
mod scheduler;
mod tray;

use rusqlite::Connection;
use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Connection>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();

    let db_path = cronde_core::db::default_db_path();
    let conn = cronde_core::db::open_db(&db_path).expect("Failed to open database");

    let state = AppState {
        db: Mutex::new(conn),
    };

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_notification::init())
        .manage(state)
        .setup(|app| {
            // Hide from dock on macOS
            platform::dock::hide_dock_icon();

            // Set up tray icon
            tray::create_tray(app)?;

            // Start the scheduler
            let app_handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                scheduler::engine::start_scheduler(app_handle).await;
            });

            // Start sleep/wake listener (platform-specific)
            let app_handle2 = app.handle().clone();
            std::thread::spawn(move || {
                platform::listen_for_wake(app_handle2);
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::jobs::list_jobs,
            commands::jobs::create_job,
            commands::jobs::update_job,
            commands::jobs::delete_job,
            commands::jobs::toggle_job,
            commands::runs::get_job_runs,
            commands::runs::get_run_output,
            commands::scheduler::run_job_now,
            commands::scheduler::get_scheduler_status,
            commands::scheduler::cancel_run,
            commands::settings::get_settings,
            commands::settings::update_settings,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
