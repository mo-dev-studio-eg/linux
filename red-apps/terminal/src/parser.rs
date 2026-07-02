//! Escape Sequence Parser
//! 
//! ANSI escape sequence parser for terminal.

use super::terminal::{Color, TerminalBuffer};

/// Escape sequence type
#[derive(Debug, Clone)]
pub enum EscapeSequence {
    /// Reset
    Reset,
    /// Bold on
    BoldOn,
    /// Bold off
    BoldOff,
    /// Italic on
    ItalicOn,
    /// Italic off
    ItalicOff,
    /// Underline on
    UnderlineOn,
    /// Underline off
    UnderlineOff,
    /// Inverse on
    InverseOn,
    /// Inverse off
    InverseOff,
    /// Set foreground color
    SetForeground(Color),
    /// Set background color
    SetBackground(Color),
    /// Reset foreground
    ResetForeground,
    /// Reset background
    ResetBackground,
    /// Cursor move
    CursorMove { x: isize, y: isize },
    /// Cursor position
    CursorPosition { x: usize, y: usize },
    /// Save cursor
    SaveCursor,
    /// Restore cursor
    RestoreCursor,
    /// Cursor show
    CursorShow,
    /// Cursor hide
    CursorHide,
    /// Clear screen
    ClearScreen,
    /// Clear line
    ClearLine,
    /// Scroll up
    ScrollUp { lines: usize },
    /// Scroll down
    ScrollDown { lines: usize },
    /// Insert lines
    InsertLines { count: usize },
    /// Delete lines
    DeleteLines { count: usize },
    /// Insert characters
    InsertChars { count: usize },
    /// Delete characters
    DeleteChars { count: usize },
    /// Erase characters
    EraseChars { count: usize },
    /// Tab set
    TabSet,
    /// Tab clear
    TabClear,
    /// Tab forward
    TabForward { count: usize },
    /// Tab backward
    TabBackward { count: usize },
    /// Device attributes
    DeviceAttributes,
    /// Status report
    StatusReport,
}

/// ANSI escape parser
pub struct EscapeParser {
    buffer: Vec<u8>,
    state: ParseState,
    parameters: Vec<u8>,
    intermediate: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq)]
enum ParseState {
    Idle,
    Escape,
    EscapeIntermediate,
    Csi,
    CsiIntermediate,
    Osc,
    Dcs,
}

impl EscapeParser {
    /// Create a new parser
    pub fn new() -> Self {
        Self {
            buffer: Vec::new(),
            state: ParseState::Idle,
            parameters: Vec::new(),
            intermediate: Vec::new(),
        }
    }

    /// Reset parser state
    pub fn reset(&mut self) {
        self.state = ParseState::Idle;
        self.parameters.clear();
        self.intermediate.clear();
    }

    /// Parse data
    pub fn parse(&mut self, data: &[u8], buffer: &mut TerminalBuffer) {
        for &byte in data {
            self.parse_byte(byte, buffer);
        }
    }

    /// Parse a single byte
    fn parse_byte(&mut self, byte: u8, buffer: &mut TerminalBuffer) {
        match self.state {
            ParseState::Idle => {
                match byte {
                    0x1B => {
                        self.state = ParseState::Escape;
                    }
                    0x07 => {
                        // Bell
                        tracing::debug!("Terminal bell");
                    }
                    0x08 => {
                        // Backspace
                        if buffer.cursor.x > 0 {
                            buffer.cursor.x -= 1;
                        }
                    }
                    0x09 => {
                        // Tab
                        let next_tab = ((buffer.cursor.x / 8) + 1) * 8;
                        buffer.cursor.x = next_tab.min(buffer.width - 1);
                    }
                    0x0A | 0x0B | 0x0C => {
                        // Line feed / vertical tab / form feed
                        buffer.cursor.x = 0;
                        buffer.cursor.y += 1;
                        if buffer.cursor.y > buffer.scroll_bottom {
                            buffer.scroll_up(1);
                        }
                    }
                    0x0D => {
                        // Carriage return
                        buffer.cursor.x = 0;
                    }
                    c if c >= 0x20 && c <= 0x7E => {
                        // Printable character
                        buffer.write_char(c as char);
                    }
                    _ => {}
                }
            }
            ParseState::Escape => {
                match byte {
                    0x5B => {
                        // [
                        self.state = ParseState::Csi;
                        self.parameters.clear();
                        self.intermediate.clear();
                    }
                    0x5D => {
                        // ]
                        self.state = ParseState::Osc;
                        self.parameters.clear();
                    }
                    0x50 => {
                        // P - DCS
                        self.state = ParseState::Dcs;
                        self.parameters.clear();
                        self.intermediate.clear();
                    }
                    0x58 | 0x5E | 0x5F => {
                        // SOS, APC, PM - ignored
                        self.state = ParseState::Idle;
                    }
                    0x30...0x3F => {
                        // Intermediate characters
                        self.intermediate.push(byte);
                        self.state = ParseState::EscapeIntermediate;
                    }
                    _ => {
                        self.state = ParseState::Idle;
                    }
                }
            }
            ParseState::EscapeIntermediate => {
                match byte {
                    0x30...0x3F => {
                        self.intermediate.push(byte);
                    }
                    0x38 => {
                        // DECTCEM - cursor on
                        buffer.cursor.visible = true;
                        self.state = ParseState::Idle;
                    }
                    0x6C => {
                        // HTS - horizontal tab set
                        // Would need to track tab stops
                        self.state = ParseState::Idle;
                    }
                    _ => {
                        self.state = ParseState::Idle;
                    }
                }
            }
            ParseState::Csi => {
                match byte {
                    0x00...0x2F => {
                        // Intermediate
                        self.intermediate.push(byte);
                        self.state = ParseState::CsiIntermediate;
                    }
                    0x30...0x39 => {
                        // Parameter byte
                        self.parameters.push(byte);
                    }
                    0x3A...0x3F => {
                        // Intermediate (no parameters)
                        self.intermediate.push(byte);
                    }
                    0x40...0x7E => {
                        // Final byte - execute CSI
                        self.execute_csi(byte, buffer);
                        self.state = ParseState::Idle;
                    }
                    _ => {}
                }
            }
            ParseState::CsiIntermediate => {
                match byte {
                    0x00...0x2F => {
                        self.intermediate.push(byte);
                    }
                    0x30...0x39 => {
                        self.parameters.push(byte);
                        self.state = ParseState::Csi;
                    }
                    0x40...0x7E => {
                        self.execute_csi(byte, buffer);
                        self.state = ParseState::Idle;
                    }
                    _ => {}
                }
            }
            ParseState::Osc => {
                match byte {
                    0x07 => {
                        // BEL terminates OSC
                        self.state = ParseState::Idle;
                    }
                    0x1B => {
                        // ESC can also terminate
                        self.state = ParseState::Escape;
                    }
                    _ => {
                        self.parameters.push(byte);
                    }
                }
            }
            ParseState::Dcs => {
                match byte {
                    0x1B => {
                        self.state = ParseState::Escape;
                    }
                    0x9C => {
                        // ST
                        self.state = ParseState::Idle;
                    }
                    _ => {
                        self.parameters.push(byte);
                    }
                }
            }
        }
    }

