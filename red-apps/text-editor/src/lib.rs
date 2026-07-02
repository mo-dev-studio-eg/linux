//! Red Text Editor
//! 
//! Text editor application for Red OS.

mod editor;
mod buffer;
mod syntax;

pub use editor::{Editor, EditorMode};
pub use buffer::TextBuffer;
pub use syntax::{SyntaxHighlighter, SyntaxTheme};
