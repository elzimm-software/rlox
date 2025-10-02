use crate::{
    error,
    token::{
        Literal::*,
        Token,
    },
    token_type::TokenType::*,
};

mod utils;
mod number;
mod string;

// First step in execution
// Converts raw input into tokens
pub struct Scanner {
    source: String, // raw input
    tokens: Vec<Token>, // ordered tokens
    // during scanning positional info
    start: usize,
    current: usize,
    line: usize,
}

impl Scanner {
    // Construct new scanner from <source>
    pub fn from(source: &str) -> Self {
        Self {
            source: source.to_owned(),
            tokens: Vec::new(),
            start: 0,
            current: 0,
            line: 1,
        }
    }

    // Get stored list of tokens
    pub fn get_tokens(self) -> Vec<Token> {
        self.tokens
    }

    // Generate tokens from source
    pub fn scan_tokens(&mut self) {
        // iterate through source
        while !self.is_at_end() {
            self.start = self.current;
            self.scan_token();
        }

        // insert EOF at end
        self.tokens
            .push(Token::from(EOF, String::from(""), Nil, self.line));
    }

    // Check if at end of source
    fn is_at_end(&self) -> bool {
        self.current >= self.source.len()
    }

    // Scan next token in source
    fn scan_token(&mut self) {
        // consume next character
        let c = self.advance();
        // match character
        match c {
            // single character tokens
            '(' => self.add_token(LEFT_PAREN),
            ')' => self.add_token(RIGHT_PAREN),
            '{' => self.add_token(LEFT_BRACE),
            '}' => self.add_token(RIGHT_BRACE),
            ',' => self.add_token(COMMA),
            '.' => self.add_token(DOT),
            '-' => self.add_token(MINUS),
            '+' => self.add_token(PLUS),
            ';' => self.add_token(SEMICOLON),
            '*' => self.add_token(STAR),
            // single lookahead tokens
            '!' => {
                let equal = self.matches('=');
                self.add_token(if equal { BANG_EQUAL } else { BANG })
            }
            '=' => {
                let equal = self.matches('=');
                self.add_token(if equal { EQUAL_EQUAL } else { EQUAL })
            }
            '<' => {
                let equal = self.matches('=');
                self.add_token(if equal { LESS_EQUAL } else { LESS })
            }
            '>' => {
                let equal = self.matches('=');
                self.add_token(if equal { GREATER_EQUAL } else { GREATER })
            }
            // comments
            '/' => {
                if self.matches('/') {
                    while self.peek() != '\n' && !self.is_at_end() {
                        self.advance();
                    }
                } else if utils::is_alpha(c) {
                    self.identifier();
                } else {
                    self.add_token(SLASH);
                }
            }
            // ignored characters
            ' ' | '\r' | '\t' => {}

            // newline
            '\n' => self.line += 1,
            // strings
            '"' => self.string(),
            // default
            _ => {
                // check digit or unknown character
                if utils::is_digit(c) {
                    self.number();
                } else {
                    error::error(self.line, "Unexpected character.");
                }
            }
        }
    }
}