    /// Execute CSI sequence
    fn execute_csi(&mut self, final_byte: u8, buffer: &mut TerminalBuffer) {
        let params = parse_parameters(&self.parameters);
        
        match final_byte {
            0x6D => {
                // SGR - select graphic rendition
                self.execute_sgr(&params, buffer);
            }
            0x48 | 0x66 => {
                // CUP/HVP - cursor position
                let y = params.first().and_then(|p| if *p == 0 { Some(0) } else { Some(*p - 1) }).unwrap_or(0);
                let x = params.get(1).and_then(|p| if *p == 0 { Some(0) } else { Some(*p - 1) }).unwrap_or(0);
                buffer.set_cursor(x, y);
            }
            0x41 => {
                // CUU - cursor up
                let n = params.first().copied().unwrap_or(1) as isize;
                buffer.move_cursor(0, -n);
            }
            0x42 => {
                // CUD - cursor down
                let n = params.first().copied().unwrap_or(1) as isize;
                buffer.move_cursor(0, n);
            }
            0x43 => {
                // CUF - cursor forward
                let n = params.first().copied().unwrap_or(1) as isize;
                buffer.move_cursor(n, 0);
            }
            0x44 => {
                // CUB - cursor back
                let n = params.first().copied().unwrap_or(1) as isize;
                buffer.move_cursor(-n, 0);
            }
            0x45 => {
                // CNL - cursor next line
                let n = params.first().copied().unwrap_or(1) as usize;
                buffer.cursor.x = 0;
                buffer.cursor.y = (buffer.cursor.y + n).min(buffer.scroll_bottom);
            }
            0x46 => {
                // CPL - cursor previous line
                let n = params.first().copied().unwrap_or(1) as usize;
                buffer.cursor.x = 0;
                buffer.cursor.y = buffer.cursor.y.saturating_sub(n);
            }
            0x47 => {
                // HTS - tab set at cursor
                // Would track tab stops
            }
            0x4A => {
                // Erases in Display (from cursor to end)
                self.erase_display(params.first().copied().unwrap_or(0), buffer);
            }
            0x4B => {
                // Erases in Line (from cursor to end)
                self.erase_line(buffer);
            }
            0x4C => {
                // IL - insert lines
                let n = params.first().copied().unwrap_or(1) as usize;
                buffer.insert_lines(n);
            }
            0x4D => {
                // DL - delete lines
                let n = params.first().copied().unwrap_or(1) as usize;
                buffer.delete_lines(n);
            }
            0x58 | 0x60 => {
                // HPA - horizontal position absolute
                let x = params.first().and_then(|p| Some((*p - 1) as usize)).unwrap_or(0);
                buffer.cursor.x = x.min(buffer.width - 1);
            }
            0x63 => {
                // RIS - reset to initial state
                self.reset(buffer);
            }
            0x68 => {
                // SM - set mode
                // Would track modes
            }
            0x6C => {
                // HVP - horizontal vertical position
                let y = params.first().and_then(|p| Some((*p - 1) as usize)).unwrap_or(0);
                let x = params.get(1).and_then(|p| Some((*p - 1) as usize)).unwrap_or(0);
                buffer.set_cursor(x, y);
            }
            0x6C => {
                // Internal mode (same as HVP)
                let y = params.first().and_then(|p| Some((*p - 1) as usize)).unwrap_or(0);
                let x = params.get(1).and_then(|p| Some((*p - 1) as usize)).unwrap_or(0);
                buffer.set_cursor(x, y);
            }
            0x6E => {
                // MC - media copy
            }
            0x70 => {
                // Soft reset
                buffer.cursor.visible = true;
            }
            0x72 => {
                // DECSTBM - set top and bottom margins
                let top = params.first().and_then(|p| Some((*p - 1) as usize)).unwrap_or(0);
                let bottom = params.get(1).and_then(|p| Some(*p as usize)).unwrap_or(buffer.height);
                buffer.scroll_top = top;
                buffer.scroll_bottom = bottom.saturating_sub(1).min(buffer.height - 1);
            }
            0x73 => {
                // Save cursor position
                buffer.save_cursor();
            }
            0x75 => {
                // Restore cursor position
                buffer.restore_cursor();
            }
            _ => {}
        }
    }

