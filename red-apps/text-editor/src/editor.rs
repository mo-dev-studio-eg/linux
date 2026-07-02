//! Editor
//! 
//! Text editor component.

use super::buffer::{TextBuffer, Position};
use serde::{Deserialize, Serialize};

/// Editor mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EditorMode {
    Normal,
    Insert,
    Visual,
    Command,
}

impl Default for EditorMode {
    fn default() -> Self {
        Self::Normal
    }
}

/// Selection
#[derive(Debug, Clone, Default)]
pub struct Selection {
    pub start: Position,
    pub end: Position,
}

/// Editor
pub struct Editor {
    buffer: TextBuffer,
    cursor: Position,
    view_offset: Position,
    selection: Option<Selection>,
    mode: EditorMode,
    file_path: Option<String>,
    modified: bool,
}

impl Editor {
    /// Create a new editor
    pub fn new() -> Self {
        Self {
            buffer: TextBuffer::new(),
            cursor: Position::default(),
            view_offset: Position::default(),
            selection: None,
            mode: EditorMode::Normal,
            file_path: None,
            modified: false,
        }
    }

    /// Create with file
    pub fn open(path: &str) -> anyhow::Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let mut editor = Self {
            buffer: TextBuffer::with_content(&content),
            cursor: Position::default(),
            view_offset: Position::default(),
            selection: None,
            mode: EditorMode::Normal,
            file_path: Some(path.to_string()),
            modified: false,
        };
        Ok(editor)
    }

    /// Get buffer
    pub fn buffer(&self) -> &TextBuffer {
        &self.buffer
    }

    /// Get cursor position
    pub fn cursor(&self) -> Position {
        self.cursor
    }

    /// Set cursor position
    pub fn set_cursor(&mut self, pos: Position) {
        self.cursor.line = pos.line.min(self.buffer.line_count().saturating_sub(1));
        if let Some(line) = self.buffer.get_line(self.cursor.line) {
            self.cursor.col = pos.col.min(line.content.len());
        }
    }

    /// Move cursor
    pub fn move_cursor(&mut self, dir: Direction) {
        match dir {
            Direction::Up => {
                if self.cursor.line > 0 {
                    self.cursor.line -= 1;
                }
            }
            Direction::Down => {
                self.cursor.line = (self.cursor.line + 1)
                    .min(self.buffer.line_count().saturating_sub(1));
            }
            Direction::Left => {
                if self.cursor.col > 0 {
                    self.cursor.col -= 1;
                } else if self.cursor.line > 0 {
                    self.cursor.line -= 1;
                    if let Some(line) = self.buffer.get_line(self.cursor.line) {
                        self.cursor.col = line.content.len();
                    }
                }
            }
            Direction::Right => {
                if let Some(line) = self.buffer.get_line(self.cursor.line) {
                    if self.cursor.col < line.content.len() {
                        self.cursor.col += 1;
                    } else {
                        self.cursor.line = (self.cursor.line + 1)
                            .min(self.buffer.line_count().saturating_sub(1));
                        self.cursor.col = 0;
                    }
                }
            }
        }
    }

    /// Insert character
    pub fn insert_char(&mut self, ch: char) {
        self.buffer.insert(self.cursor, &ch.to_string());
        self.move_cursor(Direction::Right);
        self.modified = true;
    }

    /// Insert text
    pub fn insert_text(&mut self, text: &str) {
        self.buffer.insert(self.cursor, text);
        self.modified = true;
    }

    /// Delete character
    pub fn delete_char(&mut self, forward: bool) {
        if forward {
            if let Some(line) = self.buffer.get_line(self.cursor.line) {
                if self.cursor.col < line.content.len() {
                    self.buffer.delete(self.cursor, Position {
                        line: self.cursor.line,
                        col: self.cursor.col + 1,
                    });
                } else if self.cursor.line < self.buffer.line_count() - 1 {
                    let next = self.buffer.delete_line(self.cursor.line + 1);
                    if let Some(text) = next {
                        if let Some(current) = self.buffer.get_line(self.cursor.line) {
                            let new_content = format!("{}{}", current.content, text);
                            // Would need a replace method
                        }
                    }
                }
            }
        } else {
            self.move_cursor(Direction::Left);
            self.buffer.delete(self.cursor, Position {
                line: self.cursor.line,
                col: self.cursor.col + 1,
            });
        }
        self.modified = true;
    }

    /// New line
    pub fn new_line(&mut self) {
        self.buffer.insert_line(self.cursor.line, String::new());
        self.move_cursor(Direction::Down);
        self.cursor.col = 0;
        self.modified = true;
    }

    /// Save file
    pub fn save(&self) -> anyhow::Result<()> {
        if let Some(path) = &self.file_path {
            std::fs::write(path, self.buffer.text())?;
            tracing::info!("Saved file: {}", path);
        }
        Ok(())
    }

    /// Save as
    pub fn save_as(&mut self, path: &str) -> anyhow::Result<()> {
        std::fs::write(path, self.buffer.text())?;
        self.file_path = Some(path.to_string());
        self.modified = false;
        tracing::info!("Saved file as: {}", path);
        Ok(())
    }

    /// Get mode
    pub fn mode(&self) -> EditorMode {
        self.mode
    }

    /// Set mode
    pub fn set_mode(&mut self, mode: EditorMode) {
        self.mode = mode;
    }

    /// Check if modified
    pub fn is_modified(&self) -> bool {
        self.modified
    }

    /// Get file path
    pub fn file_path(&self) -> Option<&str> {
        self.file_path.as_deref()
    }

    /// Get selection
    pub fn selection(&self) -> Option<&Selection> {
        self.selection.as_ref()
    }
}

impl Default for Editor {
    fn default() -> Self {
        Self::new()
    }
}

/// Direction
#[derive(Debug, Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
