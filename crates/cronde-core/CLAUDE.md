# cronde-core — Shared Library

## Purpose
Shared between the Tauri app (`src-tauri`) and CLI (`cli`). Contains all database logic, models, and cron utilities.

## Modules
- `db.rs` — SQLite open/migrate, all CRUD queries (jobs, runs, triggers, settings, cleanup)
- `models.rs` — Serde-serializable structs: Job, Run, PendingTrigger, CreateJobRequest, UpdateJobRequest, JobWithStatus
- `cron_utils.rs` — 5→7 field cron adapter, next_fire_after, missed_fires_since, last_missed_fire, validate_cron

## Key Details
- `open_db()` creates the DB directory, opens with WAL mode + foreign keys, runs migrations
- DB paths (via `dirs` crate): macOS `~/Library/Application Support/com.cronde.app/cronde.db`, Windows `%APPDATA%\cronde\cronde.db`, Linux `~/.config/cronde/cronde.db`
- Logs dir: same base directory + `/logs/`
- Boolean fields stored as INTEGER (0/1) in SQLite, mapped to bool in Rust structs
- `get_and_clear_pending_triggers()` is atomic: SELECT then DELETE in same call
- `cleanup_old_runs()` respects retention_days, skips running jobs

## Adding New Queries
Add all new SQL functions to `db.rs`. Both the app and CLI depend on this crate for DB access.
