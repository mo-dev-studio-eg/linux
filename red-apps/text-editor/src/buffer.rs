//! Text Buffer
//! 
//! Text buffer for editor.

use std::collections::VecDeque;

/// Text line
#[derive(Debug, Clone)]
pub struct TextLine {
    pub content: String,
    pub indent: usize,
}

impl TextLine {
    /// Create a new line
    pub fn new(content: String) -> Self {
        let indent = content.len() - content.trim_start().len();
        Self { content, indent }
    }

    /// Get line text without indent
    pub fn text(&self) -> &str {
        self.content.trim_start()
    }
}

/// Text buffer
#[derive(Debug)]
pub struct TextBuffer {
    lines: VecDeque<TextLine>,
    total_lines: usize,
    total_chars: usize,
    undo_stack: Vec<UndoAction>,
    redo_stack: Vec<UndoAction>,
}

#[derive(Debug, Clone)]
pub enum UndoAction {
    Insert { line: usize, text: String },
    Delete { line: usize, text: String, after: Option<String> },
    Replace { line: usize, old: String, new: String },
}

impl TextBuffer {
    /// Create a new buffer
    pub fn new() -> Self {
        Self {
            lines: VecDeque::new(),
            total_lines: 1,
            total_chars: 0,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Create with content
    pub fn with_content(content: &str) -> Self {
        let lines: VecDeque<TextLine> = content.lines()
            .map(|l| TextLine::new(l.to_string()))
            .collect();
        let total_lines = lines.len().max(1);
        let total_chars: usize = lines.iter().map(|l| l.content.len()).sum();
        
        Self {
            lines,
            total_lines,
            total_chars,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Get line count
    pub fn line_count(&self) -> usize {
        self.total_lines
    }

    /// Get character count
    pub fn char_count(&self) -> usize {
        self.total_chars
    }

    /// Get line at index
    pub fn get_line(&self, index: usize) -> Option<&TextLine> {
        self.lines.get(index)
    }

    /// Get all lines
    pub fn lines(&self) -> &VecDeque<TextLine> {
        &self.lines
    }

    /// Insert text at position
    pub fn insert(&mut self, pos: Position, text: &str) {
        let line_idx = pos.line.min(self.lines.len().saturating_sub(1));
        
        if let Some(line) = self.lines.get_mut(line_idx) {
            line.content.insert_str(pos.col, text);
            self.total_chars += text.len();
        }
    }

    /// Delete text at position
    pub fn delete(&mut self, start: Position, end: Position) -> String {
        let mut deleted = String::new();
        
        if start.line == end.line {
            if let Some(line) = self.lines.get_mut(start.line) {
                deleted = line.content.drain(start.col..end.col).collect();
                self.total_chars = self.total_chars.saturating_sub(deleted.len());
            }
        }
        
        deleted
    }

    /// Insert line
    pub fn insert_line(&mut self, after: usize, content: String) {
        let line = TextLine::new(content);
        self.total_chars += line.content.len();
        
        if after >= self.lines.len() {
            self.lines.push_back(line);
        } else {
            self.lines.insert(after + 1, line);
        }
        self.total_lines += 1;
    }

    /// Delete line
    pub fn delete_line(&mut self, index: usize) -> Option<String> {
        if let Some(line) = self.lines.remove(index) {
            self.total_chars = self.total_chars.saturating_sub(line.content.len());
            self.total_lines = self.total_lines.saturating_sub(1);
            Some(line.content)
        } else {
            None
        }
    }

    /// Get text content
    pub fn text(&self) -> String {
        self.lines.iter()
            .map(|l| l.content.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Undo
    pub fn undo(&mut self) -> bool {
        if let Some(action) = self.undo_stack.pop() {
            self.redo_stack.push(action.clone());
            match action {
                UndoAction::Insert { line, text } => {
                    self.delete_line(line);
                }
                UndoAction::Delete { line, text, after } => {
                    self.insert_line(line.saturating_sub(1), text);
                }
                UndoAction::Replace { line, old, new } => {
                    if let Some(l) = self.lines.get_mut(line) {
                        l.content = old;
                    }
                }
            }
            true
        } else {
            false
        }
    }

    /// Redo
    pub fn redo(&mut self) -> bool {
        if let Some(action) = self.redo_stack.pop() {
            self.undo_stack.push(action.clone());
            match action {
                UndoAction::Insert { line, text } => {
                    self.insert_line(line.saturating_sub(1), text);
                }
                UndoAction::Delete { line, text, after } => {
                    self.delete_line(line);
                }
                UndoAction::Replace { line, old, new } => {
                    if let Some(l) = self.lines.get_mut(line) {
                        l.content = new;
                    }
                }
            }
            true
        } else {
            false
        }
    }
}

impl Default for TextBuffer {
    fn default() -> Self {
        Self::new()
    }
}

/// Cursor position
#[derive(Debug, Clone, Copy, Default)]
pub struct Position {
    pub line: usize,
    pub col: usize,
}

impl Position {
    /// Create a new position
    pub fn new(line: usize, col: usize) -> Self {
        Self { line, col }
    }
}
