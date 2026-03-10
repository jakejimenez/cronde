use crate::AppState;
use cronde_core::db as core_db;
use cronde_core::models::{Job, Run};
use log::{error, info};
use std::io::Write as IoWrite;
use std::process::Stdio;
use tauri::{Emitter, Manager};
use tokio::io::{AsyncBufReadExt, BufReader};

/// Helper to run a database operation using the app state.
fn with_db<F, T>(app: &tauri::AppHandle, f: F) -> Option<T>
where
    F: FnOnce(&rusqlite::Connection) -> T,
{
    let state = app.state::<AppState>();
    let conn = state.db.lock().ok()?;
    Some(f(&conn))
}

pub async fn execute_job(
    app: &tauri::AppHandle,
    job: &Job,
    is_manual: bool,
    is_catchup: bool,
    missed_intervals: u32,
) {
    let run_id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Local::now().to_rfc3339();

    // Set up log paths
    let logs_dir = cronde_core::db::logs_dir().join(&job.id);
    std::fs::create_dir_all(&logs_dir).ok();
    let stdout_path = logs_dir.join(format!("{}.stdout", run_id));
    let stderr_path = logs_dir.join(format!("{}.stderr", run_id));

    let run = Run {
        id: run_id.clone(),
        job_id: job.id.clone(),
        scheduled_fire_time: Some(now.clone()),
        started_at: now.clone(),
        finished_at: None,
        exit_code: None,
        status: "running".to_string(),
        is_catchup,
        missed_intervals: Some(missed_intervals as i32),
        is_manual,
        stdout_path: Some(stdout_path.to_string_lossy().to_string()),
        stderr_path: Some(stderr_path.to_string_lossy().to_string()),
        output_preview: None,
        pid: None,
        created_at: now,
    };

    // Insert run record
    let inserted = with_db(app, |conn| core_db::insert_run(conn, &run));
    match inserted {
        Some(Ok(())) => {}
        Some(Err(e)) => {
            error!("Failed to insert run: {}", e);
            return;
        }
        None => {
            error!("Failed to lock db for run insert");
            return;
        }
    }

    app.emit(
        "job-started",
        serde_json::json!({ "job_id": job.id, "run_id": run_id }),
    )
    .ok();

    info!("Executing job '{}' (run {})", job.name, run_id);

    // Build the prompt
    let prompt = if is_catchup && missed_intervals > 0 {
        format!(
            "[CATCH-UP] This job missed {} interval(s) while sleeping. Original prompt: {}",
            missed_intervals, job.prompt
        )
    } else {
        job.prompt.clone()
    };

    // Read global default model setting
    let default_model = with_db(app, |conn| {
        core_db::get_setting(conn, "default_model").ok().flatten()
    })
    .flatten();

    // Build command
    let mut cmd = tokio::process::Command::new("claude");
    cmd.arg("-p")
        .arg(&prompt)
        .arg("--dangerously-skip-permissions")
        .arg("--output-format")
        .arg("stream-json");

    // Inject global default model (per-job claude_flags with --model will override)
    if let Some(ref model) = default_model {
        if !model.is_empty() {
            cmd.arg("--model").arg(model);
        }
    }

    cmd.current_dir(&job.working_directory)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if let Some(ref flags) = job.claude_flags {
        for flag in flags.split_whitespace() {
            cmd.arg(flag);
        }
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) => {
            error!("Failed to spawn claude: {}", e);
            with_db(app, |conn| {
                core_db::update_run_completed(
                    conn,
                    &run_id,
                    -1,
                    "failed",
                    Some(&format!("Failed to spawn: {}", e)),
                )
                .ok()
            });
            app.emit(
                "job-failed",
                serde_json::json!({
                    "job_id": job.id,
                    "run_id": run_id,
                    "error": format!("Failed to spawn: {}", e),
                }),
            )
            .ok();
            return;
        }
    };

    // Record PID
    if let Some(pid) = child.id() {
        with_db(app, |conn| {
            core_db::update_run_pid(conn, &run_id, pid as i64).ok()
        });
    }

    // Stream stdout line-by-line, parsing stream-json events
    let stdout_handle = child.stdout.take();
    let stderr_handle = child.stderr.take();
    let stderr_path_clone = stderr_path.clone();

    let app_clone = app.clone();
    let run_id_clone = run_id.clone();
    let job_id_clone = job.id.clone();
    let stdout_path_clone = stdout_path.clone();

    let stdout_task = tokio::spawn(async move {
        let mut all_bytes = Vec::new();
        if let Some(stdout) = stdout_handle {
            let reader = BufReader::new(stdout);
            let mut lines = reader.lines();

            // Open file for incremental writes
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&stdout_path_clone)
                .ok();

            while let Ok(Some(line)) = lines.next_line().await {
                if let Some(text) = format_stream_event(&line) {
                    let text_with_newline = format!("{}\n", text);
                    let bytes = text_with_newline.as_bytes();
                    all_bytes.extend_from_slice(bytes);

                    // Write to file incrementally
                    if let Some(ref mut f) = file {
                        f.write_all(bytes).ok();
                        f.flush().ok();
                    }

                    // Emit event for live UI
                    app_clone
                        .emit(
                            "run-output",
                            serde_json::json!({
                                "run_id": run_id_clone,
                                "job_id": job_id_clone,
                                "line": text,
                            }),
                        )
                        .ok();
                }
            }
        }
        all_bytes
    });

    let stderr_task = tokio::spawn(async move {
        if let Some(mut stderr) = stderr_handle {
            let mut buf = Vec::new();
            tokio::io::AsyncReadExt::read_to_end(&mut stderr, &mut buf)
                .await
                .ok();
            std::fs::write(&stderr_path_clone, &buf).ok();
            buf
        } else {
            Vec::new()
        }
    });

    // Await process exit with optional timeout
    let wait_result = if let Some(timeout_secs) = job.max_timeout_secs {
        match tokio::time::timeout(
            tokio::time::Duration::from_secs(timeout_secs as u64),
            child.wait(),
        )
        .await
        {
            Ok(Ok(exit_status)) => {
                let stdout_bytes = stdout_task.await.unwrap_or_default();
                stderr_task.await.ok();
                let exit_code = exit_status.code().unwrap_or(-1);
                let preview = make_preview(&stdout_bytes);
                Ok((exit_code, preview))
            }
            Ok(Err(e)) => Err(format!("Process error: {}", e)),
            Err(_) => {
                child.kill().await.ok();
                Err("Job timed out".to_string())
            }
        }
    } else {
        match child.wait().await {
            Ok(exit_status) => {
                let stdout_bytes = stdout_task.await.unwrap_or_default();
                stderr_task.await.ok();
                let exit_code = exit_status.code().unwrap_or(-1);
                let preview = make_preview(&stdout_bytes);
                Ok((exit_code, preview))
            }
            Err(e) => Err(format!("Process error: {}", e)),
        }
    };

    // Update database with results
    match wait_result {
        Ok((exit_code, preview)) => {
            let status = if exit_code == 0 { "completed" } else { "failed" };

            with_db(app, |conn| {
                core_db::update_run_completed(conn, &run_id, exit_code, status, preview.as_deref())
                    .ok();
                if exit_code == 0 {
                    core_db::update_job_last_completed(conn, &job.id).ok();
                }
            });

            let event = if exit_code == 0 {
                "job-completed"
            } else {
                "job-failed"
            };
            app.emit(
                event,
                serde_json::json!({
                    "job_id": job.id,
                    "run_id": run_id,
                    "exit_code": exit_code,
                }),
            )
            .ok();

            if exit_code != 0 && job.notify_on_fail {
                crate::notifications::send_notification(
                    app,
                    &format!("Job '{}' failed", job.name),
                    preview.as_deref().unwrap_or("No output"),
                );
            }

            info!("Job '{}' {} (exit {})", job.name, status, exit_code);
        }
        Err(e) => {
            with_db(app, |conn| {
                core_db::update_run_completed(conn, &run_id, -1, "timeout", Some(&e)).ok()
            });

            app.emit(
                "job-failed",
                serde_json::json!({
                    "job_id": job.id,
                    "run_id": run_id,
                    "error": e,
                }),
            )
            .ok();

            if job.notify_on_fail {
                crate::notifications::send_notification(
                    app,
                    &format!("Job '{}' timed out", job.name),
                    &e,
                );
            }
        }
    }

    app.emit("job-list-changed", ()).ok();
}

