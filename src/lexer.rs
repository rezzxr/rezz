#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Keywords
    Let,
    Var,
    Fn,
    Struct,
    Import,
    If,
    Elif,
    Else,
    While,
    For,
    In,
    Loop,
    As,
    Bench,
    State,
    Goto,
    Break,
    Continue,
    Return,
    Try,
    Catch,
    Spawn,
    Extern,
    Asm,
    UnsafeCpp,
    And,
    Or,
    Not,
    True,
    False,
    Uncapped,

    // Literals & Identifiers
    Ident(String),
    Int(i64),
    Float(f64),
    Str(String),
    Attr(String),

    // Operators & Punctuation
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    PlusEq,
    MinusEq,
    StarEq,
    SlashEq,
    Eq,
    EqEq,
    NotEq,
    Lt,
    Gt,
    LtEq,
    GtEq,
    Arrow,       // ->
    Dot,         // .
    DotDot,      // ..
    Comma,       // ,
    Colon,       // :
    QuestionQ,   // ??
    LParen,      // (
    RParen,      // )
    LBracket,    // [
    RBracket,    // ]
    LBrace,      // {
    RBrace,      // }

    // Layout
    Newline,
    Indent,
    Dedent,
    Eof,
}

#[derive(Debug, Clone)]
pub struct Token {
    pub kind: TokenKind,
    pub line: usize,
    pub col: usize,
}

pub struct Lexer {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    col: usize,
    indent_stack: Vec<usize>,
    pending_tokens: Vec<Token>,
    at_line_start: bool,
}

