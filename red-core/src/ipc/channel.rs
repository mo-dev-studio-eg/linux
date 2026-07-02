//! IPC Channel
//! 
//! Channel for IPC communication.

use flume::{Sender, Receiver};

/// IPC channel
pub struct IpcChannel<T> {
    sender: Sender<T>,
    receiver: Receiver<T>,
}

impl<T> IpcChannel<T> {
    /// Create a new channel
    pub fn new() -> Self {
        let (sender, receiver) = flume::unbounded();
        Self { sender, receiver }
    }

    /// Get sender
    pub fn sender(&self) -> &Sender<T> {
        &self.sender
    }

    /// Get receiver
    pub fn receiver(&self) -> &Receiver<T> {
        &self.receiver
    }
}

impl<T> Default for IpcChannel<T> {
    fn default() -> Self {
        Self::new()
    }
}
