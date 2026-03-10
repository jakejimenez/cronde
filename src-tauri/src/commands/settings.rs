use crate::AppState;
use cronde_core::db as core_db;
use std::collections::HashMap;
use tauri::State;

#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<HashMap<String, String>, String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    let settings = core_db::get_all_settings(&conn).map_err(|e| e.to_string())?;
    Ok(settings.into_iter().collect())
}

#[tauri::command]
pub fn update_settings(
    state: State<'_, AppState>,
    settings: HashMap<String, String>,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|e| e.to_string())?;
    for (key, value) in settings {
        core_db::set_setting(&conn, &key, &value).map_err(|e| e.to_string())?;
    }
    Ok(())
}
