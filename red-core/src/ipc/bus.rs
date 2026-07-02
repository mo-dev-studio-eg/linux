//! IPC Bus
//! 
//! Message bus for IPC.

use std::collections::HashMap;
use flume::{Sender, Receiver};

/// IPC bus
pub struct IpcBus {
    channels: HashMap<String, Sender<Vec<u8>>>,
}

impl IpcBus {
    /// Create a new bus
    pub fn new() -> Self {
        Self { channels: HashMap::new() }
    }

    /// Create a channel
    pub fn create_channel(&mut self, name: String) -> Receiver<Vec<u8>> {
        let (tx, rx) = flume::unbounded();
        self.channels.insert(name, tx);
        rx
    }
}

impl Default for IpcBus {
    fn default() -> Self {
        Self::new()
    }
}
