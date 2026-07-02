//! IPC Message
//! 
//! Message types for IPC.

use serde::{Deserialize, Serialize};

/// IPC message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IpcMessage {
    pub id: u64,
    pub method: String,
    pub payload: Vec<u8>,
}

impl IpcMessage {
    /// Create a new message
    pub fn new(method: impl Into<String>, payload: Vec<u8>) -> Self {
        Self {
            id: 0,
            method: method.into(),
            payload,
        }
    }
}
