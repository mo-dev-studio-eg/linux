//! App Registry
//! 
//! Application registry manager.

use super::entry::AppEntry;
use std::collections::{HashMap, HashSet};
use std::fs;

/// Application registry
pub struct AppRegistry {
    apps: HashMap<String, AppEntry>,
    categories: HashMap<String, Vec<String>>,
    mime_handlers: HashMap<String, Vec<String>>,
}

impl AppRegistry {
    /// Create a new registry
    pub fn new() -> Self {
        Self {
            apps: HashMap::new(),
            categories: HashMap::new(),
            mime_handlers: HashMap::new(),
        }
    }

    /// Register an application
    pub fn register(&mut self, entry: AppEntry) {
        let id = entry.id.clone();
        
        // Add to apps
        self.apps.insert(id.clone(), entry.clone());
        
        // Add to categories
        for category in &entry.categories {
            self.categories
                .entry(category.clone())
                .or_default()
                .push(id.clone());
        }
        
        // Add MIME type handlers
        for mime in &entry.mime_types {
            self.mime_handlers
                .entry(mime.clone())
                .or_default()
                .push(id.clone());
        }
    }

    /// Unregister an application
    pub fn unregister(&mut self, id: &str) {
        if let Some(app) = self.apps.remove(id) {
            // Remove from categories
            for category in &app.categories {
                if let Some(ids) = self.categories.get_mut(category) {
                    ids.retain(|i| i != id);
                }
            }
            
            // Remove from MIME handlers
            for mime in &app.mime_types {
                if let Some(ids) = self.mime_handlers.get_mut(mime) {
                    ids.retain(|i| i != id);
                }
            }
        }
    }

    /// Get application by ID
    pub fn get(&self, id: &str) -> Option<&AppEntry> {
        self.apps.get(id)
    }

    /// List all applications
    pub fn list_all(&self) -> Vec<&AppEntry> {
        self.apps.values().filter(|app| app.should_show()).collect()
    }

    /// List applications by category
    pub fn list_by_category(&self, category: &str) -> Vec<&AppEntry> {
        self.categories
            .get(category)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.apps.get(id))
                    .filter(|app| app.should_show())
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Get default handler for MIME type
    pub fn get_default_handler(&self, mime_type: &str) -> Option<&AppEntry> {
        self.mime_handlers
            .get(mime_type)
            .and_then(|ids| ids.first())
            .and_then(|id| self.apps.get(id))
    }

    /// Get all handlers for MIME type
    pub fn get_handlers(&self, mime_type: &str) -> Vec<&AppEntry> {
        self.mime_handlers
            .get(mime_type)
            .map(|ids| {
                ids.iter()
                    .filter_map(|id| self.apps.get(id))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Search applications
    pub fn search(&self, query: &str) -> Vec<&AppEntry> {
        let query_lower = query.to_lowercase();
        
        self.apps.values()
            .filter(|app| {
                app.should_show() && (
                    app.name.to_lowercase().contains(&query_lower) ||
                    app.generic_name.as_ref().map(|g| g.to_lowercase().contains(&query_lower)).unwrap_or(false) ||
                    app.keywords.iter().any(|k| k.to_lowercase().contains(&query_lower))
                )
            })
            .collect()
    }

    /// Load from desktop files
    pub fn load_desktop_files(&mut self, directory: &str) -> std::io::Result<usize> {
        let mut count = 0;
        
        if let Ok(entries) = fs::read_dir(directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                
                if path.extension().map(|e| e == "desktop").unwrap_or(false) {
                    if let Ok(content) = fs::read_to_string(&path) {
                        if let Ok(desktop_entry) = serde_ini::from_str::<super::entry::DesktopEntry>(&content) {
                            let id = path.file_stem()
                                .and_then(|s| s.to_str())
                                .unwrap_or("unknown")
                                .to_string();
                            
                            let app_entry = desktop_entry.to_app_entry(id);
                            self.register(app_entry);
                            count += 1;
                        }
                    }
                }
            }
        }
        
        Ok(count)
    }

    /// Get category count
    pub fn category_count(&self) -> usize {
        self.categories.len()
    }

    /// Get all categories
    pub fn categories(&self) -> Vec<&String> {
        self.categories.keys().collect()
    }

    /// Get app count
    pub fn app_count(&self) -> usize {
        self.apps.len()
    }
}

impl Default for AppRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Standard desktop categories
pub mod categories {
    pub const AUDIO_VIDEO: &str = "AudioVideo";
    pub const AUDIO: &str = "Audio";
    pub const VIDEO: &str = "Video";
    pub const DEVELOPMENT: &str = "Development";
    pub const EDUCATION: &str = "Education";
    pub const GAME: &str = "Game";
    pub const GRAPHICS: &str = "Graphics";
    pub const NETWORK: &str = "Network";
    pub const OFFICE: &str = "Office";
    pub const SCIENCE: &str = "Science";
    pub const SETTINGS: &str = "Settings";
    pub const SYSTEM: &str = "System";
    pub const UTILITY: &str = "Utility";
}
