//! Plugin Loader
//! 
//! Dynamic library loading for plugins.

use std::path::Path;
use anyhow::Result;

/// Plugin loader
pub struct PluginLoader;

impl PluginLoader {
    /// Create a new loader
    pub fn new() -> Self {
        Self
    }

    /// Load a plugin from path
    pub fn load<P: AsRef<Path>>(&self, path: P) -> Result<libloading::Library> {
        let path = path.as_ref();
        tracing::info!("Loading plugin from: {:?}", path);
        unsafe { libloading::Library::new(path).map_err(Into::into) }
    }
}

impl Default for PluginLoader {
    fn default() -> Self {
        Self::new()
    }
}
