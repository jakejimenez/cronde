use tauri::{
    image::Image,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    Manager, PhysicalPosition,
};

pub fn create_tray(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let quit = MenuItem::with_id(app, "quit", "Quit Cronde", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&quit])?;

    // Create a simple 16x16 gray RGBA icon as template
    let size = 16u32;
    let mut rgba = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            // Simple clock-like icon: circle outline
            let cx = (x as f32) - 7.5;
            let cy = (y as f32) - 7.5;
            let dist = (cx * cx + cy * cy).sqrt();
            let alpha = if (5.5..=7.0).contains(&dist) {
                255u8
            } else if dist <= 1.0 {
                255u8 // center dot
            } else if cx.abs() < 0.8 && cy < 0.0 && cy > -5.0 {
                200u8 // minute hand
            } else if cy.abs() < 0.8 && cx > 0.0 && cx < 4.0 {
                200u8 // hour hand
            } else {
                0u8
            };
            rgba.extend_from_slice(&[255, 255, 255, alpha]);
        }
    }
    let icon = Image::new_owned(rgba, size, size);

    let _tray = TrayIconBuilder::new()
        .icon(icon)
        .icon_as_template(true)
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(window) = app.get_webview_window("main") {
                    if window.is_visible().unwrap_or(false) {
                        window.hide().ok();
                    } else {
                        // Position window near system tray area
                        if let Ok(Some(monitor)) = window.current_monitor() {
                            let monitor_size = monitor.size();
                            let monitor_pos = monitor.position();
                            if let Ok(win_size) = window.outer_size() {
                                let x = monitor_pos.x + monitor_size.width as i32 - win_size.width as i32 - 12;

                                // macOS: menu bar at top (~30px offset)
                                // Windows: taskbar typically at bottom (~48px from bottom)
                                // Linux: most DEs have a top panel, similar to macOS
                                #[cfg(target_os = "windows")]
                                let y = monitor_pos.y + monitor_size.height as i32 - win_size.height as i32 - 48;
                                #[cfg(not(target_os = "windows"))]
                                let y = monitor_pos.y + 30;

                                window.set_position(PhysicalPosition::new(x, y)).ok();
                            }
                        }
                        window.show().ok();
                        window.set_focus().ok();
                    }
                }
            }
        })
        .on_menu_event(|app, event| {
            if event.id.as_ref() == "quit" {
                app.exit(0);
            }
        })
        .build(app)?;

    Ok(())
}
