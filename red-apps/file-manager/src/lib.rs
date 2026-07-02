//! Red File Manager
//! 
//! File browser and management application for Red OS.

mod model;
mod view;
mod controller;

pub use model::{FileItem, FileType, FilePermissions};
pub use view::FileView;
pub use controller::FileController;
