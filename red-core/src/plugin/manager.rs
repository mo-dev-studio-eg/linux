//! Plugin Manager
//! 
//! Central plugin management.

use std::collections::HashMap;
use std::sync::Arc;
use parking_lot::RwLock;

/// Plugin manager
pub struct PluginManager {
    plugins: Arc<RwLock<HashMap<String, PluginInfo>>>,
}

struct PluginInfo {
    name: String,
    version: String,
}

impl PluginManager {
    /// Create a new manager
    pub fn new() -> Self {
        Self {
            plugins: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Load plugins from directory
    pub fn load_plugins(&self) -> anyhow::Result<()> {
        tracing::info!("Loading plugins...");
        Ok(())
    }

    /// Register a plugin
    pub fn register(&self, name: String, version: String) {
        self.plugins.write().insert(name.clone(), PluginInfo { name, version });
    }

    /// List loaded plugins
    pub fn list_plugins(&self) -> Vec<String> {
        self.plugins.read().keys().cloned().collect()
    }

    /// Get plugin count
    pub fn plugin_count(&self) -> usize {
        self.plugins.read().len()
    }
}

impl Default for PluginManager {
    fn default() -> Self {
        Self::new()
    }
}
