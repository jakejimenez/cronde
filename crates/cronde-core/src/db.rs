use crate::models::*;
use rusqlite::{params, Connection, Result as SqlResult};
use std::path::PathBuf;

/// Get the default database path.
pub fn default_db_path() -> PathBuf {
    let base = dirs_db_path();
    base.join("cronde.db")
}

fn dirs_db_path() -> PathBuf {
    #[cfg(target_os = "macos")]
    {
        // Keep existing macOS path for backward compatibility with existing installs
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
            .join("com.cronde.app")
    }
    #[cfg(not(target_os = "macos"))]
    {
        // Windows: C:\Users\<user>\AppData\Roaming\cronde\
        // Linux:   ~/.config/cronde/
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("cronde")
    }
}

/// Get the default logs directory.
pub fn logs_dir() -> PathBuf {
    dirs_db_path().join("logs")
}

/// Open (or create) the database and run migrations.
pub fn open_db(path: &std::path::Path) -> SqlResult<Connection> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).ok();
    }
    let conn = Connection::open(path)?;
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    migrate(&conn)?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> SqlResult<()> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS jobs (
            id                TEXT PRIMARY KEY,
            name              TEXT NOT NULL,
            prompt            TEXT NOT NULL,
            cron_expression   TEXT NOT NULL,
            working_directory TEXT NOT NULL,
            enabled           INTEGER NOT NULL DEFAULT 1,
            recurring         INTEGER NOT NULL DEFAULT 1,
            max_timeout_secs  INTEGER DEFAULT NULL,
            claude_flags      TEXT DEFAULT NULL,
            catch_up_on_wake  INTEGER NOT NULL DEFAULT 1,
            notify_on_fail    INTEGER NOT NULL DEFAULT 1,
            allow_parallel    INTEGER NOT NULL DEFAULT 0,
            last_scheduled_fire TEXT,
            last_completed_at   TEXT,
            source            TEXT NOT NULL DEFAULT 'ui',
            created_at        TEXT NOT NULL,
            updated_at        TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS runs (
            id                  TEXT PRIMARY KEY,
            job_id              TEXT NOT NULL REFERENCES jobs(id) ON DELETE CASCADE,
            scheduled_fire_time TEXT,
            started_at          TEXT NOT NULL,
            finished_at         TEXT,
            exit_code           INTEGER,
            status              TEXT NOT NULL DEFAULT 'running',
            is_catchup          INTEGER NOT NULL DEFAULT 0,
            missed_intervals    INTEGER DEFAULT 0,
            is_manual           INTEGER NOT NULL DEFAULT 0,
            stdout_path         TEXT,
            stderr_path         TEXT,
            output_preview      TEXT,
            pid                 INTEGER,
            created_at          TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_runs_job_id ON runs(job_id);
        CREATE INDEX IF NOT EXISTS idx_runs_started_at ON runs(started_at);

        CREATE TABLE IF NOT EXISTS pending_triggers (
            id         TEXT PRIMARY KEY,
            job_id     TEXT NOT NULL REFERENCES jobs(id),
            created_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS settings (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        INSERT OR IGNORE INTO settings (key, value) VALUES ('default_model', 'sonnet');
        INSERT OR IGNORE INTO settings (key, value) VALUES ('max_concurrency', '3');
        INSERT OR IGNORE INTO settings (key, value) VALUES ('log_retention_days', '30');
        INSERT OR IGNORE INTO settings (key, value) VALUES ('form_mode', 'simple');
        ",
    )?;
    Ok(())
}

// ── Job queries ──────────────────────────────────────────────────────────

pub fn insert_job(conn: &Connection, req: &CreateJobRequest) -> SqlResult<Job> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Local::now().to_rfc3339();
    let source = req.source.as_deref().unwrap_or("ui");
    let recurring = req.recurring.unwrap_or(true);
    let catch_up = req.catch_up_on_wake.unwrap_or(true);
    let notify = req.notify_on_fail.unwrap_or(true);
    let parallel = req.allow_parallel.unwrap_or(false);

    conn.execute(
        "INSERT INTO jobs (id, name, prompt, cron_expression, working_directory, enabled, recurring,
         max_timeout_secs, claude_flags, catch_up_on_wake, notify_on_fail, allow_parallel, source, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, 1, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)",
        params![
            id,
            req.name,
            req.prompt,
            req.cron_expression,
            req.working_directory,
            recurring as i32,
            req.max_timeout_secs,
            req.claude_flags,
            catch_up as i32,
            notify as i32,
            parallel as i32,
            source,
            now,
            now,
        ],
    )?;

    get_job(conn, &id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

pub fn get_job(conn: &Connection, id: &str) -> SqlResult<Option<Job>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, prompt, cron_expression, working_directory, enabled, recurring,
         max_timeout_secs, claude_flags, catch_up_on_wake, notify_on_fail, allow_parallel,
         last_scheduled_fire, last_completed_at, source, created_at, updated_at
         FROM jobs WHERE id = ?1",
    )?;

    let mut rows = stmt.query_map(params![id], row_to_job)?;
    Ok(rows.next().transpose()?)
}

