//! Project-specific logging utility
//!
//! Writes detailed logs to files named by project_id for debugging
//! indexing and enrichment processes.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::PathBuf;
use std::sync::Mutex;
use chrono::Local;
use once_cell::sync::Lazy;
use std::collections::HashMap;

/// Global map of project loggers
static PROJECT_LOGGERS: Lazy<Mutex<HashMap<String, ProjectLogger>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// Log directory for project logs
const LOG_DIR: &str = "./logs/projects";

/// Project-specific logger
pub struct ProjectLogger {
    project_id: String,
    file_path: PathBuf,
}

impl ProjectLogger {
    fn new(project_id: &str) -> Self {
        // Create log directory if not exists
        let log_dir = PathBuf::from(LOG_DIR);
        std::fs::create_dir_all(&log_dir).ok();

        let file_path = log_dir.join(format!("{}.log", project_id));

        ProjectLogger {
            project_id: project_id.to_string(),
            file_path,
        }
    }

    fn write(&self, level: &str, component: &str, message: &str) {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f");
        let log_line = format!("[{}] [{}] [{}] {}\n", timestamp, level, component, message);

        // Write to file
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file_path)
        {
            let _ = file.write_all(log_line.as_bytes());
        }

        // Also print to console for immediate feedback
        print!("{}", log_line);
    }
}

/// Get or create a logger for a project
fn get_logger(project_id: &str) -> ProjectLogger {
    let mut loggers = PROJECT_LOGGERS.lock().unwrap();
    if !loggers.contains_key(project_id) {
        loggers.insert(project_id.to_string(), ProjectLogger::new(project_id));
    }
    ProjectLogger::new(project_id) // Return a new instance each time to avoid borrow issues
}

/// Log info message for a project
pub fn log_info(project_id: &str, component: &str, message: &str) {
    get_logger(project_id).write("INFO", component, message);
}

/// Log debug message for a project
pub fn log_debug(project_id: &str, component: &str, message: &str) {
    get_logger(project_id).write("DEBUG", component, message);
}

/// Log warning message for a project
pub fn log_warn(project_id: &str, component: &str, message: &str) {
    get_logger(project_id).write("WARN", component, message);
}

/// Log error message for a project
pub fn log_error(project_id: &str, component: &str, message: &str) {
    get_logger(project_id).write("ERROR", component, message);
}

/// Log a separator line for readability
pub fn log_separator(project_id: &str, title: &str) {
    let line = format!("\n{:=^80}\n{:^80}\n{:=^80}", "", title, "");
    get_logger(project_id).write("INFO", "SEPARATOR", &line);
}

/// Log step start
pub fn log_step_start(project_id: &str, component: &str, step_name: &str) {
    let msg = format!(">>> STEP START: {}", step_name);
    get_logger(project_id).write("INFO", component, &msg);
}

/// Log step end
pub fn log_step_end(project_id: &str, component: &str, step_name: &str, success: bool) {
    let status = if success { "SUCCESS" } else { "FAILED" };
    let msg = format!("<<< STEP END: {} - {}", step_name, status);
    get_logger(project_id).write("INFO", component, &msg);
}

/// Log data details (for debugging)
pub fn log_data(project_id: &str, component: &str, label: &str, data: &str) {
    let msg = format!("{}: {}", label, data);
    get_logger(project_id).write("DATA", component, &msg);
}

/// Clear log file for a project (call at start of new indexing)
pub fn clear_log(project_id: &str) {
    let log_dir = PathBuf::from(LOG_DIR);
    std::fs::create_dir_all(&log_dir).ok();

    let file_path = log_dir.join(format!("{}.log", project_id));
    if let Ok(mut file) = File::create(&file_path) {
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S");
        let header = format!(
            "=== Project Log ===\nProject ID: {}\nStarted: {}\n{:=^80}\n\n",
            project_id, timestamp, ""
        );
        let _ = file.write_all(header.as_bytes());
    }
}
