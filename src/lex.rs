use std::fmt;
use std::{collections::HashMap, usize};

#[derive(Debug, Clone, Copy)]
pub enum TokenType {
    // Single-character tokens.
    LEFTPAREN,
    RIGHTPAREN,
    LEFTBRACE,
    RIGHTBRACE,
    COMMA,
    DOT,
    MINUS,
    PLUS,
    SEMICOLON,
    SLASH,
    STAR,

    // One or two character tokens.
    BANG,
    BANGEQUAL,
    EQUAL,
    EQUALEQUAL,
    GREATER,
    GREATEREQUAL,
    LESS,
    LESSEQUAL,

    // Literals.
    IDENTIFIER,
    STRING,
    NUMBER,

    // Keywords.
    AND,
    CLASS,
    ELSE,
    FALSE,
    FUN,
    FOR,
    IF,
    NIL,
    OR,
    PRINT,
    RETURN,
    SUPER,
    THIS,
    TRUE,
    VAR,
    WHILE,

    EOF,
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            TokenType::LEFTPAREN => "LEFT_PAREN",
            TokenType::RIGHTPAREN => "RIGHT_PAREN",
            TokenType::LEFTBRACE => "LEFT_BRACE",
            TokenType::RIGHTBRACE => "RIGHT_BRACE",
            TokenType::COMMA => "COMMA",
            TokenType::DOT => "DOT",
            TokenType::MINUS => "MINUS",
            TokenType::PLUS => "PLUS",
            TokenType::SEMICOLON => "SEMICOLON",
            TokenType::SLASH => "SLASH",
            TokenType::STAR => "STAR",

            TokenType::BANG => "BANG",
            TokenType::BANGEQUAL => "BANG_EQUAL",
            TokenType::EQUAL => "EQUAL",
            TokenType::EQUALEQUAL => "EQUAL_EQUAL",
            TokenType::GREATER => "GREATER",
            TokenType::GREATEREQUAL => "GREATER_EQUAL",
            TokenType::LESS => "LESS",
            TokenType::LESSEQUAL => "LESS_EQUAL",

            TokenType::IDENTIFIER => "IDENTIFIER",
            TokenType::STRING => "STRING",
            TokenType::NUMBER => "NUMBER",

            TokenType::AND => "AND",
            TokenType::CLASS => "CLASS",
            TokenType::ELSE => "ELSE",
            TokenType::FALSE => "FALSE",
            TokenType::FUN => "FUN",
            TokenType::FOR => "FOR",
            TokenType::IF => "IF",
            TokenType::NIL => "NIL",
            TokenType::OR => "OR",
            TokenType::PRINT => "PRINT",
            TokenType::RETURN => "RETURN",
            TokenType::SUPER => "SUPER",
            TokenType::THIS => "THIS",
            TokenType::TRUE => "TRUE",
            TokenType::VAR => "VAR",
            TokenType::WHILE => "WHILE",

            TokenType::EOF => "EOF",
        };
        write!(f, "{text}")
    }
}

#[derive(Debug)]
pub enum Literal {
    Number(f64),
    String(String),
    Bool(bool),
    Nil,
}

impl fmt::Display for Literal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Literal::Number(n) => {
                if n.fract() == 0.0 {
                    write!(f, "{}.0", *n as i64)
                } else {
                    write!(f, "{n}")
                }
            }
            Literal::String(s) => write!(f, "{s}"),
            Literal::Bool(b) => write!(f, "{b}"),
            Literal::Nil => write!(f, "null"),
        }
    }
}

#[derive(Debug)]
pub struct Token {
    token_type: TokenType,
    lexeme: String,
    literal: Literal,
    line: i32,
}

impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {} {}", self.token_type, self.lexeme, self.literal)
    }
}

impl Token {
    pub fn new(token_type: TokenType, lexeme: String, literal: Literal, line: i32) -> Self {
        Token {
            token_type,
            lexeme,
            literal,
            line,
        }
    }
}

#[derive(Debug)]
pub struct Lexer {
    source: Vec<char>,
    tokens: Vec<Token>,
    start: usize,
    current: usize,
    line: i32,
    had_error: bool,
}

use once_cell::sync::Lazy;

static KEYWORDS: Lazy<HashMap<&'static str, TokenType>> = Lazy::new(|| {
    let mut map = HashMap::new();
    map.insert("and", TokenType::AND);
    map.insert("class", TokenType::CLASS);
    map.insert("else", TokenType::ELSE);
    map.insert("false", TokenType::FALSE);
    map.insert("for", TokenType::FOR);
    map.insert("fun", TokenType::FUN);
    map.insert("if", TokenType::IF);
    map.insert("nil", TokenType::NIL);
    map.insert("or", TokenType::OR);
    map.insert("print", TokenType::PRINT);
    map.insert("return", TokenType::RETURN);
    map.insert("super", TokenType::SUPER);
    map.insert("this", TokenType::THIS);
    map.insert("true", TokenType::TRUE);
    map.insert("var", TokenType::VAR);
    map.insert("while", TokenType::WHILE);
    map
});

impl Lexer {
    pub fn new(source: String) -> Self {
        Lexer {
            source: source.chars().collect(),
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
            had_error: false,
        }
    }

    fn is_at_end(self: &Self) -> bool {
        self.current >= self.source.len()
    }

    fn next(&mut self) -> char {
        let c = self.source[self.current];
        self.current += 1;
        c
    }

