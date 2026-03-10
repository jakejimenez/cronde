use log::warn;
use tauri_plugin_notification::NotificationExt;

pub fn send_notification(app: &tauri::AppHandle, title: &str, body: &str) {
    if let Err(e) = app.notification().builder().title(title).body(body).show() {
        warn!("Failed to send notification: {}", e);
    }
}