impl Lexer {
    pub fn new(source: &str) -> Self {
        Self {
            chars: source.chars().collect(),
            pos: 0,
            line: 1,
            col: 1,
            indent_stack: vec![0],
            pending_tokens: Vec::new(),
            at_line_start: true,
        }
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, String> {
        let mut tokens = Vec::new();
        loop {
            let tok = self.next_token()?;
            let is_eof = tok.kind == TokenKind::Eof;
            tokens.push(tok);
            if is_eof {
                break;
            }
        }
        Ok(tokens)
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn peek_next(&self) -> Option<char> {
        self.chars.get(self.pos + 1).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.chars.get(self.pos).copied()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
            self.col = 1;
        } else {
            self.col += 1;
        }
        Some(ch)
    }

    fn next_token(&mut self) -> Result<Token, String> {
        if !self.pending_tokens.is_empty() {
            return Ok(self.pending_tokens.remove(0));
        }

        if self.at_line_start {
            self.handle_indentation()?;
            if !self.pending_tokens.is_empty() {
                return Ok(self.pending_tokens.remove(0));
            }
        }

        while let Some(ch) = self.peek() {
            if ch == ' ' || ch == '\t' || ch == '\r' {
                self.advance();
            } else if ch == '#' {
                while let Some(c) = self.peek() {
                    if c == '\n' {
                        break;
                    }
                    self.advance();
                }
            } else {
                break;
            }
        }

        let line = self.line;
        let col = self.col;

        let Some(ch) = self.peek() else {
            while self.indent_stack.len() > 1 {
                self.indent_stack.pop();
                self.pending_tokens.push(Token {
                    kind: TokenKind::Dedent,
                    line,
                    col,
                });
            }
            if !self.pending_tokens.is_empty() {
                self.pending_tokens.push(Token {
                    kind: TokenKind::Eof,
                    line,
                    col,
                });
                return Ok(self.pending_tokens.remove(0));
            }
            return Ok(Token {
                kind: TokenKind::Eof,
                line,
                col,
            });
        };

        if ch == '\n' {
            self.advance();
            self.at_line_start = true;
            return Ok(Token {
                kind: TokenKind::Newline,
                line,
                col,
            });
        }

        if ch == '@' {
            self.advance();
            let name = self.read_ident();
            return Ok(Token {
                kind: TokenKind::Attr(name),
                line,
                col,
            });
        }

        if ch == '"' {
            return self.read_string(line, col);
        }

        if ch.is_ascii_digit() {
            return self.read_number(line, col);
        }

        if ch.is_alphabetic() || ch == '_' {
            let ident = self.read_ident();
            let kind = match ident.as_str() {
                "let" => TokenKind::Let,
                "var" => TokenKind::Var,
                "fn" => TokenKind::Fn,
                "struct" => TokenKind::Struct,
                "import" => TokenKind::Import,
                "if" => TokenKind::If,
                "elif" => TokenKind::Elif,
                "else" => TokenKind::Else,
                "while" => TokenKind::While,
                "for" => TokenKind::For,
                "in" => TokenKind::In,
                "loop" => TokenKind::Loop,
                "as" => TokenKind::As,
                "bench" => TokenKind::Bench,
                "state" => TokenKind::State,
                "goto" => TokenKind::Goto,
                "break" => TokenKind::Break,
                "continue" => TokenKind::Continue,
                "return" => TokenKind::Return,
                "try" => TokenKind::Try,
                "catch" => TokenKind::Catch,
                "spawn" => TokenKind::Spawn,
                "extern" => TokenKind::Extern,
                "asm" => TokenKind::Asm,
                "unsafe_cpp" => TokenKind::UnsafeCpp,
                "and" => TokenKind::And,
                "or" => TokenKind::Or,
                "not" => TokenKind::Not,
                "true" => TokenKind::True,
                "false" => TokenKind::False,
                "uncapped" => TokenKind::Uncapped,
                _ => TokenKind::Ident(ident),
            };
            return Ok(Token { kind, line, col });
        }

        self.advance();
        let kind = match ch {
            '+' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::PlusEq
                } else {
                    TokenKind::Plus
                }
            }
            '-' => {
                if self.peek() == Some('>') {
                    self.advance();
                    TokenKind::Arrow
                } else if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::MinusEq
                } else {
                    TokenKind::Minus
                }
            }
            '*' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::StarEq
                } else {
                    TokenKind::Star
                }
            }
            '/' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::SlashEq
                } else {
                    TokenKind::Slash
                }
            }
            '%' => TokenKind::Percent,
            '=' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::EqEq
                } else {
                    TokenKind::Eq
                }
            }
            '!' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::NotEq
                } else {
                    return Err(format!("[{}:{}] Unexpected character '!'", line, col));
                }
            }
            '<' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::LtEq
                } else {
                    TokenKind::Lt
                }
            }
            '>' => {
                if self.peek() == Some('=') {
                    self.advance();
                    TokenKind::GtEq
                } else {
                    TokenKind::Gt
                }
            }
            '.' => {
                if self.peek() == Some('.') {
                    self.advance();
                    TokenKind::DotDot
                } else {
                    TokenKind::Dot
                }
            }
            '?' => {
                if self.peek() == Some('?') {
                    self.advance();
                    TokenKind::QuestionQ
                } else {
                    return Err(format!("[{}:{}] Unexpected character '?'", line, col));
                }
            }
            ',' => TokenKind::Comma,
            ':' => TokenKind::Colon,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            '[' => TokenKind::LBracket,
            ']' => TokenKind::RBracket,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            _ => return Err(format!("[{}:{}] Unknown character '{}'", line, col, ch)),
        };

        Ok(Token { kind, line, col })
    }

    fn handle_indentation(&mut self) -> Result<(), String> {
        loop {
            let mut spaces = 0;
            while let Some(ch) = self.peek() {
                if ch == ' ' {
                    spaces += 1;
                    self.advance();
                } else if ch == '\t' {
                    spaces += 4;
                    self.advance();
                } else {
                    break;
                }
            }

            if self.peek() == Some('#') {
                while let Some(c) = self.peek() {
                    if c == '\n' {
                        break;
                    }
                    self.advance();
                }
            }
            if self.peek() == Some('\r') {
                self.advance();
            }
            if self.peek() == Some('\n') {
                self.advance();
                continue;
            }
            if self.peek().is_none() {
                self.at_line_start = false;
                return Ok(());
            }
            self.at_line_start = false;
            let current = *self.indent_stack.last().unwrap_or(&0);
            if spaces > current {
                self.indent_stack.push(spaces);
                self.pending_tokens.push(Token {
                    kind: TokenKind::Indent,
                    line: self.line,
                    col: 1,
                });
            } else if spaces < current {
                while let Some(&top) = self.indent_stack.last() {
                    if top > spaces {
                        self.indent_stack.pop();
                        self.pending_tokens.push(Token {
                            kind: TokenKind::Dedent,
                            line: self.line,
                            col: 1,
                        });
                    } else {
                        break;
                    }
                }
                if *self.indent_stack.last().unwrap_or(&0) != spaces {
                    return Err(format!(
                        "[line {}] Indentation error: inconsistent indent level ({} spaces)",
                        self.line, spaces
                    ));
                }
            }
            return Ok(());
        }
    }

    fn read_ident(&mut self) -> String {
        let mut s = String::new();
        while let Some(ch) = self.peek() {
            if ch.is_alphanumeric() || ch == '_' {
                s.push(ch);
                self.advance();
            } else {
                break;
            }
        }
        s
    }

    fn read_string(&mut self, line: usize, col: usize) -> Result<Token, String> {
        self.advance(); // consume opening "
        let mut s = String::new();
        while let Some(ch) = self.peek() {
            if ch == '"' {
                self.advance();
                return Ok(Token {
                    kind: TokenKind::Str(s),
                    line,
                    col,
                });
            }
            if ch == '\\' {
                self.advance();
                if let Some(esc) = self.peek() {
                    self.advance();
                    match esc {
                        'n' => s.push('\n'),
                        't' => s.push('\t'),
                        'r' => s.push('\r'),
                        '"' => s.push('"'),
                        '\\' => s.push('\\'),
                        other => s.push(other),
                    }
                }
            } else {
                s.push(ch);
                self.advance();
            }
        }
        Err(format!("[{}:{}] Unterminated string literal", line, col))
    }

    fn read_number(&mut self, line: usize, col: usize) -> Result<Token, String> {
        if self.peek() == Some('0') && matches!(self.peek_next(), Some('x') | Some('X')) {
            self.advance();
            self.advance();
            let mut hex = String::new();
            while let Some(ch) = self.peek() {
                if ch.is_ascii_hexdigit() || ch == '_' {
                    if ch != '_' {
                        hex.push(ch);
                    }
                    self.advance();
                } else {
                    break;
                }
            }
            let val = i64::from_str_radix(&hex, 16)
                .map_err(|_| format!("[{}:{}] Invalid hex literal 0x{}", line, col, hex))?;
            return Ok(Token {
                kind: TokenKind::Int(val),
                line,
                col,
            });
        }
        let mut num = String::new();
        let mut is_float = false;
        while let Some(ch) = self.peek() {
            if ch.is_ascii_digit() {
                num.push(ch);
                self.advance();
            } else if ch == '.' && self.peek_next().map_or(false, |c| c.is_ascii_digit()) && !is_float {
                is_float = true;
                num.push(ch);
                self.advance();
            } else if ch == '_' {
                self.advance();
            } else {
                break;
            }
        }
        if is_float {
            let val: f64 = num
                .parse()
                .map_err(|_| format!("[{}:{}] Invalid float literal {}", line, col, num))?;
            Ok(Token {
                kind: TokenKind::Float(val),
                line,
                col,
            })
        } else {
            let val: i64 = num
                .parse()
                .map_err(|_| format!("[{}:{}] Invalid integer literal {}", line, col, num))?;
            Ok(Token {
                kind: TokenKind::Int(val),
                line,
                col,
            })
        }
    }
}