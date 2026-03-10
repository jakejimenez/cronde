use crate::scheduler::executor;
use crate::AppState;
use chrono::Local;
use cronde_core::cron_utils;
use cronde_core::db as core_db;
use log::info;
use tauri::Manager;

pub async fn run_catchup(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let now = Local::now();

    let jobs = {
        let conn = match state.db.lock() {
            Ok(c) => c,
            Err(_) => return,
        };
        core_db::list_jobs(&conn).unwrap_or_default()
    };

    let mut catch_up_count = 0;

    for job in jobs.iter().filter(|j| j.enabled && j.catch_up_on_wake) {
        let last_fire = match &job.last_scheduled_fire {
            Some(s) => match chrono::DateTime::parse_from_rfc3339(s) {
                Ok(dt) => dt.with_timezone(&Local),
                Err(_) => continue,
            },
            None => continue,
        };

        let missed = match cron_utils::missed_fires_since(&job.cron_expression, &last_fire, &now) {
            Ok(m) => m,
            Err(_) => continue,
        };

        if missed == 0 {
            continue;
        }

        info!(
            "Catch-up: job '{}' missed {} interval(s)",
            job.name, missed
        );

        // Update last_scheduled_fire to the last missed fire time
        if let Ok(Some(last_missed)) =
            cron_utils::last_missed_fire(&job.cron_expression, &last_fire, &now)
        {
            let conn = match state.db.lock() {
                Ok(c) => c,
                Err(_) => continue,
            };
            core_db::update_job_last_fire(&conn, &job.id, &last_missed.to_rfc3339()).ok();
        }

        // Fire once for catch-up
        let app_handle = app.clone();
        let job = job.clone();
        tauri::async_runtime::spawn(async move {
            executor::execute_job(&app_handle, &job, false, true, missed).await;
        });

        catch_up_count += 1;
    }

    if catch_up_count > 0 {
        info!("Fired {} catch-up job(s)", catch_up_count);
        crate::notifications::send_notification(
            app,
            "Cronde Catch-Up",
            &format!("Fired {} missed job(s) after sleep", catch_up_count),
        );
    }
}
