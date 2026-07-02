//! Shell Manager
//! 
//! Central shell management.

use super::{Shell, ShellConfig, ShellEvent, ShellState};
use flume::{Receiver, Sender};

/// Shell manager
pub struct ShellManager {
    shell: Option<Shell>,
    event_sender: Sender<ShellEvent>,
}

impl ShellManager {
    /// Create a new manager
    pub fn new() -> Self {
        let (tx, _) = flume::unbounded();
        Self { shell: None, event_sender: tx }
    }

    /// Start the shell
    pub fn start(&mut self) -> anyhow::Result<()> {
        tracing::info!("Starting Red Shell...");
        self.shell = Some(Shell::new(ShellConfig::default()));
        self.send_event(ShellEvent::Started);
        Ok(())
    }

    /// Stop the shell
    pub fn stop(&mut self) -> anyhow::Result<()> {
        self.send_event(ShellEvent::Stopped);
        self.shell = None;
        Ok(())
    }

    /// Get event receiver
    pub fn event_receiver(&self) -> Receiver<ShellEvent> {
        self.event_sender.clone()
    }

    fn send_event(&self, event: ShellEvent) {
        let _ = self.event_sender.send(event);
    }
}

impl Default for ShellManager {
    fn default() -> Self {
        Self::new()
    }
}
