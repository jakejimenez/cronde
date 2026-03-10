use crate::AppState;
use cronde_core::db as core_db;
use cronde_core::models::Run;
use tauri::State;

#[tauri::command]
pub fn run_job_now(state: State<'_, AppState>, job_id: String) -> Result<String, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;

    // Verify job exists
    core_db::get_job(&conn, &job_id)
        .map_err(|e| e.to_string())?
        .ok_or("Job not found")?;

    let trigger_id = core_db::insert_pending_trigger(&conn, &job_id)
        .map_err(|e| e.to_string())?;

    Ok(trigger_id)
}

#[tauri::command]
pub fn get_scheduler_status(state: State<'_, AppState>) -> Result<SchedulerStatus, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;

    let running_count = core_db::get_running_count(&conn).map_err(|e| e.to_string())?;
    let jobs = core_db::list_jobs(&conn).map_err(|e| e.to_string())?;
    let enabled_count = jobs.iter().filter(|j| j.enabled).count() as i32;

    let next_fire = jobs
        .iter()
        .filter(|j| j.enabled)
        .filter_map(|j| {
            let after = j
                .last_scheduled_fire
                .as_ref()
                .and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok())
                .map(|dt| dt.with_timezone(&chrono::Local))
                .unwrap_or_else(chrono::Local::now);
            cronde_core::cron_utils::next_fire_after(&j.cron_expression, &after).ok()
        })
        .min()
        .map(|dt| dt.to_rfc3339());

    Ok(SchedulerStatus {
        running_count,
        enabled_count,
        next_fire,
    })
}

#[tauri::command]
pub fn cancel_run(state: State<'_, AppState>, run_id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let run: Run = core_db::get_run(&conn, &run_id)
        .map_err(|e| e.to_string())?
        .ok_or("Run not found")?;

    if run.status != "running" {
        return Err("Run is not currently running".to_string());
    }

    // Kill the process if we have a PID
    if let Some(pid) = run.pid {
        unsafe {
            libc::kill(pid as i32, libc::SIGKILL);
        }
    }

    core_db::update_run_completed(&conn, &run_id, -1, "cancelled", Some("Cancelled by user"))
        .map_err(|e| e.to_string())?;

    Ok(())
}

#[derive(serde::Serialize)]
pub struct SchedulerStatus {
    pub running_count: i32,
    pub enabled_count: i32,
    pub next_fire: Option<String>,
}
