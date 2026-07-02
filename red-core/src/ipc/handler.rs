//! IPC Handler
//! 
//! Message handler for IPC.

/// IPC handler trait
pub trait IpcHandler: Send + Sync {
    /// Handle a message
    fn handle(&self, data: &[u8]) -> Vec<u8>;
}

/// IPC handler wrapper
pub struct IpcHandlerFn<F> {
    handler: F,
}

impl<F: Fn(&[u8]) -> Vec<u8> + Send + Sync> IpcHandler for IpcHandlerFn<F> {
    fn handle(&self, data: &[u8]) -> Vec<u8> {
        (self.handler)(data)
    }
}
