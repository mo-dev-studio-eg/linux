//! Syntax Highlighting
//! 
//! Syntax highlighting for text editor.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Token type
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenType {
    Keyword,
    String,
    Number,
    Comment,
    Function,
    Variable,
    Type,
    Operator,
    Punctuation,
    Property,
    Constant,
    Tag,
    Attribute,
    Plain,
}

impl Default for TokenType {
    fn default() -> Self {
        Self::Plain
    }
}

/// Token
#[derive(Debug, Clone)]
pub struct Token {
    pub token_type: TokenType,
    pub text: String,
    pub start: usize,
    pub end: usize,
}

/// Syntax rule
#[derive(Debug, Clone)]
pub struct SyntaxRule {
    pub pattern: String,
    pub token_type: TokenType,
}

/// Language definition
#[derive(Debug, Clone)]
pub struct Language {
    pub name: String,
    pub extensions: Vec<String>,
    pub keywords: Vec<String>,
    pub types: Vec<String>,
    pub functions: Vec<String>,
    pub rules: Vec<SyntaxRule>,
}

impl Language {
    /// Create Rust language
    pub fn rust() -> Self {
        Self {
            name: "Rust".to_string(),
            extensions: vec!["rs".to_string()],
            keywords: vec![
                "as", "async", "await", "break", "const", "continue", "crate", "dyn",
                "else", "enum", "extern", "false", "fn", "for", "if", "impl", "in",
                "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
                "self", "Self", "static", "struct", "super", "trait", "true", "type",
                "unsafe", "use", "where", "while",
            ],
            types: vec![
                "i8", "i16", "i32", "i64", "i128", "isize",
                "u8", "u16", "u32", "u64", "u128", "usize",
                "f32", "f64", "bool", "char", "str", "String", "Vec", "Option", "Result",
                "Box", "Rc", "Arc", "Cell", "RefCell", "HashMap", "HashSet",
            ],
            functions: vec![
                "println", "print", "format", "panic", "assert", "assert_eq", "assert_ne",
                "vec", "map", "filter", "fold", "collect", "into_iter", "iter", "iter_mut",
                "new", "default", "clone", "drop", "size_of", "memcpy", "memset",
            ],
            rules: vec![
                SyntaxRule { pattern: r#"//.*"#.to_string(), token_type: TokenType::Comment },
                SyntaxRule { pattern: r#"".*?"|"[^"]*""#.to_string(), token_type: TokenType::String },
                SyntaxRule { pattern: r#"'[^']*'"#.to_string(), token_type: TokenType::String },
                SyntaxRule { pattern: r#"\b\d+\.?\d*\b"#.to_string(), token_type: TokenType::Number },
            ],
        }
    }

    /// Create JavaScript language
    pub fn javascript() -> Self {
        Self {
            name: "JavaScript".to_string(),
            extensions: vec!["js".to_string(), "ts".to_string(), "jsx".to_string(), "tsx".to_string()],
            keywords: vec![
                "async", "await", "break", "case", "catch", "class", "const", "continue",
                "debugger", "default", "delete", "do", "else", "export", "extends", "false",
                "finally", "for", "function", "if", "import", "in", "instanceof", "let",
                "new", "null", "return", "static", "super", "switch", "this", "throw",
                "true", "try", "typeof", "undefined", "var", "void", "while", "with", "yield",
            ],
            types: vec![
                "Array", "Boolean", "Date", "Error", "Function", "JSON", "Map", "Math",
                "Number", "Object", "Promise", "Proxy", "RegExp", "Set", "String", "Symbol",
            ],
            functions: vec![
                "console.log", "console.error", "console.warn", "console.info",
                "setTimeout", "setInterval", "clearTimeout", "clearInterval",
                "fetch", "require", "module.exports", "exports",
            ],
            rules: vec![
                SyntaxRule { pattern: r#"//.*"#.to_string(), token_type: TokenType::Comment },
                SyntaxRule { pattern: r#"//.*"#.to_string(), token_type: TokenType::Comment },
                SyntaxRule { pattern: r#""[^"]*"|'[^']*'|`[^`]*`"#.to_string(), token_type: TokenType::String },
                SyntaxRule { pattern: r#"\b\d+\.?\d*\b"#.to_string(), token_type: TokenType::Number },
                SyntaxRule { pattern: r#"#[a-zA-Z_]\w*"#.to_string(), token_type: TokenType::Property },
            ],
        }
    }

    /// Create Python language
    pub fn python() -> Self {
        Self {
            name: "Python".to_string(),
            extensions: vec!["py".to_string(), "pyw".to_string()],
            keywords: vec![
                "False", "None", "True", "and", "as", "assert", "async", "await",
                "break", "class", "continue", "def", "del", "elif", "else", "except",
                "finally", "for", "from", "global", "if", "import", "in", "is",
                "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try",
                "while", "with", "yield",
            ],
            types: vec![
                "int", "float", "str", "bool", "list", "dict", "tuple", "set",
                "bytes", "bytearray", "frozenset", "range", "type", "object",
            ],
            functions: vec![
                "print", "len", "range", "str", "int", "float", "list", "dict",
                "set", "tuple", "open", "input", "type", "isinstance", "hasattr",
                "getattr", "setattr", "super", "self",
            ],
            rules: vec![
                SyntaxRule { pattern: r#"#.*"#.to_string(), token_type: TokenType::Comment },
                SyntaxRule { pattern: r#""[^"]*"|'[^']*'"""#.to_string(), token_type: TokenType::String },
                SyntaxRule { pattern: r#"f".*?"|f'.*?'"#.to_string(), token_type: TokenType::String },
                SyntaxRule { pattern: r#"r".*?"|r'.*?'"#.to_string(), token_type: TokenType::String },
                SyntaxRule { pattern: r#"\b\d+\.?\d*\b"#.to_string(), token_type: TokenType::Number },
            ],
        }
    }

    /// Create TOML language
    pub fn toml() -> Self {
        Self {
            name: "TOML".to_string(),
            extensions: vec!["toml".to_string()],
            keywords: vec![],
            types: vec![],
            functions: vec![],
            rules: vec![
                SyntaxRule { pattern: r#"#.*"#.to_string(), token_type: TokenType::Comment },
                SyntaxRule { pattern: r#""[^"]*""#.to_string(), token_type: TokenType::String },
                SyntaxRule { pattern: r#"\[\w+\]"#.to_string(), token_type: TokenType::Type },
                SyntaxRule { pattern: r#"^\w+\s*="#.to_string(), token_type: TokenType::Property },
            ],
        }
    }

    /// Create Markdown language
    pub fn markdown() -> Self {
        Self {
            name: "Markdown".to_string(),
            extensions: vec!["md".to_string(), "markdown".to_string()],
            keywords: vec![],
            types: vec![],
            functions: vec![],
            rules: vec![
                SyntaxRule { pattern: r#"```[\s\S]*?```"#.to_string(), token_type: TokenType::Comment },
                SyntaxRule { pattern: r#"`[^`]+`"#.to_string(), token_type: TokenType::String },
                SyntaxRule { pattern: r#"^#+\s.*$"#.to_string(), token_type: TokenType::Keyword },
                SyntaxRule { pattern: r#"\*\*[^*]+\*\*"#.to_string(), token_type: TokenType::Constant },
                SyntaxRule { pattern: r#"\[[^\]]+\]\([^)]+\)"#.to_string(), token_type: TokenType::Function },
            ],
        }
    }
}

/// Syntax theme
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyntaxTheme {
    pub name: String,
    pub foreground: String,
    pub background: String,
    pub line_number: String,
    pub keyword: String,
    pub string: String,
    pub number: String,
    pub comment: String,
    pub function: String,
    pub variable: String,
    pub type_name: String,
    pub operator: String,
    pub punctuation: String,
    pub property: String,
    pub constant: String,
    pub tag: String,
    pub attribute: String,
}

impl SyntaxTheme {
    /// Default light theme
    pub fn light() -> Self {
        Self {
            name: "Light".to_string(),
            foreground: "#000000".to_string(),
            background: "#FFFFFF".to_string(),
            line_number: "#999999".to_string(),
            keyword: "#0000FF".to_string(),
            string: "#008000".to_string(),
            number: "#098658".to_string(),
            comment: "#008000".to_string(),
            function: "#795E26".to_string(),
            variable: "#001080".to_string(),
            type_name: "#267F99".to_string(),
            operator: "#000000".to_string(),
            punctuation: "#000000".to_string(),
            property: "#001080".to_string(),
            constant: "#0000FF".to_string(),
            tag: "#800000".to_string(),
            attribute: "#FF0000".to_string(),
        }
    }

    /// Default dark theme
    pub fn dark() -> Self {
        Self {
            name: "Dark".to_string(),
            foreground: "#D4D4D4".to_string(),
            background: "#1E1E1E".to_string(),
            line_number: "#858585".to_string(),
            keyword: "#569CD6".to_string(),
            string: "#CE9178".to_string(),
            number: "#B5CEA8".to_string(),
            comment: "#6A9955".to_string(),
            function: "#DCDCAA".to_string(),
            variable: "#9CDCFE".to_string(),
            type_name: "#4EC9B0".to_string(),
            operator: "#D4D4D4".to_string(),
            punctuation: "#D4D4D4".to_string(),
            property: "#9CDCFE".to_string(),
            constant: "#4FC1FF".to_string(),
            tag: "#569CD6".to_string(),
            attribute: "#9CDCFE".to_string(),
        }
    }

    /// Get color for token type
    pub fn color_for(&self, token_type: &TokenType) -> &str {
        match token_type {
            TokenType::Keyword => &self.keyword,
            TokenType::String => &self.string,
            TokenType::Number => &self.number,
            TokenType::Comment => &self.comment,
            TokenType::Function => &self.function,
            TokenType::Variable => &self.variable,
            TokenType::Type => &self.type_name,
            TokenType::Operator => &self.operator,
            TokenType::Punctuation => &self.punctuation,
            TokenType::Property => &self.property,
            TokenType::Constant => &self.constant,
            TokenType::Tag => &self.tag,
            TokenType::Attribute => &self.attribute,
            TokenType::Plain => &self.foreground,
        }
    }
}

/// Syntax highlighter
pub struct SyntaxHighlighter {
    languages: HashMap<String, Language>,
    current_language: Option<Language>,
    theme: SyntaxTheme,
}

impl SyntaxHighlighter {
    /// Create a new highlighter
    pub fn new() -> Self {
        let mut languages = HashMap::new();
        
        let rust = Language::rust();
        languages.insert("rust".to_string(), rust);
        
        let js = Language::javascript();
        languages.insert("javascript".to_string(), js);
        
        let python = Language::python();
        languages.insert("python".to_string(), python);
        
        let toml = Language::toml();
        languages.insert("toml".to_string(), toml);
        
        let markdown = Language::markdown();
        languages.insert("markdown".to_string(), markdown);
        
        Self {
            languages,
            current_language: None,
            theme: SyntaxTheme::dark(),
        }
    }

    /// Set language by extension
    pub fn set_language_by_extension(&mut self, ext: &str) {
        for (name, lang) in &self.languages {
            if lang.extensions.contains(&ext.to_string()) {
                self.current_language = Some(lang.clone());
                return;
            }
        }
        self.current_language = None;
    }

    /// Set language by name
    pub fn set_language(&mut self, name: &str) {
        self.current_language = self.languages.get(name).cloned();
    }

    /// Set theme
    pub fn set_theme(&mut self, theme: SyntaxTheme) {
        self.theme = theme;
    }

    /// Get theme
    pub fn theme(&self) -> &SyntaxTheme {
        &self.theme
    }

    /// Get current language
    pub fn current_language(&self) -> Option<&Language> {
        self.current_language.as_ref()
    }

    /// Highlight line (simplified)
    pub fn highlight_line(&self, line: &str) -> Vec<(TokenType, &str)> {
        let mut tokens = Vec::new();
        
        if let Some(lang) = &self.current_language {
            // Simple keyword highlighting
            let mut remaining = line;
            
            for keyword in &lang.keywords {
                if remaining.contains(keyword) {
                    tokens.push((TokenType::Keyword, keyword));
                }
            }
            
            for kw in &lang.keywords {
                let pattern = format!("\\b{}\\b", kw);
                if let Ok(re) = regex_lite::Regex::new(&pattern) {
                    for m in re.find_iter(line) {
                        tokens.push((TokenType::Keyword, m.as_str()));
                    }
                }
            }
            
            for rule in &lang.rules {
                if let Ok(re) = regex_lite::Regex::new(&rule.pattern) {
                    for m in re.find_iter(line) {
                        tokens.push((rule.token_type.clone(), m.as_str()));
                    }
                }
            }
        }
        
        if tokens.is_empty() {
            tokens.push((TokenType::Plain, line));
        }
        
        tokens
    }
}

impl Default for SyntaxHighlighter {
    fn default() -> Self {
        Self::new()
    }
}
