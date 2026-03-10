use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Run `cronde setup` — register Claude Code hook + install launchd plist.
pub fn run_setup(skip_hook: bool, skip_autostart: bool) {
    println!("Cronde Setup");
    println!("════════════\n");

    check_claude_on_path();

    if !skip_hook {
        register_hook();
    } else {
        println!("⏭  Skipping Claude Code hook registration (--skip-hook)");
    }

    if !skip_autostart {
        install_launchd_plist();
    } else {
        println!("⏭  Skipping launchd autostart (--skip-autostart)");
    }

    println!("\n✅ Setup complete.");
    println!("\nNext steps:");
    println!("  • Launch Cronde.app (or it will start automatically on login)");
    println!("  • Use `cronde add` or ask Claude Code to create a cron job");
    println!("  • Run `cronde status` to check the scheduler");
}

/// Run `cronde setup --uninstall` — remove hook + unload launchd plist.
pub fn run_uninstall() {
    println!("Cronde Uninstall");
    println!("════════════════\n");

    remove_hook();
    remove_launchd_plist();

    println!("\n✅ Uninstall complete.");
    println!("Note: The Cronde.app and cronde binary were not removed.");
    println!("To fully remove, delete /Applications/Cronde.app and /usr/local/bin/cronde.");
}

// ─── Claude Code Hook ────────────────────────────────────────────────────────

fn claude_settings_path() -> PathBuf {
    dirs::home_dir()
        .expect("Could not determine home directory")
        .join(".claude")
        .join("settings.json")
}

fn register_hook() {
    let path = claude_settings_path();
    print!("📎 Registering Claude Code PostToolUse hook... ");

    let mut root: serde_json::Value = if path.exists() {
        let content = fs::read_to_string(&path).unwrap_or_else(|e| {
            eprintln!("\n   Failed to read {}: {}", path.display(), e);
            std::process::exit(1);
        });
        serde_json::from_str(&content).unwrap_or_else(|e| {
            eprintln!("\n   Failed to parse {}: {}", path.display(), e);
            std::process::exit(1);
        })
    } else {
        serde_json::json!({})
    };

    // Ensure root is an object
    let obj = root.as_object_mut().unwrap_or_else(|| {
        eprintln!("\n   settings.json is not a JSON object");
        std::process::exit(1);
    });

    // Ensure "hooks" key exists and is an object
    if !obj.contains_key("hooks") {
        obj.insert("hooks".to_string(), serde_json::json!({}));
    }
    let hooks = obj.get_mut("hooks").unwrap().as_object_mut().unwrap_or_else(|| {
        eprintln!("\n   \"hooks\" in settings.json is not an object");
        std::process::exit(1);
    });

    // Ensure "PostToolUse" key exists and is an array
    if !hooks.contains_key("PostToolUse") {
        hooks.insert("PostToolUse".to_string(), serde_json::json!([]));
    }
    let post_tool_use = hooks
        .get_mut("PostToolUse")
        .unwrap()
        .as_array_mut()
        .unwrap_or_else(|| {
            eprintln!("\n   \"PostToolUse\" in settings.json is not an array");
            std::process::exit(1);
        });

    // Check if our hook already exists (matcher == "CronCreate" with cronde import-hook command)
    let already_exists = post_tool_use.iter().any(|entry| {
        entry.get("matcher").and_then(|m| m.as_str()) == Some("CronCreate")
            && entry
                .get("hooks")
                .and_then(|h| h.as_array())
                .map(|arr| {
                    arr.iter().any(|hook| {
                        hook.get("command").and_then(|c| c.as_str()) == Some("cronde import-hook")
                    })
                })
                .unwrap_or(false)
    });

    if already_exists {
        println!("already registered.");
        return;
    }

    // Add our hook entry
    let hook_entry = serde_json::json!({
        "matcher": "CronCreate",
        "hooks": [{ "type": "command", "command": "cronde import-hook" }]
    });
    post_tool_use.push(hook_entry);

    // Write back, preserving all existing keys
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).ok();
    }
    let formatted = serde_json::to_string_pretty(&root).unwrap();
    fs::write(&path, formatted).unwrap_or_else(|e| {
        eprintln!("\n   Failed to write {}: {}", path.display(), e);
        std::process::exit(1);
    });

    println!("done.");
    println!("   → {}", path.display());
}

