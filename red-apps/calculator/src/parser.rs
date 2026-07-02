//! Calculator Parser
//! 
//! Expression parser for calculator.

use super::calculator::Operation;

/// Token type
#[derive(Debug, Clone)]
pub enum Token {
    Number(f64),
    Op(Operation),
    LParen,
    RParen,
    Function(String),
}

/// Calculator parser
pub struct CalculatorParser;

impl CalculatorParser {
    /// Parse and evaluate expression
    pub fn evaluate(expr: &str) -> Result<f64, String> {
        let tokens = Self::tokenize(expr)?;
        Self::parse(&tokens)
    }

    /// Tokenize expression
    pub fn tokenize(expr: &str) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        let mut chars = expr.chars().peekable();
        let mut number_buf = String::new();

        while let Some(&ch) = chars.peek() {
            match ch {
                '0'..='9' | '.' => {
                    number_buf.push(ch);
                    chars.next();
                    while let Some(&next) = chars.peek() {
                        if next.is_ascii_digit() || next == '.' {
                            number_buf.push(next);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    if let Ok(num) = number_buf.parse() {
                        tokens.push(Token::Number(num));
                    }
                    number_buf.clear();
                }
                '+' => { tokens.push(Token::Op(Operation::Add)); chars.next(); }
                '-' => { tokens.push(Token::Op(Operation::Subtract)); chars.next(); }
                '*' | '×' => { tokens.push(Token::Op(Operation::Multiply)); chars.next(); }
                '/' | '÷' => { tokens.push(Token::Op(Operation::Divide)); chars.next(); }
                '^' => { tokens.push(Token::Op(Operation::Power)); chars.next(); }
                '%' => { tokens.push(Token::Op(Operation::Modulo)); chars.next(); }
                '(' => { tokens.push(Token::LParen); chars.next(); }
                ')' => { tokens.push(Token::RParen); chars.next(); }
                ' ' | '\t' => { chars.next(); }
                _ => {
                    // Try to parse function name
                    let mut func_name = String::new();
                    while let Some(&c) = chars.peek() {
                        if c.is_alphabetic() {
                            func_name.push(c);
                            chars.next();
                        } else {
                            break;
                        }
                    }
                    if !func_name.is_empty() {
                        tokens.push(Token::Function(func_name));
                    } else {
                        chars.next();
                    }
                }
            }
        }

        Ok(tokens)
    }

    /// Parse tokens
    pub fn parse(tokens: &[Token]) -> Result<f64, String> {
        let mut pos = 0;
        Self::parse_expression(tokens, &mut pos)
    }

    fn parse_expression(tokens: &[Token], pos: &mut usize) -> Result<f64, String> {
        let mut result = Self::parse_term(tokens, pos)?;

        while *pos < tokens.len() {
            match &tokens[*pos] {
                Token::Op(Operation::Add) => {
                    *pos += 1;
                    result += Self::parse_term(tokens, pos)?;
                }
                Token::Op(Operation::Subtract) => {
                    *pos += 1;
                    result -= Self::parse_term(tokens, pos)?;
                }
                _ => break,
            }
        }

        Ok(result)
    }

    fn parse_term(tokens: &[Token], pos: &mut usize) -> Result<f64, String> {
        let mut result = Self::parse_factor(tokens, pos)?;

        while *pos < tokens.len() {
            match &tokens[*pos] {
                Token::Op(Operation::Multiply) => {
                    *pos += 1;
                    result *= Self::parse_factor(tokens, pos)?;
                }
                Token::Op(Operation::Divide) => {
                    *pos += 1;
                    let divisor = Self::parse_factor(tokens, pos)?;
                    if divisor == 0.0 {
                        return Err("Division by zero".to_string());
                    }
                    result /= divisor;
                }
                Token::Op(Operation::Modulo) => {
                    *pos += 1;
                    result %= Self::parse_factor(tokens, pos)?;
                }
                _ => break,
            }
        }

        Ok(result)
    }

    fn parse_factor(tokens: &[Token], pos: &mut usize) -> Result<f64, String> {
        if *pos >= tokens.len() {
            return Ok(0.0);
        }

        match &tokens[*pos] {
            Token::Number(n) => {
                *pos += 1;
                Ok(*n)
            }
            Token::LParen => {
                *pos += 1;
                let result = Self::parse_expression(tokens, pos)?;
                if *pos < tokens.len() && matches!(&tokens[*pos], Token::RParen) {
                    *pos += 1;
                }
                Ok(result)
            }
            Token::Op(Operation::Subtract) => {
                *pos += 1;
                Ok(-Self::parse_factor(tokens, pos)?)
            }
            Token::Function(name) => {
                *pos += 1;
                let arg = Self::parse_factor(tokens, pos)?;
                Ok(Self::apply_function(name, arg))
            }
            _ => {
                *pos += 1;
                Ok(0.0)
            }
        }
    }

    fn apply_function(name: &str, arg: f64) -> f64 {
        match name.to_lowercase().as_str() {
            "sin" => arg.to_radians().sin(),
            "cos" => arg.to_radians().cos(),
            "tan" => arg.to_radians().tan(),
            "sqrt" | "√" => arg.sqrt(),
            "abs" => arg.abs(),
            "floor" => arg.floor(),
            "ceil" => arg.ceil(),
            "round" => arg.round(),
            "ln" => arg.ln(),
            "log" => arg.log10(),
            "exp" => arg.exp(),
            "cbrt" => arg.cbrt(),
            _ => f64::NAN,
        }
    }
}
