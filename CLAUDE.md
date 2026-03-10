# Cronde — Durable Scheduling for Claude Code

## Overview
Cross-platform (macOS, Windows, Linux) menubar app providing persistent, durable cron scheduling for Claude Code tasks. Survives restarts, catches up after sleep (anacron-style).

## Architecture

| Layer | Tech | Location |
|---|---|---|
| Frontend | React 19 + TypeScript + Vite 7 | `src/` |
| App Framework | Tauri v2 (Rust) | `src-tauri/` |
| Shared Library | `cronde-core` crate | `crates/cronde-core/` |
| CLI | `cronde` binary (clap 4) | `cli/` |

**Cargo workspace** with 3 members: `src-tauri`, `crates/cronde-core`, `cli`.

## Key Design Decisions
- **Execution**: Spawns `claude -p '<prompt>' --output-format text` per job fire
- **Storage**: SQLite (rusqlite, WAL mode). Paths: macOS `~/Library/Application Support/com.cronde.app/cronde.db`, Windows `%APPDATA%\cronde\cronde.db`, Linux `~/.config/cronde/cronde.db`
- **Catch-up**: Fire once per missed job on wake (not N times)
- **Scheduler**: 30s tick loop via `tokio::time::interval`, semaphore-based concurrency (default 3)
- **Sleep detection**: Platform-specific (macOS: NSWorkspace, Windows: WM_POWERBROADCAST, Linux: D-Bus/systemd-logind) + elapsed time fallback (>90s)
- **CLI ↔ App**: Direct SQLite access (WAL handles concurrency); `pending_triggers` table for CLI→app communication
- **No dock icon**: macOS uses `NSApplicationActivationPolicy::Accessory`; Windows/Linux use `skipTaskbar: true`
- **One-command install**: `install.sh` downloads release assets, installs app + CLI, runs `cronde setup`
- **`cronde setup`**: Registers PostToolUse hook in `~/.claude/settings.json`, installs launchd plist; `--uninstall` reverses both

## Build Commands
```bash
cargo check              # Rust type check (all workspace members)
npx tsc --noEmit         # TypeScript type check
npx vite build           # Frontend production build
cargo tauri dev          # Full dev mode (launches app + HMR, port 1420)
cargo tauri build        # Production build
```