    /// Execute SGR (Select Graphic Rendition)
    fn execute_sgr(&self, params: &[usize], buffer: &mut TerminalBuffer) {
        if params.is_empty() {
            buffer.bold = false;
            buffer.italic = false;
            buffer.underline = false;
            buffer.inverse = false;
            buffer.current_foreground = Color::Default;
            buffer.current_background = Color::Default;
            return;
        }

        let mut i = 0;
        while i < params.len() {
            match params[i] {
                0 => {
                    buffer.bold = false;
                    buffer.italic = false;
                    buffer.underline = false;
                    buffer.inverse = false;
                    buffer.current_foreground = Color::Default;
                    buffer.current_background = Color::Default;
                }
                1 => buffer.bold = true,
                3 => buffer.italic = true,
                4 => buffer.underline = true,
                7 => buffer.inverse = true,
                22 => buffer.bold = false,
                23 => buffer.italic = false,
                24 => buffer.underline = false,
                27 => buffer.inverse = false,
                30...37 => buffer.current_foreground = ansi_to_color(params[i] - 30),
                39 => buffer.current_foreground = Color::Default,
                40...47 => buffer.current_background = ansi_to_color(params[i] - 40),
                49 => buffer.current_background = Color::Default,
                90...97 => buffer.current_foreground = ansi_to_color(params[i] - 90 + 8),
                100...107 => buffer.current_background = ansi_to_color(params[i] - 100 + 8),
                _ => {}
            }
            i += 1;
        }
    }

    /// Erase display
    fn erase_display(&self, mode: usize, buffer: &mut TerminalBuffer) {
        match mode {
            0 => {
                // From cursor to end
                self.erase_line(buffer);
                for y in (buffer.cursor.y + 1)..buffer.height {
                    buffer.cells[y] = vec![super::terminal::Cell::default(); buffer.width];
                }
            }
            1 => {
                // From start to cursor
                for y in 0..buffer.cursor.y {
                    buffer.cells[y] = vec![super::terminal::Cell::default(); buffer.width];
                }
                self.erase_line(buffer);
            }
            2 | 3 => {
                // Entire screen
                buffer.clear_screen();
            }
            _ => {}
        }
    }

    /// Erase line
    fn erase_line(&self, buffer: &mut TerminalBuffer) {
        let y = buffer.cursor.y;
        for x in buffer.cursor.x..buffer.width {
            buffer.cells[y][x] = super::terminal::Cell::default();
        }
    }

    /// Reset terminal
    fn reset(&self, buffer: &mut TerminalBuffer) {
        buffer.clear_screen();
        buffer.cursor = super::terminal::Cursor::default();
        buffer.scroll_top = 0;
        buffer.scroll_bottom = buffer.height - 1;
        buffer.bold = false;
        buffer.italic = false;
        buffer.underline = false;
        buffer.inverse = false;
        buffer.current_foreground = Color::Default;
        buffer.current_background = Color::Default;
    }
}

impl Default for EscapeParser {
    fn default() -> Self {
        Self::new()
    }
}

/// Parse parameters from bytes
fn parse_parameters(params: &[u8]) -> Vec<usize> {
    let mut result = Vec::new();
    let mut current = 0usize;
    
    for &byte in params {
        if byte == b';' {
            result.push(current);
            current = 0;
        } else if byte >= b'0' && byte <= b'9' {
            current = current * 10 + (byte - b'0') as usize;
        }
    }
    result.push(current);
    
    result
}

/// Convert ANSI color code to Color
fn ansi_to_color(code: usize) -> Color {
    match code % 8 {
        0 => Color::Black,
        1 => Color::Red,
        2 => Color::Green,
        3 => Color::Yellow,
        4 => Color::Blue,
        5 => Color::Magenta,
        6 => Color::Cyan,
        7 => Color::White,
        _ => Color::Default,
    }
}
