# Cronde

Durable scheduling for Claude Code. A cross-platform (macOS, Windows, Linux) menubar app that provides persistent cron scheduling that survives restarts and catches up after sleep.

## Why

Claude Code's built-in cron system is session-scoped — tasks die when you close the terminal, there's no persistence, no catch-up for missed fires, and a 3-day max expiry. Cronde fixes all of that.

## Features

- **Persistent scheduling** — Jobs survive app restarts and system reboots
- **Sleep catch-up** — Missed jobs fire once on wake (anacron-style), not N times
- **Menubar app** — Compact popover UI, no dock icon, always accessible
- **CLI** — `cronde add`, `cronde list`, `cronde run` and more
- **Claude Code hook** — Auto-import `CronCreate` calls via PostToolUse hook
- **Concurrency control** — Configurable max parallel jobs (default 3)
- **Run history** — Sparkline visualization, stdout/stderr log viewer
- **Notifications** — Native notifications on failure and catch-up events
- **Auto-start** — Login startup integration (launchd on macOS, registry on Windows, autostart on Linux)

## Requirements

- macOS 13+, Windows 10+, or Linux (X11/Wayland with system tray support)
- [Rust](https://rustup.rs/) (stable)
- [Node.js](https://nodejs.org/) 18+
- [Claude Code](https://claude.ai/claude-code) installed and on PATH

## Getting Started

```bash
# Install dependencies
npm install

# Run in development mode
cargo tauri dev

# Build for production
cargo tauri build
```

## CLI

The `cronde` CLI manages jobs from your terminal, sharing the same SQLite database as the app.

```bash
# Build the CLI
cargo build -p cronde --release

# Add a job
cronde add --name "Daily review" --prompt "Review recent changes" --cron "0 9 * * *" --dir ~/project

# List jobs
cronde list

# Trigger a job immediately
cronde run <job-id>

# View run logs
cronde logs <job-id> --last 5

# Check status
cronde status
```

## Claude Code Integration

Cronde can automatically import cron jobs created by Claude Code. Add this to your `~/.claude/settings.json`:

```json
{
  "hooks": {
    "PostToolUse": [{
      "matcher": "CronCreate",
      "hooks": [{ "type": "command", "command": "cronde import-hook" }]
    }]
  }
}
```

## How It Works

1. A **30-second tick loop** evaluates cron expressions against each job's last scheduled fire time
2. Due jobs spawn `claude -p '<prompt>' --output-format text` as child processes
3. A **semaphore** limits concurrent executions (configurable, default 3)
4. **Sleep detection** uses platform-specific mechanisms (macOS: NSWorkspace, Windows: WM_POWERBROADCAST, Linux: D-Bus/systemd-logind) plus an elapsed-time fallback (>90s gap)
5. On wake, **catch-up logic** counts missed intervals per job and fires once with a `[CATCH-UP]` prefix
6. The CLI communicates with the app via a shared SQLite database (WAL mode) and a `pending_triggers` table

## Architecture

```
┌─────────────────────────────────────────────┐
│  Menubar Popover (React + TypeScript)       │
│  Components → Hooks → Tauri IPC             │
├─────────────────────────────────────────────┤
│  Tauri Backend (Rust)                       │
│  Commands │ Scheduler │ Platform │ Tray     │
├─────────────────────────────────────────────┤
│  cronde-core (shared library)               │
│  SQLite DB │ Models │ Cron Utils            │
├──────────────────────┬──────────────────────┤
│  Tauri App           │  CLI (cronde)        │
│  (menubar daemon)    │  (terminal tool)     │
└──────────────────────┴──────────────────────┘
```

## Project Structure

```
cronde/
├── src/                    React frontend
│   ├── components/         UI components (JobList, JobForm, etc.)
│   ├── hooks/              Tauri invoke wrappers + event listeners
│   └── lib/                TypeScript types + typed invoke helpers
├── src-tauri/              Tauri v2 Rust backend
│   └── src/
│       ├── commands/       IPC handlers (jobs, runs, scheduler, settings)
│       ├── scheduler/      Tick loop, executor, catch-up logic
│       └── platform/       Sleep/wake detection + dock hiding (per OS)
├── crates/cronde-core/     Shared lib (DB, models, cron utils)
├── cli/                    Standalone CLI binary
├── hooks/                  Claude Code PostToolUse hook script
└── resources/              launchd plist template
```

## License

MIT
