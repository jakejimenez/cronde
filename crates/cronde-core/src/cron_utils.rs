use chrono::{DateTime, Local};
use cron::Schedule;
use std::str::FromStr;

/// Convert a 5-field cron expression to 7-field format for the `cron` crate.
/// 5-field: min hour dom month dow
/// 7-field: sec min hour dom month dow year
pub fn to_seven_field(expr: &str) -> Result<String, String> {
    let fields: Vec<&str> = expr.trim().split_whitespace().collect();
    match fields.len() {
        5 => Ok(format!("0 {} *", expr.trim())),
        6 => Ok(format!("0 {}", expr.trim())),
        7 => Ok(expr.trim().to_string()),
        _ => Err(format!(
            "Invalid cron expression: expected 5, 6, or 7 fields, got {}",
            fields.len()
        )),
    }
}

/// Parse a cron expression (5-field) and return the next fire time after `after`.
pub fn next_fire_after(
    expr: &str,
    after: &DateTime<Local>,
) -> Result<DateTime<Local>, String> {
    let seven = to_seven_field(expr)?;
    let schedule =
        Schedule::from_str(&seven).map_err(|e| format!("Invalid cron expression: {}", e))?;

    schedule
        .after(&after.with_timezone(&Local))
        .next()
        .ok_or_else(|| "No next fire time found".to_string())
}

/// Count how many fire times were missed between `since` and `now`.
pub fn missed_fires_since(
    expr: &str,
    since: &DateTime<Local>,
    now: &DateTime<Local>,
) -> Result<u32, String> {
    let seven = to_seven_field(expr)?;
    let schedule =
        Schedule::from_str(&seven).map_err(|e| format!("Invalid cron expression: {}", e))?;

    let count = schedule
        .after(&since.with_timezone(&Local))
        .take_while(|t| t <= now)
        .count() as u32;

    Ok(count)
}

/// Get the last fire time that should have occurred before `now` since `since`.
pub fn last_missed_fire(
    expr: &str,
    since: &DateTime<Local>,
    now: &DateTime<Local>,
) -> Result<Option<DateTime<Local>>, String> {
    let seven = to_seven_field(expr)?;
    let schedule =
        Schedule::from_str(&seven).map_err(|e| format!("Invalid cron expression: {}", e))?;

    let last = schedule
        .after(&since.with_timezone(&Local))
        .take_while(|t| t <= now)
        .last();

    Ok(last)
}

/// Validate a 5-field cron expression.
pub fn validate_cron(expr: &str) -> Result<(), String> {
    let seven = to_seven_field(expr)?;
    Schedule::from_str(&seven).map_err(|e| format!("Invalid cron expression: {}", e))?;
    Ok(())
}
