mod setup;

use clap::{Parser, Subcommand};
use cronde_core::db;
use cronde_core::models::*;

#[derive(Parser)]
#[command(name = "cronde", version, about = "Durable scheduling for Claude Code")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Add a new scheduled job
    Add {
        #[arg(long)]
        name: String,
        #[arg(long)]
        prompt: String,
        #[arg(long)]
        cron: String,
        #[arg(long, default_value = ".")]
        dir: String,
        #[arg(long)]
        timeout: Option<String>,
        #[arg(long)]
        claude_flags: Option<String>,
    },
    /// List all jobs
    List {
        #[arg(long)]
        json: bool,
    },
    /// Remove a job
    Remove {
        id: String,
    },
    /// Enable a job
    Enable {
        id: String,
    },
    /// Disable a job
    Disable {
        id: String,
    },
    /// Trigger a job to run now
    Run {
        id: String,
    },
    /// View run logs for a job
    Logs {
        id: String,
        #[arg(long, default_value = "10")]
        last: i64,
    },
    /// Import jobs from Claude Code session logs
    Import {
        #[arg(long)]
        dry_run: bool,
    },
    /// (Hidden) Import from PostToolUse hook stdin
    #[command(hide = true)]
    ImportHook,
    /// Show scheduler status
    Status,
    /// Configure Claude Code hook and launchd autostart
    Setup {
        /// Skip registering the Claude Code PostToolUse hook
        #[arg(long)]
        skip_hook: bool,
        /// Skip installing the launchd autostart plist
        #[arg(long)]
        skip_autostart: bool,
        /// Remove hook and launchd plist instead of installing
        #[arg(long)]
        uninstall: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    // Setup doesn't need the database
    if let Commands::Setup {
        skip_hook,
        skip_autostart,
        uninstall,
    } = cli.command
    {
        if uninstall {
            setup::run_uninstall();
        } else {
            setup::run_setup(skip_hook, skip_autostart);
        }
        return;
    }

    let db_path = db::default_db_path();
    let conn = match db::open_db(&db_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("Failed to open database: {}", e);
            std::process::exit(1);
        }
    };

    match cli.command {
        Commands::Add {
            name,
            prompt,
            cron,
            dir,
            timeout,
            claude_flags,
        } => {
            if let Err(e) = cronde_core::cron_utils::validate_cron(&cron) {
                eprintln!("Invalid cron expression: {}", e);
                std::process::exit(1);
            }

            let working_directory = if dir == "." {
                std::env::current_dir()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string()
            } else {
                dir
            };

            let timeout_secs = timeout.and_then(|t| parse_duration(&t));

            let req = CreateJobRequest {
                name,
                prompt,
                cron_expression: cron,
                working_directory,
                recurring: Some(true),
                max_timeout_secs: timeout_secs,
                claude_flags,
                catch_up_on_wake: Some(true),
                notify_on_fail: Some(true),
                allow_parallel: Some(false),
                source: Some("cli".to_string()),
            };

            match db::insert_job(&conn, &req) {
                Ok(job) => println!("Created job: {} ({})", job.name, job.id),
                Err(e) => {
                    eprintln!("Failed to create job: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::List { json } => {
            let jobs = db::list_jobs(&conn).unwrap_or_default();
            if json {
                println!("{}", serde_json::to_string_pretty(&jobs).unwrap());
            } else if jobs.is_empty() {
                println!("No jobs found.");
            } else {
                println!(
                    "{:<36}  {:<20}  {:<15}  {:<8}",
                    "ID", "NAME", "CRON", "ENABLED"
                );
                println!("{}", "-".repeat(85));
                for job in &jobs {
                    println!(
                        "{:<36}  {:<20}  {:<15}  {:<8}",
                        job.id,
                        truncate(&job.name, 20),
                        job.cron_expression,
                        if job.enabled { "yes" } else { "no" }
                    );
                }
            }
        }

        Commands::Remove { id } => {
            match db::delete_job(&conn, &id) {
                Ok(()) => println!("Removed job {}", id),
                Err(e) => {
                    eprintln!("Failed to remove job: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Enable { id } => {
            match db::toggle_job(&conn, &id, true) {
                Ok(job) => println!("Enabled job: {}", job.name),
                Err(e) => {
                    eprintln!("Failed to enable job: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Disable { id } => {
            match db::toggle_job(&conn, &id, false) {
                Ok(job) => println!("Disabled job: {}", job.name),
                Err(e) => {
                    eprintln!("Failed to disable job: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Run { id } => {
            match db::insert_pending_trigger(&conn, &id) {
                Ok(trigger_id) => {
                    println!("Triggered job {} (trigger: {})", id, trigger_id);
                    println!("The scheduler will pick this up on its next tick.");
                }
                Err(e) => {
                    eprintln!("Failed to trigger job: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Logs { id, last } => {
            let runs = db::get_job_runs(&conn, &id, last).unwrap_or_default();
            if runs.is_empty() {
                println!("No runs found for job {}.", id);
            } else {
                for run in &runs {
                    println!(
                        "[{}] {} | exit: {} | {}",
                        run.status,
                        run.started_at,
                        run.exit_code.map_or("—".to_string(), |c| c.to_string()),
                        run.output_preview.as_deref().unwrap_or("(no preview)")
                    );
                }
            }
        }

        Commands::Import { dry_run } => {
            println!(
                "{}Scanning Claude Code session logs for cron jobs...",
                if dry_run { "[DRY RUN] " } else { "" }
            );
            // TODO: Scan ~/.claude/ for CronCreate tool calls in session logs
            println!("Import from session logs is not yet implemented.");
        }

        Commands::ImportHook => {
            let mut input = String::new();
            if std::io::Read::read_to_string(&mut std::io::stdin(), &mut input).is_err() {
                std::process::exit(1);
            }

            let parsed: serde_json::Value = match serde_json::from_str(&input) {
                Ok(v) => v,
                Err(_) => std::process::exit(1),
            };

            // Extract from Claude Code PostToolUse JSON
            let tool_input = &parsed["tool_input"];
            let name = tool_input["name"]
                .as_str()
                .unwrap_or("Imported job")
                .to_string();
            let schedule = tool_input["schedule"]
                .as_str()
                .unwrap_or("")
                .to_string();
            let prompt_val = tool_input["command"]
                .as_str()
                .or_else(|| tool_input["prompt"].as_str())
                .unwrap_or("")
                .to_string();

            if schedule.is_empty() || prompt_val.is_empty() {
                eprintln!("Missing schedule or prompt in hook input");
                std::process::exit(1);
            }

            // Check for duplicates by name + cron
            let existing = db::list_jobs(&conn).unwrap_or_default();
            if existing.iter().any(|j| j.name == name && j.cron_expression == schedule) {
                // Already exists, skip
                std::process::exit(0);
            }

            let working_directory = tool_input["working_directory"]
                .as_str()
                .or_else(|| parsed["cwd"].as_str())
                .unwrap_or(".")
                .to_string();

            let req = CreateJobRequest {
                name,
                prompt: prompt_val,
                cron_expression: schedule,
                working_directory,
                recurring: Some(true),
                max_timeout_secs: None,
                claude_flags: None,
                catch_up_on_wake: Some(true),
                notify_on_fail: Some(true),
                allow_parallel: Some(false),
                source: Some("import".to_string()),
            };

            match db::insert_job(&conn, &req) {
                Ok(job) => eprintln!("Imported job: {} ({})", job.name, job.id),
                Err(e) => {
                    eprintln!("Failed to import job: {}", e);
                    std::process::exit(1);
                }
            }
        }

        Commands::Setup { .. } => unreachable!("handled above"),

        Commands::Status => {
            let jobs = db::list_jobs(&conn).unwrap_or_default();
            let enabled = jobs.iter().filter(|j| j.enabled).count();
            let running = db::get_running_count(&conn).unwrap_or(0);

            println!("Cronde Status");
            println!("─────────────");
            println!("Total jobs:   {}", jobs.len());
            println!("Enabled:      {}", enabled);
            println!("Running:      {}", running);
            println!("Database:     {}", db_path.display());
        }
    }
}

fn parse_duration(s: &str) -> Option<i64> {
    let s = s.trim().to_lowercase();
    if s.ends_with('m') {
        s[..s.len() - 1].parse::<i64>().ok().map(|v| v * 60)
    } else if s.ends_with('h') {
        s[..s.len() - 1].parse::<i64>().ok().map(|v| v * 3600)
    } else if s.ends_with('s') {
        s[..s.len() - 1].parse::<i64>().ok()
    } else {
        s.parse::<i64>().ok()
    }
}

fn truncate(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        format!("{}…", &s[..max - 1])
    }
}
