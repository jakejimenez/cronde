use crate::AppState;
use cronde_core::cron_utils;
use cronde_core::db as core_db;
use cronde_core::models::*;
use tauri::State;

#[tauri::command]
pub fn list_jobs(state: State<'_, AppState>) -> Result<Vec<JobWithStatus>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let jobs = core_db::list_jobs(&conn).map_err(|e| e.to_string())?;

    let mut result = Vec::new();
    for job in jobs {
        let next_fire = if job.enabled {
            let after = if let Some(ref last) = job.last_scheduled_fire {
                chrono::DateTime::parse_from_rfc3339(last)
                    .map(|dt| dt.with_timezone(&chrono::Local))
                    .unwrap_or_else(|_| chrono::Local::now())
            } else {
                chrono::Local::now()
            };
            cron_utils::next_fire_after(&job.cron_expression, &after)
                .ok()
                .map(|dt| dt.to_rfc3339())
        } else {
            None
        };

        let last_run_status = core_db::get_last_run_status(&conn, &job.id)
            .map_err(|e| e.to_string())?;
        let active_run_count = core_db::get_active_run_count_for_job(&conn, &job.id)
            .map_err(|e| e.to_string())?;

        result.push(JobWithStatus {
            job,
            next_fire_time: next_fire,
            last_run_status,
            active_run_count,
        });
    }

    Ok(result)
}

#[tauri::command]
pub fn create_job(
    state: State<'_, AppState>,
    request: CreateJobRequest,
) -> Result<Job, String> {
    cron_utils::validate_cron(&request.cron_expression)?;

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let job = core_db::insert_job(&conn, &request).map_err(|e| e.to_string())?;
    Ok(job)
}

#[tauri::command]
pub fn update_job(
    state: State<'_, AppState>,
    id: String,
    request: UpdateJobRequest,
) -> Result<Job, String> {
    if let Some(ref expr) = request.cron_expression {
        cron_utils::validate_cron(expr)?;
    }

    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let job = core_db::update_job(&conn, &id, &request).map_err(|e| e.to_string())?;
    Ok(job)
}

#[tauri::command]
pub fn delete_job(state: State<'_, AppState>, id: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    core_db::delete_job(&conn, &id).map_err(|e| e.to_string())?;
    Ok(())
}

#[tauri::command]
pub fn toggle_job(state: State<'_, AppState>, id: String, enabled: bool) -> Result<Job, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let job = core_db::toggle_job(&conn, &id, enabled).map_err(|e| e.to_string())?;
    Ok(job)
}
