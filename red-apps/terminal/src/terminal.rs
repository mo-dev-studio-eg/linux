//! Terminal
//! 
//! Terminal emulator component.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Terminal color
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    Black,
    Red,
    Green,
    Yellow,
    Blue,
    Magenta,
    Cyan,
    White,
    BrightBlack,
    BrightRed,
    BrightGreen,
    BrightYellow,
    BrightBlue,
    BrightMagenta,
    BrightCyan,
    BrightWhite,
    Default,
}

impl Default for Color {
    fn default() -> Self {
        Self::Default
    }
}

/// Terminal cell (character with attributes)
#[derive(Debug, Clone)]
pub struct Cell {
    pub char: char,
    pub foreground: Color,
    pub background: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub inverse: bool,
}

impl Default for Cell {
    fn default() -> Self {
        Self {
            char: ' ',
            foreground: Color::Default,
            background: Color::Default,
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            inverse: false,
        }
    }
}

impl Cell {
    /// Create a new cell with character
    pub fn new(char: char) -> Self {
        Self {
            char,
            ..Default::default()
        }
    }

    /// Reset cell to default
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Terminal cursor
#[derive(Debug, Clone, Copy)]
pub struct Cursor {
    pub x: usize,
    pub y: usize,
    pub visible: bool,
    pub blinking: bool,
}

impl Default for Cursor {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            visible: true,
            blinking: true,
        }
    }
}

/// Scrollback buffer
#[derive(Debug)]
pub struct Scrollback {
    lines: VecDeque<Vec<Cell>>,
    max_lines: usize,
}

impl Scrollback {
    /// Create a new scrollback buffer
    pub fn new(max_lines: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            max_lines,
        }
    }

    /// Push a line
    pub fn push_line(&mut self, line: Vec<Cell>) {
        self.lines.push_back(line);
        while self.lines.len() > self.max_lines {
            self.lines.pop_front();
        }
    }

    /// Get line at index
    pub fn get_line(&self, index: usize) -> Option<&Vec<Cell>> {
        self.lines.get(index)
    }

    /// Get total lines
    pub fn len(&self) -> usize {
        self.lines.len()
    }

    /// Check if empty
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }
}

/// Terminal buffer
#[derive(Debug)]
pub struct TerminalBuffer {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<Cell>>,
    pub cursor: Cursor,
    pub scrollback: Scrollback,
    pub scroll_top: usize,
    pub scroll_bottom: usize,
    pub saved_cursor: Cursor,
    pub current_foreground: Color,
    pub current_background: Color,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub inverse: bool,
}

impl TerminalBuffer {
    /// Create a new terminal buffer
    pub fn new(width: usize, height: usize) -> Self {
        let cells = vec![vec![Cell::default(); width]; height];
        Self {
            width,
            height,
            cells,
            cursor: Cursor::default(),
            scrollback: Scrollback::new(10000),
            scroll_top: 0,
            scroll_bottom: height - 1,
            saved_cursor: Cursor::default(),
            current_foreground: Color::Default,
            current_background: Color::Default,
            bold: false,
            italic: false,
            underline: false,
            inverse: false,
        }
    }

    /// Resize buffer
    pub fn resize(&mut self, width: usize, height: usize) {
        let mut new_cells = vec![vec![Cell::default(); width]; height];
        
        for y in 0..height.min(self.height) {
            for x in 0..width.min(self.width) {
                new_cells[y][x] = self.cells[y][x].clone();
            }
        }

        self.width = width;
        self.height = height;
        self.cells = new_cells;
        self.scroll_bottom = height - 1;
    }

    /// Write character at cursor position
    pub fn write_char(&mut self, ch: char) {
        let x = self.cursor.x.min(self.width - 1);
        let y = self.cursor.y.min(self.height - 1);
        
        self.cells[y][x] = Cell {
            char: ch,
            foreground: self.current_foreground,
            background: self.current_background,
            bold: self.bold,
            italic: self.italic,
            underline: self.underline,
            inverse: self.inverse,
            strikethrough: false,
        };

        // Advance cursor
        self.cursor.x += 1;
        if self.cursor.x >= self.width {
            self.cursor.x = 0;
            self.cursor.y += 1;
            if self.cursor.y > self.scroll_bottom {
                self.scroll_up(1);
            }
        }
    }

