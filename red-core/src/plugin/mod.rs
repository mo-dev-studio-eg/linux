//! Plugin System
//! 
//! Dynamic plugin management for Red OS.

mod loader;
mod manager;
mod registry;
mod context;

pub use loader::PluginLoader;
pub use manager::PluginManager;
pub use registry::PluginRegistry;
pub use context::PluginContext;

/// Plugin trait for implementing plugins
pub trait Plugin: Send + Sync {
    /// Get plugin name
    fn name(&self) -> &str;
    /// Get plugin version
    fn version(&self) -> &str;
    /// Initialize the plugin
    fn init(&self, context: &PluginContext) -> anyhow::Result<()>;
    /// Shutdown the plugin
    fn shutdown(&self) -> anyhow::Result<()>;
}
