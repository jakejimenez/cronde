use log::info;

/// Hide the dock/taskbar icon. On macOS, uses NSApplicationActivationPolicy::Accessory.
/// On Windows/Linux, this is a no-op — handled by `skipTaskbar: true` in tauri.conf.json.
pub fn hide_dock_icon() {
    #[cfg(target_os = "macos")]
    {
        use objc2_app_kit::NSApplication;
        use objc2_app_kit::NSApplicationActivationPolicy;
        use objc2_foundation::MainThreadMarker;

        if let Some(mtm) = MainThreadMarker::new() {
            let app = NSApplication::sharedApplication(mtm);
            app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
            info!("Dock icon hidden (Accessory activation policy)");
        } else {
            log::warn!("Cannot hide dock icon: not on main thread");
        }
    }

    #[cfg(not(target_os = "macos"))]
    {
        info!("Dock icon hiding handled by window config (skipTaskbar)");
    }
}
