use crate::state::AppState;
use std::time::SystemTime;

pub fn execute_command(state: &mut AppState, cmd_line: &str) {
    let parts: Vec<&str> = cmd_line.trim().split_whitespace().collect();
    if parts.is_empty() {
        return;
    }

    match state.screen {
        crate::state::AppScreen::RoleSelection => {
            match parts[0] {
                "1" => {
                    state.role = crate::state::Role::Detective;
                    state.screen = crate::state::AppScreen::Narrative;
                    state.log_history.clear();
                    state.log_history.push("--- DETECTIVE PROTOCOL INITIATED ---".to_string());
                    state.log_history.push("BACKGROUND:".to_string());
                    state.log_history.push("A massive data breach has just occurred at NeonCorp.".to_string());
                    state.log_history.push("The hacker is still in the system, trying to cover their tracks.".to_string());
                    state.log_history.push("Your objective: Find their IP Address or RFID Tag hidden in the logs.".to_string());
                    state.log_history.push("".to_string());
                    state.log_history.push("Type 'start' to begin your investigation.".to_string());
                    set_sara_text(state, "I am S.A.R.A. I have granted you remote access. We must hurry.");
                }
                "2" => {
                    state.role = crate::state::Role::Hacker;
                    state.screen = crate::state::AppScreen::Narrative;
                    state.log_history.clear();
                    let hacker = &state.case_data.guilty_suspect;
                    state.log_history.push("--- HIJACKER PROTOCOL INITIATED ---".to_string());
                    state.log_history.push("BACKGROUND:".to_string());
                    state.log_history.push(format!("You are {}. {}", hacker.name, state.case_data.motive));
                    state.log_history.push(format!("Your IP is: {} | Your RFID is: {}", hacker.ip_address, hacker.rfid_tag));
                    state.log_history.push("You left traces in the logs. A detective AI (S.A.R.A) is scanning the network right now to find you.".to_string());
                    state.log_history.push("Your objective: Survive the timer. Manipulate the files. Do not let her find your IP/RFID.".to_string());
                    state.log_history.push("".to_string());
                    state.log_history.push("Type 'start' to drop into the mainframe.".to_string());
                    set_sara_text(state, "SYS-ALERT: Unauthorized connection detected. Commencing trace route...");
                }
                _ => {
                    state.log_history.push("Invalid selection. Type '1' or '2'.".to_string());
                }
            }
            return;
        }
        crate::state::AppScreen::Narrative => {
            if parts[0].eq_ignore_ascii_case("start") {
                state.screen = crate::state::AppScreen::Playing;
                state.log_history.clear();
                state.log_history.push("SYSTEM LOADED AND READY.".to_string());
                if state.role == crate::state::Role::Detective {
                    set_sara_text(state, "We are in. Suspect files are in /suspects/. Evidence is in /logs/. Move fast.");
                } else {
                    set_sara_text(state, "S.A.R.A: Target localized. Beginning automated scan sequence...");
                }
            } else {
                state.log_history.push("Type 'start' to begin.".to_string());
            }
            return;
        }
        crate::state::AppScreen::Playing => {
            if state.active_task != crate::state::ActiveTask::None {
                state.log_history.push("SYSTEM BUSY. Wait for current process.".to_string());
                return;
            }

            // Hijack Mechanic applies only in playing mode
            if state.role == crate::state::Role::Detective {
                let base_hijack_chance = match state.time_remaining_secs {
                    t if t < 60 => 30, // 30% jump scare late game
                    t if t < 120 => 20,
                    t if t < 240 => 10,
                    _ => 0,
                };
    
                let total_hijack_chance = base_hijack_chance + (state.hijack_level * 5); // False accuses increase threat

                let r = SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap()
                    .subsec_micros() % 100;

                if r < total_hijack_chance {
                    state.log_history.push(format!("{} $ {}", state.cwd, cmd_line));
                    state.log_history.push("!! CONNECTION INTERCEPTED !!".to_string());
                    state.log_history.push("UNKNOWN ENTITY: 'You shouldn't be poking around here, detective.'".to_string());
                    set_sara_text(state, "They're trying to block our queries! I'm fighting them off, try again!");
                    
                    state.time_remaining_secs = state.time_remaining_secs.saturating_sub(5);
                    state.hijack_level += 1;
                    return;
                }
            }

            // Normal Command Path
            state.log_history.push(format!("{} $ {}", state.cwd, cmd_line));

    let command = parts[0].to_lowercase();
    let args = parts[1..].join(" ").trim_matches(|c| c == '"' || c == '\'').to_string();

    match command.as_str() {
        "ls" | "dir" => {
            let prefix = if state.cwd == "/" { "/".to_string() } else { format!("{}/", state.cwd) };
            
            let mut items: Vec<String> = Vec::new();
            
            // Read virtual file system
            for path in state.case_data.files.keys() {
                if path.starts_with(&prefix) {
                    let remainder = &path[prefix.len()..];
                    let segments: Vec<&str> = remainder.split('/').collect();
                    if segments.len() > 1 {
                        // Directory
                        let dir_name = format!("{}/", segments[0]);
                        if !items.contains(&dir_name) {
                            items.push(dir_name);
                        }
                    } else if !segments[0].is_empty() {
                        // File
                        if !items.contains(&segments[0].to_string()) {
                            items.push(segments[0].to_string());
                        }
                    }
                }
            }

            if items.is_empty() {
                state.log_history.push(" Directory is empty.".to_string());
            } else {
                items.sort();
                for item in items {
                    state.log_history.push(format!("  {}", item));
                }
            }
        }
        "cd" => {
            if args.is_empty() || args == "~" || args == "/" {
                state.cwd = "/".to_string();
            } else if args == ".." {
                if state.cwd != "/" {
                    let mut segments: Vec<&str> = state.cwd.split('/').collect();
                    segments.pop(); // Remove last dir
                    let new_path = segments.join("/");
                    state.cwd = if new_path.is_empty() { "/".to_string() } else { new_path };
                }
            } else {
                // Determine target absolute path
                let target = if args.starts_with('/') {
                    args.clone()
                } else if state.cwd == "/" {
                    format!("/{}", args)
                } else {
                    format!("{}/{}", state.cwd, args)
                };

                let target_dir = target.trim_end_matches('/').to_string();
                let target_prefix = format!("{}/", target_dir);
                
                let dir_exists = state.case_data.files.keys().any(|k| k.starts_with(&target_prefix));
                
                if dir_exists {
                    state.cwd = target_dir;
                } else {
                    state.log_history.push(format!("cd: No such directory: {}", args));
                }
            }
        }
        "scan" | "cat" | "read" => {
            if args.is_empty() {
                state.log_history.push("Usage: scan <filename>".to_string());
            } else {
                 let target = if args.starts_with('/') {
                    args.clone()
                } else if state.cwd == "/" {
                    format!("/{}", args)
                } else {
                    format!("{}/{}", state.cwd, args)
                };

                if let Some(content) = state.case_data.files.get(&target) {
                    let mut payload = vec![format!("--- FILE: {} ---", target)];
                    for line in content.lines() {
                        payload.push(line.to_string());
                    }
                    payload.push("-------------------".to_string());
                    
                    state.active_task = crate::state::ActiveTask::Processing {
                        name: "SCANNING DATA STRUCTURES".to_string(),
                        progress: 0,
                        duration_ticks: 40, // 2 seconds at 50ms per tick
                        payload,
                    };
                    set_sara_text(state, "Retrieving records... this may take a moment.");
                } else {
                    state.log_history.push(format!("scan: File not found: {}", args));
                }
            }
        }
        "filter" | "grep" => {
            let split_args: Vec<&str> = args.split_whitespace().collect();
            if split_args.len() < 2 {
                state.log_history.push("Usage: filter <keyword> <filename>".to_string());
            } else {
                let keyword = split_args[0].to_lowercase();
                let filename_arg = split_args[1];

                let target = if filename_arg.starts_with('/') {
                    filename_arg.to_string()
                } else if state.cwd == "/" {
                    format!("/{}", filename_arg)
                } else {
                    format!("{}/{}", state.cwd, filename_arg)
                };

                if let Some(content) = state.case_data.files.get(&target) {
                    let mut payload = vec![format!("--- FILTERING '{}' IN {} ---", keyword.to_uppercase(), target)];
                    let mut found = 0;
                    for line in content.lines() {
                        if line.to_lowercase().contains(&keyword) {
                            payload.push(format!("> {}", line));
                            found += 1;
                        }
                    }
                    if found == 0 {
                        payload.push("NO MATCHES FOUND.".to_string());
                    } else {
                        payload.push(format!("--- {} MATCHES FOUND ---", found));
                    }
                    
                    state.active_task = crate::state::ActiveTask::Processing {
                        name: format!("FILTERING KEYWORD '{}'", keyword.to_uppercase()),
                        progress: 0,
                        duration_ticks: 60, // 3 seconds
                        payload,
                    };
                    set_sara_text(state, "Filtering records deep in the network. Hold on.");
                } else {
                    state.log_history.push(format!("filter: File not found: {}", filename_arg));
                }
            }
        }
        "accuse" => {
            if args.is_empty() {
                state.log_history.push("ACCUSE FAILED: Missing suspect name.".to_string());
            } else if args.eq_ignore_ascii_case(&state.case_data.guilty_suspect.name) {
                state.log_history.push("ACCESS GRANTED - ARREST WARRANT ISSUED.".to_string());
                state.log_history.push("MISSION ACCOMPLISHED.".to_string());
                state.time_remaining_secs = 9999; // Stop timer visually
                set_sara_text(state, "Confirmed. You connected the dots. Disconnecting securely...");
            } else {
                state.log_history.push("ARREST WARRANT DENIED - INSUFFICIENT OR INCORRECT EVIDENCE.".to_string());
                state.time_remaining_secs = state.time_remaining_secs.saturating_sub(60); // Time Penalty
                state.hijack_level += 2; // Increases hacker attack
                state.log_history.push("WARNING: Firewall tracing our location!".to_string());
                set_sara_text(state, "That's not it! They noticed the false warrant. The hijacker is locking on!");
            }
        }
        "help" => {
            state.log_history.push("--- TERMINAL ASSISTANT HELP ---".to_string());
            state.log_history.push("COMMANDS:".to_string());
            state.log_history.push("  ls              : List files & folders in current directory".to_string());
            state.log_history.push("  cd <path>       : Change directory (e.g. 'cd logs' or 'cd ..')".to_string());
            state.log_history.push("  scan <file>     : Read file contents (e.g. 'scan network.log')".to_string());
            state.log_history.push("  filter <kw> <f> : Search keyword in file (e.g. 'filter 192.168 network.log')".to_string());
            state.log_history.push("  accuse <name>   : Issue an arrest warrant".to_string());
            state.log_history.push("  quit            : Terminate session".to_string());
            set_sara_text(state, "Check the /suspects/ folder for IDs, then match them with /logs/.");
        }
        "quit" | "exit" => {
            state.should_quit = true;
        }
        _ => {
            state.log_history.push(format!("COMMAND '{}' NOT RECOGNIZED.", command));
            set_sara_text(state, "I don't recognize that command. Type 'help' if you are lost.");
        }
        }
        }
    }
}

pub fn set_sara_text(state: &mut AppState, text: &str) {
    state.sara_text = text.to_string();
    state.sara_visible_chars = 0;
}
