# scheduler — Core Scheduling Engine

## Overview
The scheduler is the heart of Cronde. It evaluates cron expressions, dispatches job execution, detects sleep/wake, and handles catch-up.

## Modules

### engine.rs (169 lines)
- `start_scheduler()` — Entry point, runs catch-up on startup, then enters 30s tick loop
- `on_system_wake()` — Called by sleep_wake listener, emits event + runs catch-up
- `tick()` — Each tick: check pending triggers, evaluate cron for all enabled jobs, dispatch due jobs
- **Concurrency**: Reads `max_concurrency` from settings, creates `Arc<Semaphore>`, each job acquires a permit
- **Sleep detection fallback**: If elapsed since last tick > 90s (3× interval), treats as sleep recovery
- **Cron evaluation**: Computes `next_fire_after(last_scheduled_fire)`, fires if `<= now`
- **Parallel guard**: Skips job if `allow_parallel=false` and active runs exist

### executor.rs (273 lines)
- `execute_job()` — Full lifecycle: create run record → spawn process → capture output → update DB → emit events → notify
- `with_db()` helper — Avoids Tauri `State` lifetime issues by acquiring and releasing lock in a closure
- `make_preview()` — First 500 chars of stdout for quick UI display
- **Process management**: Takes stdout/stderr handles, spawns separate tokio tasks to read them, then awaits process exit
- **Timeout**: Uses `tokio::time::timeout` wrapping `child.wait()`, kills on timeout
- **Catch-up prompt**: Prefixes `[CATCH-UP] This job missed N interval(s)...` to the prompt

### catchup.rs (75 lines)
- `run_catchup()` — Called on startup and wake events
- For each enabled job with `catch_up_on_wake=true`: counts missed intervals since `last_scheduled_fire`
- Fires **once** per missed job (not N times) — anacron-style
- Updates `last_scheduled_fire` to the last missed fire time
- Sends macOS notification summarizing catch-up count

### cron_parser.rs
- Re-exports from `cronde_core::cron_utils`

## Critical Invariants
- `last_scheduled_fire` is updated to the **scheduled** time (not wall clock) when a job is dispatched
- Catch-up always fires at most once per job per wake event
- The semaphore is created fresh each tick (not persisted) — this is intentional for dynamic concurrency changes
- DB lock is held as briefly as possible — never across async `.await` points
