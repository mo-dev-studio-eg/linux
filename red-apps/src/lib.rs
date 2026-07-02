//! Red Apps Library
//! 
//! Official applications for Red OS.

pub mod app_manager {
    pub use red_app_manager::*;
}

pub mod file_manager {
    pub use red_file_manager::*;
}

pub mod terminal {
    pub use red_terminal::*;
}

pub mod text_editor {
    pub use red_text_editor::*;
}

pub mod calculator {
    pub use red_calculator::*;
}

pub mod browser {
    pub use red_browser::*;
}

pub mod registry {
    pub use red_registry::*;
}
