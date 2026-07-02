//! Plugin Context
//! 
//! Context provided to plugins.

/// Plugin context
pub struct PluginContext;

impl PluginContext {
    /// Create a new context
    pub fn new() -> Self {
        Self
    }
}

impl Default for PluginContext {
    fn default() -> Self {
        Self::new()
    }
}
