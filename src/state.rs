use tui_input::Input;
use crate::generator::{self, CaseData};

#[derive(Clone, PartialEq)]
pub enum AppScreen {
    RoleSelection,
    Narrative,
    Playing,
}

#[derive(Clone, PartialEq)]
pub enum ActiveTask {
    None,
    Processing {
        name: String,
        progress: usize,
        duration_ticks: usize,
        payload: Vec<String>,
    },
}

#[derive(Clone, PartialEq)]
pub enum Role {
    None,
    Detective,
    Hacker,
}

pub struct AppState {
    pub time_remaining_secs: u64,
    pub input: Input,
    pub log_history: Vec<String>,
    pub sara_text: String,
    pub sara_visible_chars: usize,
    pub is_flickering: bool,
    pub should_quit: bool,
    pub case_data: CaseData,
    pub cwd: String, // Tracking current working directory
    pub hijack_level: u32, // Tracking intensity of hacker attacks
    pub screen: AppScreen,
    pub role: Role,
    pub active_task: ActiveTask,
}

impl AppState {
    pub fn new() -> Self {
        Self {
            time_remaining_secs: 1200, 
            input: Input::default(),
            log_history: vec![
                "SYSTEM BOOT SEQUENCE INITIATED...".to_string(),
                "ESTABLISHING SECURE CONNECTION... SUCCESS".to_string(),
                "".to_string(),
                "CHOOSE YOUR PROTOCOL:".to_string(),
                " [1] DETECTIVE (Investigate the breach)".to_string(),
                " [2] HIJACKER (Cover your tracks)".to_string(),
                "".to_string(),
                "Type '1' or '2' then press Enter.".to_string(),
            ],
            sara_text: "Awaiting Protocol Selection...".to_string(),
            sara_visible_chars: 0,
            is_flickering: false,
            should_quit: false,
            case_data: generator::generate_case(),
            cwd: "/".to_string(),
            hijack_level: 0,
            screen: AppScreen::RoleSelection,
            role: Role::None,
            active_task: ActiveTask::None,
        }
    }

    pub fn tick(&mut self) {
        // Handle Typewriter
        if self.sara_visible_chars < self.sara_text.len() {
            self.sara_visible_chars += 1;
        }

        // Handle Active Task (Fake Loading)
        let mut task_completed = false;
        let mut completed_payload = vec![];

        if let ActiveTask::Processing { ref mut progress, duration_ticks, ref payload, .. } = self.active_task {
            if *progress < duration_ticks {
                *progress += 1;
            } else {
                task_completed = true;
                completed_payload = payload.clone();
            }
        }

        if task_completed {
            self.active_task = ActiveTask::None;
            for line in completed_payload {
                self.log_history.push(line);
            }
            self.log_history.push("PROCESS COMPLETE.".to_string());
        }

        // Hijack visual glitch logic
        if self.time_remaining_secs < 60 || self.hijack_level > 5 {
            self.is_flickering = !self.is_flickering;
        } else {
            self.is_flickering = false;
        }
    }
}
