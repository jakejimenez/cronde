use log::info;

/// Listen for macOS wake notifications and trigger catch-up.
/// Must be called from a dedicated thread (not async).
pub fn listen_for_wake(app: tauri::AppHandle) {
    info!("Starting sleep/wake listener");

    unsafe {
        let workspace = objc2_app_kit::NSWorkspace::sharedWorkspace();
        let center = workspace.notificationCenter();

        let wake_name =
            objc2_foundation::NSString::from_str("NSWorkspaceDidWakeNotification");

        let app_clone = app.clone();

        let block = block2::RcBlock::new(move |_notif: *mut objc2::runtime::AnyObject| {
            info!("Received NSWorkspaceDidWakeNotification");
            let app = app_clone.clone();
            tauri::async_runtime::spawn(async move {
                crate::scheduler::engine::on_system_wake(&app).await;
            });
        });

        // Register observer using msg_send! (non-deprecated)
        #[allow(deprecated)]
        let _: objc2::rc::Retained<objc2::runtime::AnyObject> = objc2::msg_send_id![
            &*center,
            addObserverForName: &*wake_name,
            object: std::ptr::null::<objc2::runtime::AnyObject>(),
            queue: std::ptr::null::<objc2::runtime::AnyObject>(),
            usingBlock: &*block
        ];
    }

    // Keep the thread alive
    loop {
        std::thread::sleep(std::time::Duration::from_secs(3600));
    }
}
