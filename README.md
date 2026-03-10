# Cronde

Durable scheduling for Claude Code. A menubar app that provides persistent cron scheduling that survives restarts and catches up after sleep.

## Why

Claude Code's built-in cron system is session-scoped — tasks die when you close the terminal, there's no persistence, no catch-up for missed fires, and a 3-day max expiry. Cronde fixes all of that.

## Get Started

### macOS

```bash
curl -fsSL https://raw.githubusercontent.com/jakejimenez/cronde/main/install.sh | bash
```

This installs the menubar app, CLI, Claude Code hook, and launchd autostart in one step.

### Manual Installation

1. Download the latest release from [GitHub Releases](https://github.com/jakejimenez/cronde/releases)
2. Move `Cronde.app` to `/Applications/`
3. Copy `cronde` CLI to `/usr/local/bin/`
4. Run `cronde setup`

### From Source

```bash
npm install
cargo tauri build
cargo build -p cronde --release
./target/release/cronde setup
```

## Features

- **Persistent scheduling** — Jobs survive app restarts and system reboots
- **Sleep catch-up** — Missed jobs fire once on wake (anacron-style), not N times
- **Menubar app** — Compact popover UI, no dock icon, always accessible
- **CLI** — `cronde add`, `cronde list`, `cronde run` and more
- **Claude Code hook** — Auto-import `CronCreate` calls via PostToolUse hook
- **Concurrency control** — Configurable max parallel jobs (default 3)
- **Run history** — Sparkline visualization, stdout/stderr log viewer
- **Notifications** — Native notifications on failure and catch-up events
- **Auto-start** — Login startup integration via launchd

## CLI

The `cronde` CLI manages jobs from your terminal, sharing the same SQLite database as the app.

```bash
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

# Configure hook + autostart (run by installer automatically)
cronde setup

# Remove hook + autostart
cronde setup --uninstall
```

## How It Works

1. A **30-second tick loop** evaluates cron expressions against each job's last scheduled fire time
2. Due jobs spawn `claude -p '<prompt>' --output-format text` as child processes
3. A **semaphore** limits concurrent executions (configurable, default 3)
4. **Sleep detection** uses platform-specific mechanisms (macOS: NSWorkspace) plus an elapsed-time fallback (>90s gap)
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

## Reporting Bugs

File issues at [GitHub Issues](https://github.com/jakejimenez/cronde/issues).

## License

MIT