/// Parse a stream-json event line into human-readable text.
fn format_stream_event(line: &str) -> Option<String> {
    let v: serde_json::Value = serde_json::from_str(line).ok()?;
    let event_type = v.get("type")?.as_str()?;

    match event_type {
        "assistant" => {
            let text = v.get("message")?.get("content")?;
            if let Some(arr) = text.as_array() {
                let parts: Vec<String> = arr
                    .iter()
                    .filter_map(|block| {
                        let block_type = block.get("type")?.as_str()?;
                        match block_type {
                            "text" => block.get("text")?.as_str().map(String::from),
                            "tool_use" => {
                                let name = block.get("name")?.as_str()?;
                                Some(format!("[tool_use: {}]", name))
                            }
                            _ => None,
                        }
                    })
                    .collect();
                if parts.is_empty() {
                    None
                } else {
                    Some(parts.join("\n"))
                }
            } else {
                None
            }
        }
        "result" => {
            let text = v.get("result")?.as_str()?;
            if text.is_empty() {
                None
            } else {
                Some(text.to_string())
            }
        }
        "system" => {
            let msg = v.get("message")?.as_str()?;
            Some(format!("[system] {}", msg))
        }
        _ => None,
    }
}

fn make_preview(bytes: &[u8]) -> Option<String> {
    if bytes.is_empty() {
        None
    } else {
        let s = String::from_utf8_lossy(bytes);
        Some(s.chars().take(500).collect())
    }
}
