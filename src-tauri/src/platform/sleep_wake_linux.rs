use log::info;

/// Listen for system wake events via D-Bus (systemd-logind).
/// Watches for `org.freedesktop.login1.Manager.PrepareForSleep(false)` signal.
pub fn listen_for_wake(app: tauri::AppHandle) {
    info!("Starting sleep/wake listener (Linux/D-Bus)");

    let conn = match dbus::blocking::Connection::new_system() {
        Ok(c) => c,
        Err(e) => {
            log::error!(
                "Failed to connect to system D-Bus: {e}. \
                 Sleep/wake detection will rely on elapsed-time fallback in engine.rs."
            );
            // Keep thread alive so the spawn in lib.rs doesn't exit
            loop {
                std::thread::sleep(std::time::Duration::from_secs(3600));
            }
        }
    };

    // Subscribe to PrepareForSleep signal from systemd-logind
    let match_rule = "type='signal',\
                      interface='org.freedesktop.login1.Manager',\
                      member='PrepareForSleep',\
                      path='/org/freedesktop/login1'";

    conn.add_match(match_rule, move |_: (), _conn, msg| {
        // PrepareForSleep(boolean going_to_sleep)
        // true  = system is going to sleep
        // false = system is waking up
        if let Some(false) = msg.get1::<bool>() {
            info!("Received PrepareForSleep(false) — system wake detected");
            let app_clone = app.clone();
            tauri::async_runtime::spawn(async move {
                crate::scheduler::engine::on_system_wake(&app_clone).await;
            });
        }
        true // keep listening
    })
    .expect("Failed to register D-Bus signal handler for PrepareForSleep");

    // Process D-Bus messages in a blocking loop
    loop {
        if conn.process(std::time::Duration::from_millis(1000)).is_err() {
            std::thread::sleep(std::time::Duration::from_secs(1));
        }
    }
}
