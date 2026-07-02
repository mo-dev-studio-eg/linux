//! Shell Events
//! 
//! Shell event types.

/// Shell state
#[derive(Debug, Clone, Copy)]
pub enum ShellState {
    Stopped,
    Starting,
    Running,
    Stopping,
}

/// Shell event
#[derive(Debug, Clone)]
pub enum ShellEvent {
    Started,
    Stopped,
    Locked,
    Unlocked,
    ThemeChanged,
}
