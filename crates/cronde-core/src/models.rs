use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Job {
    pub id: String,
    pub name: String,
    pub prompt: String,
    pub cron_expression: String,
    pub working_directory: String,
    pub enabled: bool,
    pub recurring: bool,
    pub max_timeout_secs: Option<i64>,
    pub claude_flags: Option<String>,
    pub catch_up_on_wake: bool,
    pub notify_on_fail: bool,
    pub allow_parallel: bool,
    pub last_scheduled_fire: Option<String>,
    pub last_completed_at: Option<String>,
    pub source: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Run {
    pub id: String,
    pub job_id: String,
    pub scheduled_fire_time: Option<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub exit_code: Option<i32>,
    pub status: String,
    pub is_catchup: bool,
    pub missed_intervals: Option<i32>,
    pub is_manual: bool,
    pub stdout_path: Option<String>,
    pub stderr_path: Option<String>,
    pub output_preview: Option<String>,
    pub pid: Option<i64>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PendingTrigger {
    pub id: String,
    pub job_id: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateJobRequest {
    pub name: String,
    pub prompt: String,
    pub cron_expression: String,
    pub working_directory: String,
    pub recurring: Option<bool>,
    pub max_timeout_secs: Option<i64>,
    pub claude_flags: Option<String>,
    pub catch_up_on_wake: Option<bool>,
    pub notify_on_fail: Option<bool>,
    pub allow_parallel: Option<bool>,
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateJobRequest {
    pub name: Option<String>,
    pub prompt: Option<String>,
    pub cron_expression: Option<String>,
    pub working_directory: Option<String>,
    pub recurring: Option<bool>,
    pub max_timeout_secs: Option<Option<i64>>,
    pub claude_flags: Option<Option<String>>,
    pub catch_up_on_wake: Option<bool>,
    pub notify_on_fail: Option<bool>,
    pub allow_parallel: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JobWithStatus {
    pub job: Job,
    pub next_fire_time: Option<String>,
    pub last_run_status: Option<String>,
    pub active_run_count: i32,
}
