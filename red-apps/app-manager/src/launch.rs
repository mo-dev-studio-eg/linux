//! Launcher
//! 
//! Application launcher with freedesktop support.

use super::app::AppInfo;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use anyhow::Result;

/// Desktop entry parser
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopEntry {
    #[serde(rename = "Desktop Entry")]
    pub entry: DesktopEntryData,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DesktopEntryData {
    #[serde(rename = "Type")]
    pub entry_type: String,
    #[serde(rename = "Version")]
    pub version: Option<String>,
    #[serde(rename = "Name")]
    pub name: String,
    #[serde(rename = "GenericName")]
    pub generic_name: Option<String>,
    #[serde(rename = "NoDisplay")]
    pub no_display: Option<bool>,
    #[serde(rename = "Comment")]
    pub comment: Option<String>,
    #[serde(rename = "Icon")]
    pub icon: Option<String>,
    #[serde(rename = "Exec")]
    pub exec: String,
    #[serde(rename = "Path")]
    pub path: Option<String>,
    #[serde(rename = "Terminal")]
    pub terminal: Option<bool>,
    #[serde(rename = "Categories")]
    pub categories: Option<String>,
    #[serde(rename = "Keywords")]
    pub keywords: Option<String>,
    #[serde(rename = "StartupNotify")]
    pub startup_notify: Option<bool>,
    #[serde(rename = "StartupWMClass")]
    pub startup_wm_class: Option<String>,
    #[serde(rename = "Hidden")]
    pub hidden: Option<bool>,
}

impl DesktopEntry {
    /// Parse from file
    pub fn from_file(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)?;
        Self::parse(&content)
    }

    /// Parse from string
    pub fn parse(content: &str) -> Result<Self> {
        let entry: DesktopEntry = serde_ini::from_str(content)?;
        Ok(entry)
    }

    /// Convert to AppInfo
    pub fn to_app_info(&self, id: &str) -> AppInfo {
        let categories = self.entry.categories
            .as_ref()
            .map(|c| parse_categories(c))
            .unwrap_or_default();

        let keywords = self.entry.keywords
            .as_ref()
            .map(|k| k.split(';').map(String::from).collect())
            .unwrap_or_default();

        AppInfo {
            id: id.to_string(),
            name: self.entry.name.clone(),
            generic_name: self.entry.generic_name.clone(),
            description: self.entry.comment.clone(),
            categories,
            exec: self.entry.exec.clone(),
            icon: self.entry.icon.clone(),
            terminal: self.entry.terminal.unwrap_or(false),
            startup_notify: self.entry.startup_notify.unwrap_or(true),
            startup_wm_class: self.entry.startup_wm_class.clone(),
            keywords,
            hidden: self.entry.hidden.unwrap_or(false),
            no_display: self.entry.no_display.unwrap_or(false),
        }
    }
}

/// Parse categories string
fn parse_categories(categories: &str) -> Vec<super::app::AppCategory> {
    use super::app::AppCategory;
    
    categories.split(';')
        .filter_map(|c| match c.trim() {
            "System" => Some(AppCategory::System),
            "Accessories" | "Utility" => Some(AppCategory::Accessories),
            "Development" => Some(AppCategory::Development),
            "Graphics" | "Graphic" => Some(AppCategory::Graphics),
            "Network" | "Internet" => Some(AppCategory::Internet),
            "AudioVideo" | "Multimedia" => Some(AppCategory::Multimedia),
            "Office" => Some(AppCategory::Office),
            "Settings" => Some(AppCategory::Settings),
            "Utility" => Some(AppCategory::Utility),
            _ => None,
        })
        .collect()
}

/// Launcher
pub struct Launcher {
    data_dirs: Vec<String>,
}

impl Launcher {
    /// Create a new launcher
    pub fn new() -> Self {
        let data_dirs = vec![
            format!("{}/.local/share/applications", std::env::var("HOME").unwrap_or_default()),
            "/usr/share/applications".to_string(),
            "/usr/local/share/applications".to_string(),
        ];
        
        Self { data_dirs }
    }

    /// Create with custom data directories
    pub fn with_dirs(dirs: Vec<String>) -> Self {
        Self { data_dirs: dirs }
    }

    /// Scan for desktop entries
    pub fn scan(&self) -> Result<HashMap<String, AppInfo>> {
        let mut apps = HashMap::new();
        
        for dir in &self.data_dirs {
            if let Ok(entries) = fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().map(|e| e == "desktop").unwrap_or(false) {
                        if let Ok(app_entry) = DesktopEntry::from_file(&path) {
                            let id = path.file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("unknown")
                                .to_string();
                            
                            let app_info = app_entry.to_app_info(&id);
                            if app_info.should_show() {
                                apps.insert(id, app_info);
                            }
                        }
                    }
                }
            }
        }
        
        Ok(apps)
    }

    /// Load apps from a specific directory
    pub fn load_from_dir(&self, dir: &str) -> Result<Vec<AppInfo>> {
        let mut apps = Vec::new();
        
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "desktop").unwrap_or(false) {
                    if let Ok(app_entry) = DesktopEntry::from_file(&path) {
                        let id = path.file_stem()
                            .and_then(|s| s.to_str())
                            .unwrap_or("unknown")
                            .to_string();
                        
                        let app_info = app_entry.to_app_info(&id);
                        apps.push(app_info);
                    }
                }
            }
        }
        
        Ok(apps)
    }
}

impl Default for Launcher {
    fn default() -> Self {
        Self::new()
    }
}
