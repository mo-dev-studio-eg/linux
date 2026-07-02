//! Plugin Registry
//! 
//! Plugin registration and lookup.

use std::collections::HashMap;

/// Plugin registry
pub struct PluginRegistry {
    entries: HashMap<String, PluginEntry>,
}

struct PluginEntry {
    name: String,
    version: String,
}

impl PluginRegistry {
    /// Create a new registry
    pub fn new() -> Self {
        Self { entries: HashMap::new() }
    }

    /// Register a plugin
    pub fn register(&mut self, id: String, name: String, version: String) {
        self.entries.insert(id, PluginEntry { name, version });
    }

    /// Get plugin entry
    pub fn get(&self, id: &str) -> Option<&PluginEntry> {
        self.entries.get(id)
    }

    /// List all entries
    pub fn entries(&self) -> Vec<&str> {
        self.entries.keys().map(|s| s.as_str()).collect()
    }
}

impl Default for PluginRegistry {
    fn default() -> Self {
        Self::new()
    }
}
