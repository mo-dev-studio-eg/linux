//! Red Registry
//! 
//! Application registry for Red OS.

mod registry;
mod entry;

pub use registry::AppRegistry;
pub use entry::{AppEntry, DesktopEntry};