## Project Structure
```
cronde/
├── src/                        # React frontend
│   ├── App.tsx                 # Root app component
│   ├── main.tsx                # Entry point
│   ├── components/             # UI components
│   │   ├── Header.tsx          # App header
│   │   ├── Footer.tsx          # App footer
│   │   ├── JobList.tsx         # Job list container
│   │   ├── JobRow.tsx          # Individual job row
│   │   ├── JobForm.tsx         # Create/edit job form
│   │   ├── JobDetail.tsx       # Job detail view
│   │   ├── RunHistory.tsx      # Run history display
│   │   ├── RunLogViewer.tsx    # Log output viewer
│   │   └── SettingsPanel.tsx   # Settings UI
│   ├── hooks/                  # React hooks
│   │   ├── useJobs.ts          # Job CRUD state management
│   │   ├── useRuns.ts          # Run history state
│   │   └── useSchedulerEvents.ts # Scheduler event listeners
│   ├── lib/                    # Utilities
│   │   ├── invoke.ts           # Tauri IPC invoke wrappers
│   │   └── types.ts            # TypeScript types/interfaces
│   └── styles/
│       └── globals.css         # Global styles
├── src-tauri/                  # Tauri Rust backend
│   ├── src/
│   │   ├── main.rs             # Binary entry point
│   │   ├── lib.rs              # App setup, state, plugin registration
│   │   ├── tray.rs             # System tray icon + popover toggle + positioning
│   │   ├── notifications.rs    # Native notifications (tauri-plugin-notification)
│   │   ├── commands/           # IPC command handlers
│   │   │   ├── jobs.rs         # Job CRUD commands
│   │   │   ├── runs.rs         # Run history commands
│   │   │   ├── scheduler.rs    # Scheduler control commands
│   │   │   └── settings.rs     # Settings commands
│   │   ├── scheduler/          # Core scheduling logic
│   │   │   ├── engine.rs       # 30s tick loop, cron evaluation
│   │   │   ├── executor.rs     # Spawns claude CLI, captures output
│   │   │   ├── catchup.rs      # Wake/startup missed-job catch-up
│   │   │   └── cron_parser.rs  # Re-exports from cronde-core
│   │   ├── platform/           # Platform-specific code
│   │   │   ├── sleep_wake_macos.rs   # NSWorkspace wake notification
│   │   │   ├── sleep_wake_windows.rs # WM_POWERBROADCAST hidden window
│   │   │   ├── sleep_wake_linux.rs   # D-Bus PrepareForSleep signal
│   │   │   └── dock.rs         # Dock/taskbar hiding
│   │   └── db/                 # Re-exports from cronde-core (no queries here)
│   └── Cargo.toml
├── crates/cronde-core/src/     # Shared library (app + CLI)
│   ├── lib.rs                  # Crate root
│   ├── db.rs                   # All SQL queries (single source of truth)
│   ├── models.rs               # Data models (Job, Run, Settings)
│   └── cron_utils.rs           # Cron expression utilities
├── cli/src/
│   ├── main.rs                 # CLI binary (clap 4)
│   └── setup.rs                # `cronde setup` — hook registration + launchd plist
├── hooks/
│   └── cronde-intercept.sh     # Claude Code PostToolUse hook script
├── install.sh                  # One-command macOS installer (curl | bash)
└── resources/
    └── com.cronde.app.plist    # macOS launchd template
```

## Coding Conventions
- Rust: edition 2021, standard rustfmt
- TypeScript: strict mode (`noUnusedLocals`, `noUnusedParameters`), ESNext modules, React JSX transform
- Database queries live in `cronde-core/src/db.rs` — both app and CLI use them; `src-tauri/src/db/` only re-exports
- Use `with_db()` helper pattern in executor to avoid Tauri state lifetime issues
- Cron expressions are 5-field standard; converted to 7-field internally for `cron` crate
- All IPC commands return `Result<T, String>` for Tauri compatibility
- Frontend uses typed invoke wrappers in `src/lib/invoke.ts`

## SQLite Tables
- `jobs` — scheduled job definitions
- `runs` — execution history with stdout/stderr paths
- `pending_triggers` — CLI→app manual trigger queue
- `settings` — key-value config (max_concurrency, log_retention_days, form_mode)

## Dependencies (key)
**Rust (src-tauri)**:
- `tauri` 2.x (tray-icon; `macos-private-api` on macOS only)
- `tauri-plugin-autostart` 2.x, `tauri-plugin-notification` 2.x
- `rusqlite` 0.32 (bundled SQLite)
- `cron` 0.15, `chrono` 0.4, `tokio` 1.x (full), `uuid` 1.x
- `objc2` 0.6 + `objc2-foundation` 0.3 + `objc2-app-kit` 0.3 + `block2` 0.6 (macOS only)
- `windows` 0.58 (Windows only)
- `dbus` 0.9 (Linux only)
- `clap` 4.x (CLI), `serde`/`serde_json` (serialization)

**Frontend (npm)**:
- `react` 19.x, `react-dom` 19.x
- `@tauri-apps/api` 2.x, `@tauri-apps/plugin-autostart` 2.x, `@tauri-apps/plugin-notification` 2.x
- `vite` 7.x, `typescript` 5.9.x, `@vitejs/plugin-react` 5.x

## Sub-CLAUDE.md Files
Detailed module-level docs exist in:
- `src-tauri/src/scheduler/CLAUDE.md` — scheduler internals
- `src/CLAUDE.md` — frontend architecture
- `src/components/CLAUDE.md` — component details
