//! App Entry
//! 
//! Application entry definition.

use serde::{Deserialize, Serialize};

/// Application entry
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    pub generic_name: Option<String>,
    pub description: Option<String>,
    pub icon: Option<String>,
    pub exec: String,
    pub terminal: bool,
    pub categories: Vec<String>,
    pub keywords: Vec<String>,
    pub startup_wm_class: Option<String>,
    pub mime_types: Vec<String>,
    pub hidden: bool,
    pub no_display: bool,
}

impl AppEntry {
    /// Create a new entry
    pub fn new(id: String, name: String, exec: String) -> Self {
        Self {
            id,
            name,
            generic_name: None,
            description: None,
            icon: None,
            exec,
            terminal: false,
            categories: Vec::new(),
            keywords: Vec::new(),
            startup_wm_class: None,
            mime_types: Vec::new(),
            hidden: false,
            no_display: false,
        }
    }

    /// Check if should be shown
    pub fn should_show(&self) -> bool {
        !self.hidden && !self.no_display
    }

    /// Check if supports MIME type
    pub fn supports_mime_type(&self, mime: &str) -> bool {
        self.mime_types.contains(&mime.to_string())
    }
}

/// Desktop entry (freedesktop.org format)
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
    #[serde(rename = "MimeType")]
    pub mime_types: Option<String>,
    #[serde(rename = "Actions")]
    pub actions: Option<String>,
}

impl DesktopEntry {
    /// Convert to AppEntry
    pub fn to_app_entry(&self, id: String) -> AppEntry {
        AppEntry {
            id,
            name: self.name.clone(),
            generic_name: self.generic_name.clone(),
            description: self.comment.clone(),
            icon: self.icon.clone(),
            exec: self.exec.clone(),
            terminal: self.terminal.unwrap_or(false),
            categories: self.categories
                .as_ref()
                .map(|c| c.split(';').map(String::from).filter(|s| !s.is_empty()).collect())
                .unwrap_or_default(),
            keywords: self.keywords
                .as_ref()
                .map(|k| k.split(';').map(String::from).filter(|s| !s.is_empty()).collect())
                .unwrap_or_default(),
            startup_wm_class: self.startup_wm_class.clone(),
            mime_types: self.mime_types
                .as_ref()
                .map(|m| m.split(';').map(String::from).filter(|s| !s.is_empty()).collect())
                .unwrap_or_default(),
            hidden: self.hidden.unwrap_or(false),
            no_display: self.no_display.unwrap_or(false),
        }
    }
}
