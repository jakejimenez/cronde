# cli — Cronde CLI Binary

## Purpose
Standalone CLI (`cronde`) for managing scheduled jobs without the GUI. Communicates via direct SQLite access (WAL mode).

## Subcommands
- `cronde add` — Create a new job (--name, --prompt, --cron, --dir, --timeout, --claude-flags)
- `cronde list [--json]` — List all jobs
- `cronde remove <id>` — Delete a job
- `cronde enable/disable <id>` — Toggle job
- `cronde run <id>` — Insert into `pending_triggers` for scheduler pickup
- `cronde logs <id> [--last N]` — Show run history
- `cronde import [--dry-run]` — Scan Claude Code session logs (not yet implemented)
- `cronde import-hook` — Hidden: reads PostToolUse JSON from stdin, deduplicates, inserts job
- `cronde status` — Show scheduler status summary
- `cronde setup` — Register Claude Code PostToolUse hook + install launchd plist (--skip-hook, --skip-autostart)
- `cronde setup --uninstall` — Remove hook from settings.json + unload/remove launchd plist

## Key Details
- Depends on `cronde-core` for all DB operations
- `cronde run` writes to `pending_triggers` table — the app's scheduler picks it up on next tick
- `import-hook` is designed for Claude Code's PostToolUse hook system
- Duration parsing: supports `30m`, `2h`, `300s`, or raw seconds
