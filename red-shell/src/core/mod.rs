//! Core Module
//! 
//! Shell core management.

mod manager;
mod shell;
mod config;
mod event;

pub use manager::ShellManager;
pub use shell::Shell;
pub use config::ShellConfig;
pub use event::{ShellEvent, ShellState};
