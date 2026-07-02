//! Application
//! 
//! Application definition and state management.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use uuid::Uuid;

/// Application state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppState {
    Stopped,
    Starting,
    Running,
    Paused,
    Stopping,
    Crashed,
}

impl Default for AppState {
    fn default() -> Self {
        Self::Stopped
    }
}

/// Application category
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppCategory {
    System,
    Accessories,
    Development,
    Graphics,
    Internet,
    Multimedia,
    Office,
    Settings,
    Utility,
}

impl Default for AppCategory {
    fn default() -> Self {
        Self::Accessories
    }
}

/// Application info (desktop entry)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppInfo {
    pub id: String,
    pub name: String,
    pub generic_name: Option<String>,
    pub description: Option<String>,
    pub categories: Vec<AppCategory>,
    pub exec: String,
    pub icon: Option<String>,
    pub terminal: bool,
    pub startup_notify: bool,
    pub startup_wm_class: Option<String>,
    pub keywords: Vec<String>,
    pub hidden: bool,
    pub no_display: bool,
}

impl AppInfo {
    /// Create a new app info
    pub fn new(id: impl Into<String>, name: impl Into<String>, exec: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            generic_name: None,
            description: None,
            categories: vec![AppCategory::Accessories],
            exec: exec.into(),
            icon: None,
            terminal: false,
            startup_notify: true,
            startup_wm_class: None,
            keywords: Vec::new(),
            hidden: false,
            no_display: false,
        }
    }

    /// Create system app
    pub fn system(id: impl Into<String>, name: impl Into<String>, exec: impl Into<String>) -> Self {
        let mut info = Self::new(id, name, exec);
        info.categories = vec![AppCategory::System];
        info
    }

    /// Get display name
    pub fn display_name(&self) -> &str {
        self.generic_name.as_deref().unwrap_or(&self.name)
    }

    /// Check if should be shown
    pub fn should_show(&self) -> bool {
        !self.hidden && !self.no_display
    }
}

/// Running application
#[derive(Debug, Clone)]
pub struct App {
    pub info: AppInfo,
    pub state: AppState,
    pub instance_id: Uuid,
    pub pid: Option<u32>,
    pub window_id: Option<u64>,
    pub working_directory: Option<PathBuf>,
    pub args: Vec<String>,
    pub env: Vec<(String, String)>,
}

impl App {
    /// Create a new app instance
    pub fn new(info: AppInfo) -> Self {
        Self {
            instance_id: Uuid::new_v4(),
            state: AppState::Stopped,
            pid: None,
            window_id: None,
            working_directory: None,
            args: Vec::new(),
            env: Vec::new(),
            info,
        }
    }

    /// Create with arguments
    pub fn with_args(mut self, args: Vec<String>) -> Self {
        self.args = args;
        self
    }

    /// Create with environment
    pub fn with_env(mut self, env: Vec<(String, String)>) -> Self {
        self.env = env;
        self
    }

    /// Create with working directory
    pub fn with_cwd(mut self, cwd: PathBuf) -> Self {
        self.working_directory = Some(cwd);
        self
    }

    /// Get instance ID string
    pub fn instance_id_str(&self) -> String {
        self.instance_id.to_string()
    }

    /// Check if running
    pub fn is_running(&self) -> bool {
        self.state == AppState::Running
    }

    /// Check if can start
    pub fn can_start(&self) -> bool {
        matches!(self.state, AppState::Stopped | AppState::Crashed)
    }

    /// Check if can stop
    pub fn can_stop(&self) -> bool {
        matches!(self.state, AppState::Running | AppState::Paused | AppState::Starting)
    }
}
