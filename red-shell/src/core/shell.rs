//! Shell
//! 
//! Shell instance.

use super::ShellConfig;

/// Shell instance
pub struct Shell {
    config: ShellConfig,
}

impl Shell {
    /// Create a new shell
    pub fn new(config: ShellConfig) -> Self {
        Self { config }
    }
}