    /// Move cursor
    pub fn move_cursor(&mut self, x: isize, y: isize) {
        let new_x = self.cursor.x as isize + x;
        let new_y = self.cursor.y as isize + y;
        
        self.cursor.x = new_x.clamp(0, self.width as isize - 1) as usize;
        self.cursor.y = new_y.clamp(self.scroll_top as isize, self.scroll_bottom as isize) as usize;
    }

    /// Set cursor position
    pub fn set_cursor(&mut self, x: usize, y: usize) {
        self.cursor.x = x.min(self.width - 1);
        self.cursor.y = y.clamp(self.scroll_top, self.scroll_bottom);
    }

    /// Scroll up
    pub fn scroll_up(&mut self, lines: usize) {
        // Save line to scrollback
        self.scrollback.push_line(self.cells[self.scroll_top].clone());
        
        // Move lines up
        for y in self.scroll_top..self.scroll_bottom {
            self.cells[y] = self.cells[y + 1].clone();
        }
        
        // Clear last line
        self.cells[self.scroll_bottom] = vec![Cell::default(); self.width];
        
        if self.cursor.y > self.scroll_top {
            self.cursor.y -= 1;
        }
    }

    /// Scroll down
    pub fn scroll_down(&mut self, lines: usize) {
        for _ in 0..lines {
            // Move lines down
            for y in (self.scroll_top + 1..=self.scroll_bottom).rev() {
                self.cells[y] = self.cells[y - 1].clone();
            }
            
            // Clear first line
            self.cells[self.scroll_top] = vec![Cell::default(); self.width];
        }
        
        if self.cursor.y < self.scroll_bottom {
            self.cursor.y += 1;
        }
    }

    /// Clear screen
    pub fn clear_screen(&mut self) {
        for row in &mut self.cells {
            *row = vec![Cell::default(); self.width];
        }
        self.cursor.x = 0;
        self.cursor.y = 0;
    }

    /// Clear line
    pub fn clear_line(&mut self) {
        let y = self.cursor.y;
        self.cells[y] = vec![Cell::default(); self.width];
    }

    /// Save cursor
    pub fn save_cursor(&mut self) {
        self.saved_cursor = self.cursor;
    }

    /// Restore cursor
    pub fn restore_cursor(&mut self) {
        self.cursor = self.saved_cursor;
    }

    /// Insert lines
    pub fn insert_lines(&mut self, count: usize) {
        for _ in 0..count {
            for y in (self.cursor.y..self.scroll_bottom).rev() {
                self.cells[y] = std::mem::take(&mut self.cells[y + 1]);
            }
            self.cells[self.scroll_bottom] = vec![Cell::default(); self.width];
        }
    }

    /// Delete lines
    pub fn delete_lines(&mut self, count: usize) {
        for _ in 0..count {
            for y in self.cursor.y..self.scroll_bottom {
                self.cells[y] = std::mem::take(&mut self.cells[y + 1]);
            }
            self.cells[self.scroll_bottom] = vec![Cell::default(); self.width];
        }
    }

    /// Get visible lines
    pub fn visible_lines(&self) -> &[Vec<Cell>] {
        &self.cells
    }
}

/// Terminal configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TerminalConfig {
    pub font_family: String,
    pub font_size: u32,
    pub scrollback_lines: usize,
    pub cursor_style: CursorStyle,
    pub bell_enabled: bool,
    pub transparency: f32,
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            font_family: "monospace".to_string(),
            font_size: 14,
            scrollback_lines: 10000,
            cursor_style: CursorStyle::Block,
            bell_enabled: true,
            transparency: 0.9,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CursorStyle {
    Block,
    Underline,
    Bar,
}

impl Default for CursorStyle {
    fn default() -> Self {
        Self::Block
    }
}
