//! Red App Manager
//! 
//! Application lifecycle management for Red OS.

mod manager;
mod app;
mod launch;

pub use manager::AppManager;
pub use app::{App, AppState, AppInfo};
pub use launch::Launcher;
