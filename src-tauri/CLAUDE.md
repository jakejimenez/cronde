# src-tauri — Tauri v2 Rust Backend

## Structure
- `src/lib.rs` — App setup: state management, plugin registration, tray/scheduler/wake listener init
- `src/commands/` — Tauri IPC handlers (jobs CRUD, runs, scheduler control, settings)
- `src/scheduler/` — Core scheduling logic
  - `engine.rs` — 30s tick loop, cron evaluation, pending trigger processing
  - `executor.rs` — Spawns `claude -p`, captures stdout/stderr, manages timeouts
  - `catchup.rs` — Wake/startup catch-up: count missed intervals, fire once per job
  - `cron_parser.rs` — Re-exports from cronde-core
- `src/platform/` — Platform-specific code, dispatched via `mod.rs`
  - `sleep_wake_macos.rs` — NSWorkspace wake notification via objc2/block2
  - `sleep_wake_windows.rs` — WM_POWERBROADCAST via hidden message-only window
  - `sleep_wake_linux.rs` — D-Bus PrepareForSleep signal from systemd-logind
  - `dock.rs` — Hide dock icon (macOS: Accessory policy; others: no-op, uses skipTaskbar)
- `src/tray.rs` — System tray icon (programmatic RGBA), left-click toggles main window, platform-aware positioning (top-right on macOS/Linux, above taskbar on Windows)
- `src/notifications.rs` — Native notifications via tauri-plugin-notification (cross-platform)

## Patterns
- `AppState` holds `Mutex<Connection>` — all DB access goes through this
- `with_db()` helper in executor avoids state lifetime issues with Tauri's `State` wrapper
- Scheduler runs as a `tauri::async_runtime::spawn` task
- Sleep/wake listener runs on a dedicated `std::thread` (not async)
- All commands return `Result<T, String>` for Tauri IPC compatibility

## Config
- `tauri.conf.json`: macOSPrivateApi enabled (ignored on non-macOS), single borderless window (380x520), skipTaskbar
- `capabilities/default.json`: core, autostart, notification, event, window drag permissions
- Platform deps are conditional: `objc2` (macOS), `windows` (Windows), `dbus` (Linux)

## Important
- The `db/mod.rs` re-exports from `cronde-core` — do not add queries here, add them to `cronde-core/src/db.rs`
- Icons are programmatically generated RGBA in `tray.rs` — placeholder PNGs exist in `icons/`
