//! Red OS Main Binary
//! 
//! Entry point for Red OS desktop platform.

use red_core::plugin::PluginManager;
use red_core::api::ApiRegistry;
use red_shell::core::ShellManager;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize logging
    tracing_subscriber::fmt()
        .with_env_filter("red=info")
        .with_target(false)
        .init();
    
    tracing::info!("Starting Red OS...");
    
    // Initialize plugin manager
    let plugin_manager = PluginManager::new();
    plugin_manager.load_plugins()?;
    
    // Initialize API registry
    let api_registry = ApiRegistry::new();
    
    // Initialize shell manager
    let shell = ShellManager::new();
    shell.start()?;
    
    tracing::info!("Red OS initialized successfully");
    
    // Keep running
    tokio::signal::ctrl_c().await?;
    
    tracing::info!("Shutting down Red OS...");
    shell.stop()?;
    
    Ok(())
}
