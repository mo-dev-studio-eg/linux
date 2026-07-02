//! IPC System
//! 
//! Inter-process communication.

mod bus;
mod channel;
mod handler;
mod message;

pub use bus::IpcBus;
pub use channel::IpcChannel;
pub use handler::IpcHandler;
pub use message::IpcMessage;