    pub fn had_error(&self) -> bool {
        self.had_error
    }

    fn error(&mut self, line: i32, message: String) {
        eprintln!("[line {}] Error: {}", line, message);
        self.had_error = true;
    }

    fn scan_token(&mut self) {
        let c = self.next();
        match c {
            '(' => self.add_token(TokenType::LEFTPAREN, Literal::Nil),
            ')' => self.add_token(TokenType::RIGHTPAREN, Literal::Nil),
            '{' => self.add_token(TokenType::LEFTBRACE, Literal::Nil),
            '}' => self.add_token(TokenType::RIGHTBRACE, Literal::Nil),
            ',' => self.add_token(TokenType::COMMA, Literal::Nil),
            '.' => self.add_token(TokenType::DOT, Literal::Nil),
            '-' => self.add_token(TokenType::MINUS, Literal::Nil),
            '+' => self.add_token(TokenType::PLUS, Literal::Nil),
            ';' => self.add_token(TokenType::SEMICOLON, Literal::Nil),
            '*' => self.add_token(TokenType::STAR, Literal::Nil),
            '!' => {
                if self.match_next('=') {
                    self.add_token(TokenType::BANGEQUAL, Literal::Nil);
                } else {
                    self.add_token(TokenType::BANG, Literal::Nil);
                }
            }
            '=' => {
                if self.match_next('=') {
                    self.add_token(TokenType::EQUALEQUAL, Literal::Nil);
                } else {
                    self.add_token(TokenType::EQUAL, Literal::Nil);
                }
            }
            '<' => {
                if self.match_next('=') {
                    self.add_token(TokenType::LESSEQUAL, Literal::Nil);
                } else {
                    self.add_token(TokenType::LESS, Literal::Nil);
                }
            }
            '>' => {
                if self.match_next('=') {
                    self.add_token(TokenType::GREATEREQUAL, Literal::Nil);
                } else {
                    self.add_token(TokenType::GREATER, Literal::Nil);
                }
            }
            '/' => {
                if self.match_next('/') {
                    while self.peek() != '\n' && !self.is_at_end() {
                        self.next();
                    }
                } else {
                    self.add_token(TokenType::SLASH, Literal::Nil);
                }
            }
            ' ' => return,
            '\r' => return,
            '\t' => return,
            '\n' => self.line += 1,
            '"' => self.add_string_literal(),
            _ => {
                if self.is_digit(c) {
                    self.add_number_token();
                    return;
                }
                if self.is_alpha(c) {
                    self.add_identifier_token();
                    return;
                }

                dbg!(self.is_alpha(c));

                self.error(self.line, format!("Unexpected character: {}", c));
            }
        }
    }

    fn add_identifier_token(&mut self) {
        while self.is_alphanumeric(self.peek()) {
            self.next();
        }

        let text: String = self.source[self.start..self.current].iter().collect();
        if let Some(token_type) = KEYWORDS.get(&text.as_str()) {
            self.add_token(*token_type, Literal::Nil);
        } else {
            self.add_token(TokenType::IDENTIFIER, Literal::Nil);
        }
    }

    fn is_alphanumeric(self: &Self, c: char) -> bool {
        self.is_digit(c) || self.is_alpha(c)
    }

    fn is_alpha(self: &Self, c: char) -> bool {
        (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_'
    }

    fn is_digit(self: &Self, c: char) -> bool {
        c >= '0' && c <= '9'
    }

    fn add_number_token(&mut self) {
        while self.is_digit(self.peek()) {
            self.next();
        }
        if self.peek() == '.' && self.is_digit(self.peek_next()) {
            self.next();
            while self.is_digit(self.peek()) {
                self.next();
            }
        }

        let val: String = self.source[self.start..self.current].iter().collect();
        let val_f64 = match val.parse::<f64>() {
            Ok(number) => number,
            Err(e) => {
                self.error(self.line, format!("Not a number {}", e));
                return;
            }
        };
        self.add_token(TokenType::NUMBER, Literal::Number(val_f64));
    }

    fn peek_next(self: &Self) -> char {
        if self.current + 1 >= self.source.len() {
            return '\0';
        }
        self.source[self.current + 1]
    }

    fn add_string_literal(&mut self) {
        while self.peek() != '"' && !self.is_at_end() {
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.next();
        }
        if self.is_at_end() {
            self.error(self.line, "Unterminated string.".to_string());
            return;
        }

        self.next();

        let val: String = self.source[self.start + 1..self.current - 1]
            .iter()
            .collect();
        self.add_token(TokenType::STRING, Literal::String(val));
    }

    fn peek(self: &Self) -> char {
        if self.is_at_end() {
            '\0'
        } else {
            self.source[self.current]
        }
    }

    fn match_next(&mut self, expected: char) -> bool {
        if self.is_at_end() {
            return false;
        }
        if self.source[self.current] != expected {
            return false;
        }

        self.current += 1;
        true
    }

    fn add_token(&mut self, t: TokenType, value: Literal) {
        let text: String = self.source[self.start..self.current].iter().collect();
        self.tokens.push(Token {
            token_type: t,
            lexeme: text,
            literal: value,
            line: self.line,
        });
    }

    pub fn scan(&mut self) -> &Vec<Token> {
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token();
        }

        self.tokens.push(Token {
            token_type: TokenType::EOF,
            lexeme: "".to_string(),
            literal: Literal::Nil,
            line: self.line,
        });

        return &self.tokens;
    }
}
