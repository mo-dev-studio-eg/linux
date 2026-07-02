//! Shell Config
//! 
//! Shell configuration.

use serde::{Deserialize, Serialize};

/// Shell configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShellConfig {
    pub auto_start: bool,
    pub show_desktop_icons: bool,
    pub enable_hot_corners: bool,
    pub enable_workspaces: bool,
    pub workspace_count: u8,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            auto_start: true,
            show_desktop_icons: true,
            enable_hot_corners: true,
            enable_workspaces: true,
            workspace_count: 4,
        }
    }
}
