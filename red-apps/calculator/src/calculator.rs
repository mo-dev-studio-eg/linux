//! Calculator
//! 
//! Calculator logic.

use std::collections::VecDeque;

/// Operation
#[derive(Debug, Clone, Copy)]
pub enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    Power,
    Root,
}

impl Operation {
    /// Apply operation
    pub fn apply(&self, a: f64, b: f64) -> f64 {
        match self {
            Self::Add => a + b,
            Self::Subtract => a - b,
            Self::Multiply => a * b,
            Self::Divide => {
                if b == 0.0 {
                    f64::NAN
                } else {
                    a / b
                }
            }
            Self::Modulo => a % b,
            Self::Power => a.powf(b),
            Self::Root => a.powf(1.0 / b),
        }
    }

    /// Get symbol
    pub fn symbol(&self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Subtract => "−",
            Self::Multiply => "×",
            Self::Divide => "÷",
            Self::Modulo => "mod",
            Self::Power => "^",
            Self::Root => "√",
        }
    }
}

/// Calculator function
#[derive(Debug, Clone)]
pub enum Function {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Sinh,
    Cosh,
    Tanh,
    Ln,
    Log,
    Sqrt,
    Cbrt,
    Abs,
    Floor,
    Ceil,
    Round,
    Exp,
}

impl Function {
    /// Apply function
    pub fn apply(&self, x: f64) -> f64 {
        match self {
            Self::Sin => x.to_radians().sin(),
            Self::Cos => x.to_radians().cos(),
            Self::Tan => x.to_radians().tan(),
            Self::Asin => x.asin().to_degrees(),
            Self::Acos => x.acos().to_degrees(),
            Self::Atan => x.atan().to_degrees(),
            Self::Sinh => x.sinh(),
            Self::Cosh => x.cosh(),
            Self::Tanh => x.tanh(),
            Self::Ln => x.ln(),
            Self::Log => x.log10(),
            Self::Sqrt => x.sqrt(),
            Self::Cbrt => x.cbrt(),
            Self::Abs => x.abs(),
            Self::Floor => x.floor(),
            Self::Ceil => x.ceil(),
            Self::Round => x.round(),
            Self::Exp => x.exp(),
        }
    }

    /// Get name
    pub fn name(&self) -> &'static str {
        match self {
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Tan => "tan",
            Self::Asin => "asin",
            Self::Acos => "acos",
            Self::Atan => "atan",
            Self::Sinh => "sinh",
            Self::Cosh => "cosh",
            Self::Tanh => "tanh",
            Self::Ln => "ln",
            Self::Log => "log",
            Self::Sqrt => "√",
            Self::Cbrt => "∛",
            Self::Abs => "abs",
            Self::Floor => "floor",
            Self::Ceil => "ceil",
            Self::Round => "round",
            Self::Exp => "exp",
        }
    }
}

/// Calculator mode
#[derive(Debug, Clone, Copy)]
pub enum CalculatorMode {
    Basic,
    Scientific,
    Programmer,
}

/// Calculator
pub struct Calculator {
    display: String,
    memory: f64,
    history: VecDeque<String>,
    mode: CalculatorMode,
    angle_mode: AngleMode,
    last_result: Option<f64>,
}

#[derive(Debug, Clone, Copy)]
pub enum AngleMode {
    Degrees,
    Radians,
}

impl Default for AngleMode {
    fn default() -> Self {
        Self::Degrees
    }
}

impl Calculator {
    /// Create a new calculator
    pub fn new() -> Self {
        Self {
            display: "0".to_string(),
            memory: 0.0,
            history: VecDeque::new(),
            mode: CalculatorMode::Basic,
            angle_mode: AngleMode::Degrees,
            last_result: None,
        }
    }

    /// Get display
    pub fn display(&self) -> &str {
        &self.display
    }

    /// Set display
    pub fn set_display(&mut self, value: &str) {
        self.display = value.to_string();
    }

    /// Input digit
    pub fn input_digit(&mut self, digit: u8) {
        if self.display == "0" {
            self.display = digit.to_string();
        } else {
            self.display.push(digit.to_char());
        }
    }

    /// Input decimal point
    pub fn input_decimal(&mut self) {
        if !self.display.contains('.') {
            self.display.push('.');
        }
    }

    /// Input operation
    pub fn input_operation(&mut self, op: Operation) -> Option<f64> {
        let value: f64 = self.display.parse().unwrap_or(0.0);
        
        if let Some(last) = self.last_result {
            let result = last;
            self.display = format!("{}", result);
            self.last_result = Some(result);
        }
        
        None
    }

    /// Calculate
    pub fn calculate(&mut self) -> Option<f64> {
        let value: f64 = self.display.parse().ok()?;
        
        if let Some(last) = self.last_result.take() {
            // Would apply pending operation here
            self.display = format!("{}", last);
            return Some(last);
        }
        
        Some(value)
    }

    /// Clear
    pub fn clear(&mut self) {
        self.display = "0".to_string();
    }

    /// Clear all
    pub fn clear_all(&mut self) {
        self.display = "0".to_string();
        self.memory = 0.0;
        self.last_result = None;
    }

    /// Backspace
    pub fn backspace(&mut self) {
        if self.display.len() > 1 {
            self.display.pop();
        } else {
            self.display = "0".to_string();
        }
    }

    /// Negate
    pub fn negate(&mut self) {
        if let Ok(value) = self.display.parse::<f64>() {
            self.display = format!("{}", -value);
        }
    }

    /// Memory add
    pub fn memory_add(&mut self) {
        if let Ok(value) = self.display.parse::<f64>() {
            self.memory += value;
        }
    }

    /// Memory subtract
    pub fn memory_subtract(&mut self) {
        if let Ok(value) = self.display.parse::<f64>() {
            self.memory -= value;
        }
    }

    /// Memory recall
    pub fn memory_recall(&mut self) {
        self.display = format!("{}", self.memory);
    }

    /// Memory clear
    pub fn memory_clear(&mut self) {
        self.memory = 0.0;
    }

    /// Memory store
    pub fn memory_store(&mut self) {
        if let Ok(value) = self.display.parse::<f64>() {
            self.memory = value;
        }
    }

    /// Apply function
    pub fn apply_function(&mut self, func: Function) {
        if let Ok(value) = self.display.parse::<f64>() {
            let result = func.apply(value);
            self.display = format!("{}", result);
            self.last_result = Some(result);
        }
    }

    /// Set angle mode
    pub fn set_angle_mode(&mut self, mode: AngleMode) {
        self.angle_mode = mode;
    }

    /// Get angle mode
    pub fn angle_mode(&self) -> AngleMode {
        self.angle_mode
    }

    /// Set mode
    pub fn set_mode(&mut self, mode: CalculatorMode) {
        self.mode = mode;
    }

    /// Get mode
    pub fn mode(&self) -> CalculatorMode {
        self.mode
    }

    /// Format number for display
    pub fn format_number(value: f64) -> String {
        if value.is_nan() {
            return "Error".to_string();
        }
        if value.is_infinite() {
            return "∞".to_string();
        }
        if value.fract() == 0.0 && value.abs() < 1e15 {
            return format!("{:.0}", value);
        }
        format!("{:.10}", value).trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

impl Default for Calculator {
    fn default() -> Self {
        Self::new()
    }
}
