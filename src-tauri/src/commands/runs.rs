use crate::AppState;
use cronde_core::db as core_db;
use cronde_core::models::Run;
use tauri::State;

#[tauri::command]
pub fn get_job_runs(
    state: State<'_, AppState>,
    job_id: String,
    limit: Option<i64>,
) -> Result<Vec<Run>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let runs = core_db::get_job_runs(&conn, &job_id, limit.unwrap_or(50))
        .map_err(|e| e.to_string())?;
    Ok(runs)
}

#[tauri::command]
pub fn get_run_output(
    state: State<'_, AppState>,
    run_id: String,
) -> Result<RunOutput, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let run = core_db::get_run(&conn, &run_id)
        .map_err(|e| e.to_string())?
        .ok_or("Run not found")?;

    let stdout = run
        .stdout_path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();

    let stderr = run
        .stderr_path
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .unwrap_or_default();

    Ok(RunOutput {
        run,
        stdout,
        stderr,
    })
}

#[derive(serde::Serialize)]
pub struct RunOutput {
    pub run: Run,
    pub stdout: String,
    pub stderr: String,
}