fn remove_hook() {
    let path = claude_settings_path();
    print!("🗑  Removing Claude Code PostToolUse hook... ");

    if !path.exists() {
        println!("settings.json not found, nothing to remove.");
        return;
    }

    let content = match fs::read_to_string(&path) {
        Ok(c) => c,
        Err(_) => {
            println!("could not read settings.json, skipping.");
            return;
        }
    };

    let mut root: serde_json::Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(_) => {
            println!("could not parse settings.json, skipping.");
            return;
        }
    };

    let removed = (|| {
        let hooks = root
            .as_object_mut()?
            .get_mut("hooks")?
            .as_object_mut()?;
        let post_tool_use = hooks.get_mut("PostToolUse")?.as_array_mut()?;

        let original_len = post_tool_use.len();
        post_tool_use.retain(|entry| {
            // Remove entries with matcher "CronCreate" that have cronde import-hook
            let is_ours = entry.get("matcher").and_then(|m| m.as_str()) == Some("CronCreate")
                && entry
                    .get("hooks")
                    .and_then(|h| h.as_array())
                    .map(|arr| {
                        arr.iter().any(|hook| {
                            hook.get("command").and_then(|c| c.as_str())
                                == Some("cronde import-hook")
                        })
                    })
                    .unwrap_or(false);
            !is_ours
        });

        Some(post_tool_use.len() < original_len)
    })();

    if removed == Some(true) {
        let formatted = serde_json::to_string_pretty(&root).unwrap();
        fs::write(&path, formatted).ok();
        println!("done.");
    } else {
        println!("hook not found, nothing to remove.");
    }
}

// ─── Launchd Plist ───────────────────────────────────────────────────────────

fn launchd_plist_path() -> PathBuf {
    dirs::home_dir()
        .expect("Could not determine home directory")
        .join("Library")
        .join("LaunchAgents")
        .join("com.cronde.app.plist")
}

fn app_binary_path() -> String {
    // Check common locations
    let candidates = [
        "/Applications/Cronde.app/Contents/MacOS/cronde-app",
        &format!(
            "{}/Applications/Cronde.app/Contents/MacOS/cronde-app",
            dirs::home_dir().unwrap_or_default().display()
        ),
    ];

    for candidate in &candidates {
        if std::path::Path::new(candidate).exists() {
            return candidate.to_string();
        }
    }

    // Default to /Applications
    candidates[0].to_string()
}

fn generate_plist(binary_path: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>com.cronde.app</string>
    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
    <key>KeepAlive</key>
    <false/>
    <key>LSUIElement</key>
    <true/>
</dict>
</plist>
"#,
        binary_path
    )
}

fn install_launchd_plist() {
    let plist_path = launchd_plist_path();
    print!("🚀 Installing launchd plist... ");

    let binary_path = app_binary_path();
    let plist_content = generate_plist(&binary_path);

    // Create LaunchAgents dir if needed
    if let Some(parent) = plist_path.parent() {
        fs::create_dir_all(parent).ok();
    }

    // Unload existing plist first (ignore errors if not loaded)
    if plist_path.exists() {
        Command::new("launchctl")
            .args(["unload", &plist_path.to_string_lossy()])
            .output()
            .ok();
    }

    fs::write(&plist_path, plist_content).unwrap_or_else(|e| {
        eprintln!("\n   Failed to write plist: {}", e);
        std::process::exit(1);
    });

    // Load the plist
    let output = Command::new("launchctl")
        .args(["load", &plist_path.to_string_lossy()])
        .output();

    match output {
        Ok(o) if o.status.success() => {
            println!("done.");
            println!("   → {}", plist_path.display());
        }
        Ok(o) => {
            let stderr = String::from_utf8_lossy(&o.stderr);
            println!("warning: launchctl load returned an error.");
            println!("   → Plist written to {}", plist_path.display());
            if !stderr.is_empty() {
                println!("   → {}", stderr.trim());
            }
        }
        Err(e) => {
            println!("warning: could not run launchctl: {}", e);
            println!("   → Plist written to {}", plist_path.display());
        }
    }
}

fn remove_launchd_plist() {
    let plist_path = launchd_plist_path();
    print!("🗑  Removing launchd plist... ");

    if !plist_path.exists() {
        println!("not found, nothing to remove.");
        return;
    }

    // Unload first
    Command::new("launchctl")
        .args(["unload", &plist_path.to_string_lossy()])
        .output()
        .ok();

    match fs::remove_file(&plist_path) {
        Ok(()) => println!("done."),
        Err(e) => println!("failed to remove: {}", e),
    }
}

// ─── Prerequisites ───────────────────────────────────────────────────────────

fn check_claude_on_path() {
    let found = Command::new("which")
        .arg("claude")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);

    if !found {
        println!("⚠️  Warning: `claude` not found on PATH.");
        println!("   Cronde requires Claude Code to execute jobs.");
        println!("   Install it from https://claude.ai/claude-code\n");
    } else {
        println!("✓  Claude Code found on PATH.\n");
    }
}
