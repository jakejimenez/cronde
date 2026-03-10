pub mod dock;

#[cfg(target_os = "macos")]
mod sleep_wake_macos;

#[cfg(target_os = "windows")]
mod sleep_wake_windows;

#[cfg(target_os = "linux")]
mod sleep_wake_linux;

/// Start the platform-specific sleep/wake listener.
/// Must be called from a dedicated thread (not async).
/// Falls back to engine.rs elapsed-time detection on unsupported platforms.
pub fn listen_for_wake(app: tauri::AppHandle) {
    #[cfg(target_os = "macos")]
    sleep_wake_macos::listen_for_wake(app);

    #[cfg(target_os = "windows")]
    sleep_wake_windows::listen_for_wake(app);

    #[cfg(target_os = "linux")]
    sleep_wake_linux::listen_for_wake(app);

    #[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
    {
        let _ = app;
        log::warn!("Sleep/wake detection not available on this platform; using elapsed-time fallback only");
        loop {
            std::thread::sleep(std::time::Duration::from_secs(3600));
        }
    }
}
