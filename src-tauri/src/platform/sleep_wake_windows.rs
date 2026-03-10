use log::info;
use std::cell::RefCell;

thread_local! {
    static APP_HANDLE: RefCell<Option<tauri::AppHandle>> = const { RefCell::new(None) };
}

/// Listen for Windows power broadcast messages to detect system wake.
/// Creates a hidden message-only window and processes WM_POWERBROADCAST.
pub fn listen_for_wake(app: tauri::AppHandle) {
    info!("Starting sleep/wake listener (Windows)");

    APP_HANDLE.with(|h| *h.borrow_mut() = Some(app));

    unsafe {
        use windows::Win32::Foundation::*;
        use windows::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows::Win32::UI::WindowsAndMessaging::*;
        use windows::core::w;

        let instance = GetModuleHandleW(None).unwrap_or_default();
        let class_name = w!("CrondeSleepWakeClass");

        let wc = WNDCLASSW {
            lpfnWndProc: Some(wnd_proc),
            hInstance: instance.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&wc);

        // Create a message-only window (HWND_MESSAGE parent) — invisible, no taskbar entry
        let _hwnd = CreateWindowExW(
            WINDOW_EX_STYLE::default(),
            class_name,
            w!("CrondeSleepWake"),
            WINDOW_STYLE::default(),
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            None,
            Some(instance.into()),
            None,
        );

        // Run message loop — blocks this thread
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn wnd_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::WindowsAndMessaging::DefWindowProcW;

    // WM_POWERBROADCAST = 0x0218, PBT_APMRESUMEAUTOMATIC = 0x0012
    const WM_POWERBROADCAST: u32 = 0x0218;
    const PBT_APMRESUMEAUTOMATIC: usize = 0x0012;

    if msg == WM_POWERBROADCAST && wparam.0 == PBT_APMRESUMEAUTOMATIC {
        info!("Received PBT_APMRESUMEAUTOMATIC — system wake detected");
        APP_HANDLE.with(|h| {
            if let Some(app) = h.borrow().as_ref() {
                let app = app.clone();
                tauri::async_runtime::spawn(async move {
                    crate::scheduler::engine::on_system_wake(&app).await;
                });
            }
        });
        return LRESULT(1);
    }

    DefWindowProcW(hwnd, msg, wparam, lparam)
}
