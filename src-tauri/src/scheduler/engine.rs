use crate::scheduler::{catchup, executor};
use crate::AppState;
use chrono::Local;
use cronde_core::cron_utils;
use cronde_core::db as core_db;
use log::{error, info};
use std::time::Instant;
use tauri::{Emitter, Manager};
use tokio::sync::Semaphore;
use std::sync::Arc;

const TICK_INTERVAL_SECS: u64 = 30;
const SLEEP_THRESHOLD_SECS: u64 = 90;

pub async fn start_scheduler(app: tauri::AppHandle) {
    info!("Scheduler starting");

    // Run catch-up on startup
    catchup::run_catchup(&app).await;

    let mut interval = tokio::time::interval(tokio::time::Duration::from_secs(TICK_INTERVAL_SECS));
    let mut last_tick = Instant::now();

    loop {
        interval.tick().await;

        let elapsed = last_tick.elapsed().as_secs();
        last_tick = Instant::now();

        // Detect sleep (fallback mechanism)
        if elapsed > SLEEP_THRESHOLD_SECS {
            info!("Sleep detected ({}s elapsed), running catch-up", elapsed);
            app.emit("scheduler-wake", ()).ok();
            catchup::run_catchup(&app).await;
        }

        tick(&app).await;
    }
}

/// Called by the platform sleep/wake listener when a system wake event is detected.
pub async fn on_system_wake(app: &tauri::AppHandle) {
    info!("System wake detected via NSWorkspace notification");
    app.emit("scheduler-wake", ()).ok();
    catchup::run_catchup(app).await;
}

async fn tick(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let now = Local::now();

    // Get concurrency limit
    let max_concurrency = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(e) => {
                error!("Failed to lock db: {}", e);
                return;
            }
        };
        core_db::get_setting(&conn, "max_concurrency")
            .ok()
            .flatten()
            .and_then(|v| v.parse::<usize>().ok())
            .unwrap_or(3)
    };

    let semaphore = Arc::new(Semaphore::new(max_concurrency));

    // Get enabled jobs
    let jobs = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(e) => {
                error!("Failed to lock db: {}", e);
                return;
            }
        };
        match core_db::list_jobs(&conn) {
            Ok(j) => j,
            Err(e) => {
                error!("Failed to list jobs: {}", e);
                return;
            }
        }
    };

    // Check pending triggers
    let triggers = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(e) => {
                error!("Failed to lock db: {}", e);
                return;
            }
        };
        core_db::get_and_clear_pending_triggers(&conn).unwrap_or_default()
    };

    // Handle manual triggers
    for trigger in triggers {
        if let Some(job) = jobs.iter().find(|j| j.id == trigger.job_id) {
            let app_handle = app.clone();
            let job = job.clone();
            let sem = semaphore.clone();
            tauri::async_runtime::spawn(async move {
                let _permit = sem.acquire().await.ok();
                executor::execute_job(&app_handle, &job, true, false, 0).await;
            });
        }
    }

    // Evaluate cron for each enabled job
    for job in jobs.iter().filter(|j| j.enabled) {
        let after = if let Some(ref last) = job.last_scheduled_fire {
            match chrono::DateTime::parse_from_rfc3339(last) {
                Ok(dt) => dt.with_timezone(&Local),
                Err(_) => now - chrono::Duration::minutes(1),
            }
        } else {
            now - chrono::Duration::minutes(1)
        };

        let next = match cron_utils::next_fire_after(&job.cron_expression, &after) {
            Ok(n) => n,
            Err(_) => continue,
        };

        if next <= now {
            // Job is due
            if !job.allow_parallel {
                let conn = match state.db.lock() {
                    Ok(c) => c,
                    Err(_) => continue,
                };
                let active = core_db::get_active_run_count_for_job(&conn, &job.id).unwrap_or(0);
                if active > 0 {
                    continue;
                }
            }

            // Update last_scheduled_fire
            {
                let conn = match state.db.lock() {
                    Ok(c) => c,
                    Err(_) => continue,
                };
                core_db::update_job_last_fire(&conn, &job.id, &next.to_rfc3339()).ok();
            }

            let app_handle = app.clone();
            let job = job.clone();
            let sem = semaphore.clone();
            tauri::async_runtime::spawn(async move {
                let _permit = sem.acquire().await.ok();
                executor::execute_job(&app_handle, &job, false, false, 0).await;
            });
        }
    }

    // Update last tick timestamp
    {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return,
        };
        core_db::set_setting(&conn, "last_tick_at", &now.to_rfc3339()).ok();
    }
}
