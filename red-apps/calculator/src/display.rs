//! Calculator Display
//! 
//! Display modes and formatting for calculator.

use serde::{Deserialize, Serialize};

/// Display mode
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayMode {
    Dec,
    Hex,
    Oct,
    Bin,
}

impl Default for DisplayMode {
    fn default() -> Self {
        Self::Dec
    }
}

/// Number base
#[derive(Debug, Clone, Copy)]
pub enum NumberBase {
    Decimal,
    Hexadecimal,
    Octal,
    Binary,
}

impl NumberBase {
    /// Convert to string
    pub fn format(&self, value: i64) -> String {
        match self {
            Self::Decimal => format!("{}", value),
            Self::Hexadecimal => format!("{:X}", value),
            Self::Octal => format!("{:o}", value),
            Self::Binary => format!("{:b}", value),
        }
    }

    /// Parse from string
    pub fn parse(&self, s: &str) -> Option<i64> {
        match self {
            Self::Decimal => s.parse().ok(),
            Self::Hexadecimal => i64::from_str_radix(s, 16).ok(),
            Self::Octal => i64::from_str_radix(s, 8).ok(),
            Self::Binary => i64::from_str_radix(s, 2).ok(),
        }
    }
}

/// Calculator display
#[derive(Debug, Clone)]
pub struct CalculatorDisplay {
    expression: String,
    result: String,
    memory_indicator: bool,
    mode: DisplayMode,
}

impl CalculatorDisplay {
    /// Create a new display
    pub fn new() -> Self {
        Self {
            expression: String::new(),
            result: "0".to_string(),
            memory_indicator: false,
            mode: DisplayMode::Dec,
        }
    }

    /// Get expression
    pub fn expression(&self) -> &str {
        &self.expression
    }

    /// Get result
    pub fn result(&self) -> &str {
        &self.result
    }

    /// Set expression
    pub fn set_expression(&mut self, expr: impl Into<String>) {
        self.expression = expr.into();
    }

    /// Set result
    pub fn set_result(&mut self, result: impl Into<String>) {
        self.result = result.into();
    }

    /// Append to expression
    pub fn append_expression(&mut self, text: &str) {
        self.expression.push_str(text);
    }

    /// Clear expression
    pub fn clear_expression(&mut self) {
        self.expression.clear();
    }

    /// Check memory indicator
    pub fn has_memory(&self) -> bool {
        self.memory_indicator
    }

    /// Set memory indicator
    pub fn set_memory(&mut self, has_memory: bool) {
        self.memory_indicator = has_memory;
    }

    /// Get mode
    pub fn mode(&self) -> DisplayMode {
        self.mode
    }

    /// Set mode
    pub fn set_mode(&mut self, mode: DisplayMode) {
        self.mode = mode;
    }

    /// Format for mode
    pub fn format_for_mode(&self, value: f64) -> String {
        match self.mode {
            DisplayMode::Dec => format!("{:.10}", value).trim_end_matches('0').trim_end_matches('.').to_string(),
            DisplayMode::Hex => {
                let int_val = value as i64;
                format!("0x{:X}", int_val)
            }
            DisplayMode::Oct => {
                let int_val = value as i64;
                format!("0o{:o}", int_val)
            }
            DisplayMode::Bin => {
                let int_val = value as i64;
                format!("0b{:b}", int_val)
            }
        }
    }
}

impl Default for CalculatorDisplay {
    fn default() -> Self {
        Self::new()
    }
}

/// Button type for calculator UI
#[derive(Debug, Clone, Copy)]
pub enum ButtonType {
    Number(u8),
    Decimal,
    Operation(super::super::calculator::Operation),
    Function(&'static str),
    Clear,
    ClearEntry,
    Equals,
    Percent,
    Negate,
    MemoryRecall,
    MemoryAdd,
    MemorySubtract,
    MemoryStore,
    MemoryClear,
    LeftParen,
    RightParen,
}

impl ButtonType {
    /// Get label
    pub fn label(&self) -> &'static str {
        match self {
            Self::Number(n) => match n {
                0 => "0", 1 => "1", 2 => "2", 3 => "3", 4 => "4",
                5 => "5", 6 => "6", 7 => "7", 8 => "8", 9 => "9",
                _ => "?",
            },
            Self::Decimal => ".",
            Self::Operation(op) => op.symbol(),
            Self::Function(f) => f,
            Self::Clear => "AC",
            Self::ClearEntry => "CE",
            Self::Equals => "=",
            Self::Percent => "%",
            Self::Negate => "±",
            Self::MemoryRecall => "MR",
            Self::MemoryAdd => "M+",
            Self::MemorySubtract => "M-",
            Self::MemoryStore => "MS",
            Self::MemoryClear => "MC",
            Self::LeftParen => "(",
            Self::RightParen => ")",
        }
    }

    /// Get style class
    pub fn style_class(&self) -> &'static str {
        match self {
            Self::Number(_) | Self::Decimal => "number",
            Self::Operation(_) | Self::Function(_) => "operation",
            Self::Clear | Self::ClearEntry | Self::Negate | Self::Percent => "function",
            Self::Equals => "equals",
            Self::MemoryRecall | Self::MemoryAdd | Self::MemorySubtract | Self::MemoryStore | Self::MemoryClear => "memory",
            Self::LeftParen | Self::RightParen => "paren",
        }
    }
}