pub fn list_jobs(conn: &Connection) -> SqlResult<Vec<Job>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, prompt, cron_expression, working_directory, enabled, recurring,
         max_timeout_secs, claude_flags, catch_up_on_wake, notify_on_fail, allow_parallel,
         last_scheduled_fire, last_completed_at, source, created_at, updated_at
         FROM jobs ORDER BY created_at DESC",
    )?;

    let jobs = stmt.query_map([], row_to_job)?.collect::<SqlResult<Vec<_>>>()?;
    Ok(jobs)
}

pub fn update_job(conn: &Connection, id: &str, req: &UpdateJobRequest) -> SqlResult<Job> {
    let existing = get_job(conn, id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)?;
    let now = chrono::Local::now().to_rfc3339();

    let name = req.name.as_deref().unwrap_or(&existing.name);
    let prompt = req.prompt.as_deref().unwrap_or(&existing.prompt);
    let cron_expr = req.cron_expression.as_deref().unwrap_or(&existing.cron_expression);
    let workdir = req.working_directory.as_deref().unwrap_or(&existing.working_directory);
    let recurring = req.recurring.unwrap_or(existing.recurring);
    let catch_up = req.catch_up_on_wake.unwrap_or(existing.catch_up_on_wake);
    let notify = req.notify_on_fail.unwrap_or(existing.notify_on_fail);
    let parallel = req.allow_parallel.unwrap_or(existing.allow_parallel);

    let timeout = match &req.max_timeout_secs {
        Some(v) => *v,
        None => existing.max_timeout_secs,
    };
    let flags = match &req.claude_flags {
        Some(v) => v.clone(),
        None => existing.claude_flags,
    };

    conn.execute(
        "UPDATE jobs SET name=?1, prompt=?2, cron_expression=?3, working_directory=?4,
         recurring=?5, max_timeout_secs=?6, claude_flags=?7, catch_up_on_wake=?8,
         notify_on_fail=?9, allow_parallel=?10, updated_at=?11 WHERE id=?12",
        params![
            name, prompt, cron_expr, workdir,
            recurring as i32, timeout, flags,
            catch_up as i32, notify as i32, parallel as i32,
            now, id,
        ],
    )?;

    get_job(conn, id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

pub fn delete_job(conn: &Connection, id: &str) -> SqlResult<()> {
    conn.execute("DELETE FROM jobs WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn toggle_job(conn: &Connection, id: &str, enabled: bool) -> SqlResult<Job> {
    let now = chrono::Local::now().to_rfc3339();
    conn.execute(
        "UPDATE jobs SET enabled = ?1, updated_at = ?2 WHERE id = ?3",
        params![enabled as i32, now, id],
    )?;
    get_job(conn, id)?.ok_or(rusqlite::Error::QueryReturnedNoRows)
}

pub fn update_job_last_fire(conn: &Connection, id: &str, fire_time: &str) -> SqlResult<()> {
    conn.execute(
        "UPDATE jobs SET last_scheduled_fire = ?1, updated_at = ?2 WHERE id = ?3",
        params![fire_time, chrono::Local::now().to_rfc3339(), id],
    )?;
    Ok(())
}

pub fn update_job_last_completed(conn: &Connection, id: &str) -> SqlResult<()> {
    let now = chrono::Local::now().to_rfc3339();
    conn.execute(
        "UPDATE jobs SET last_completed_at = ?1, updated_at = ?2 WHERE id = ?3",
        params![now, now, id],
    )?;
    Ok(())
}

fn row_to_job(row: &rusqlite::Row) -> SqlResult<Job> {
    Ok(Job {
        id: row.get(0)?,
        name: row.get(1)?,
        prompt: row.get(2)?,
        cron_expression: row.get(3)?,
        working_directory: row.get(4)?,
        enabled: row.get::<_, i32>(5)? != 0,
        recurring: row.get::<_, i32>(6)? != 0,
        max_timeout_secs: row.get(7)?,
        claude_flags: row.get(8)?,
        catch_up_on_wake: row.get::<_, i32>(9)? != 0,
        notify_on_fail: row.get::<_, i32>(10)? != 0,
        allow_parallel: row.get::<_, i32>(11)? != 0,
        last_scheduled_fire: row.get(12)?,
        last_completed_at: row.get(13)?,
        source: row.get(14)?,
        created_at: row.get(15)?,
        updated_at: row.get(16)?,
    })
}

// ── Run queries ──────────────────────────────────────────────────────────

pub fn insert_run(conn: &Connection, run: &Run) -> SqlResult<()> {
    conn.execute(
        "INSERT INTO runs (id, job_id, scheduled_fire_time, started_at, finished_at, exit_code,
         status, is_catchup, missed_intervals, is_manual, stdout_path, stderr_path, output_preview, pid, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)",
        params![
            run.id,
            run.job_id,
            run.scheduled_fire_time,
            run.started_at,
            run.finished_at,
            run.exit_code,
            run.status,
            run.is_catchup as i32,
            run.missed_intervals,
            run.is_manual as i32,
            run.stdout_path,
            run.stderr_path,
            run.output_preview,
            run.pid,
            run.created_at,
        ],
    )?;
    Ok(())
}

pub fn update_run_completed(
    conn: &Connection,
    run_id: &str,
    exit_code: i32,
    status: &str,
    output_preview: Option<&str>,
) -> SqlResult<()> {
    let now = chrono::Local::now().to_rfc3339();
    conn.execute(
        "UPDATE runs SET finished_at=?1, exit_code=?2, status=?3, output_preview=?4, pid=NULL WHERE id=?5",
        params![now, exit_code, status, output_preview, run_id],
    )?;
    Ok(())
}

pub fn update_run_pid(conn: &Connection, run_id: &str, pid: i64) -> SqlResult<()> {
    conn.execute(
        "UPDATE runs SET pid = ?1 WHERE id = ?2",
        params![pid, run_id],
    )?;
    Ok(())
}

pub fn get_job_runs(conn: &Connection, job_id: &str, limit: i64) -> SqlResult<Vec<Run>> {
    let mut stmt = conn.prepare(
        "SELECT id, job_id, scheduled_fire_time, started_at, finished_at, exit_code,
         status, is_catchup, missed_intervals, is_manual, stdout_path, stderr_path,
         output_preview, pid, created_at
         FROM runs WHERE job_id = ?1 ORDER BY started_at DESC LIMIT ?2",
    )?;

    let runs = stmt
        .query_map(params![job_id, limit], row_to_run)?
        .collect::<SqlResult<Vec<_>>>()?;
    Ok(runs)
}

pub fn get_run(conn: &Connection, run_id: &str) -> SqlResult<Option<Run>> {
    let mut stmt = conn.prepare(
        "SELECT id, job_id, scheduled_fire_time, started_at, finished_at, exit_code,
         status, is_catchup, missed_intervals, is_manual, stdout_path, stderr_path,
         output_preview, pid, created_at
         FROM runs WHERE id = ?1",
    )?;
    let mut rows = stmt.query_map(params![run_id], row_to_run)?;
    Ok(rows.next().transpose()?)
}

pub fn get_running_count(conn: &Connection) -> SqlResult<i32> {
    conn.query_row(
        "SELECT COUNT(*) FROM runs WHERE status = 'running'",
        [],
        |row| row.get(0),
    )
}

pub fn get_active_run_count_for_job(conn: &Connection, job_id: &str) -> SqlResult<i32> {
    conn.query_row(
        "SELECT COUNT(*) FROM runs WHERE job_id = ?1 AND status = 'running'",
        params![job_id],
        |row| row.get(0),
    )
}

pub fn get_last_run_status(conn: &Connection, job_id: &str) -> SqlResult<Option<String>> {
    let mut stmt = conn.prepare(
        "SELECT status FROM runs WHERE job_id = ?1 ORDER BY started_at DESC LIMIT 1",
    )?;
    let mut rows = stmt.query_map(params![job_id], |row| row.get::<_, String>(0))?;
    Ok(rows.next().transpose()?)
}

fn row_to_run(row: &rusqlite::Row) -> SqlResult<Run> {
    Ok(Run {
        id: row.get(0)?,
        job_id: row.get(1)?,
        scheduled_fire_time: row.get(2)?,
        started_at: row.get(3)?,
        finished_at: row.get(4)?,
        exit_code: row.get(5)?,
        status: row.get(6)?,
        is_catchup: row.get::<_, i32>(7)? != 0,
        missed_intervals: row.get(8)?,
        is_manual: row.get::<_, i32>(9)? != 0,
        stdout_path: row.get(10)?,
        stderr_path: row.get(11)?,
        output_preview: row.get(12)?,
        pid: row.get(13)?,
        created_at: row.get(14)?,
    })
}

// ── Pending triggers ─────────────────────────────────────────────────────

pub fn insert_pending_trigger(conn: &Connection, job_id: &str) -> SqlResult<String> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Local::now().to_rfc3339();
    conn.execute(
        "INSERT INTO pending_triggers (id, job_id, created_at) VALUES (?1, ?2, ?3)",
        params![id, job_id, now],
    )?;
    Ok(id)
}

pub fn get_and_clear_pending_triggers(conn: &Connection) -> SqlResult<Vec<PendingTrigger>> {
    let mut stmt = conn.prepare(
        "SELECT id, job_id, created_at FROM pending_triggers ORDER BY created_at",
    )?;
    let triggers = stmt
        .query_map([], |row| {
            Ok(PendingTrigger {
                id: row.get(0)?,
                job_id: row.get(1)?,
                created_at: row.get(2)?,
            })
        })?
        .collect::<SqlResult<Vec<_>>>()?;

    conn.execute("DELETE FROM pending_triggers", [])?;
    Ok(triggers)
}

// ── Settings ─────────────────────────────────────────────────────────────

pub fn get_setting(conn: &Connection, key: &str) -> SqlResult<Option<String>> {
    let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
    let mut rows = stmt.query_map(params![key], |row| row.get::<_, String>(0))?;
    Ok(rows.next().transpose()?)
}

pub fn set_setting(conn: &Connection, key: &str, value: &str) -> SqlResult<()> {
    conn.execute(
        "INSERT OR REPLACE INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value],
    )?;
    Ok(())
}

pub fn get_all_settings(conn: &Connection) -> SqlResult<Vec<(String, String)>> {
    let mut stmt = conn.prepare("SELECT key, value FROM settings ORDER BY key")?;
    let settings = stmt
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
        .collect::<SqlResult<Vec<_>>>()?;
    Ok(settings)
}

// ── Cleanup ──────────────────────────────────────────────────────────────

pub fn cleanup_old_runs(conn: &Connection, retention_days: i64) -> SqlResult<usize> {
    let cutoff = chrono::Local::now()
        .checked_sub_signed(chrono::Duration::days(retention_days))
        .unwrap()
        .to_rfc3339();

    let count = conn.execute(
        "DELETE FROM runs WHERE created_at < ?1 AND status != 'running'",
        params![cutoff],
    )?;
    Ok(count)
}
