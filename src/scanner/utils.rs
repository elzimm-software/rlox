use phf::phf_map;
use crate::scanner::{utils, Scanner};
use crate::token::{Literal, Token};
use crate::token_type::TokenType::{self, *};

pub static KEYWORDS: phf::Map<&'static str, TokenType> = phf_map! {
    "and" => AND,
    "class" => CLASS,
    "else" => ELSE,
    "false" => FALSE,
    "for" => FOR,
    "fun" => FUN,
    "if" => IF,
    "nil" => NIL,
    "or" => OR,
    "print" => PRINT,
    "return" => RETURN,
    "super" => SUPER,
    "this" => THIS,
    "true" => TRUE,
    "var" => VAR,
    "while" => WHILE,
};

// Check [_A-Za-z]
pub fn is_alpha(c: char) -> bool {
    (c >= 'a' && c <= 'z') || (c >= 'A' && c <= 'Z') || c == '_'
}

// Check [0-9]
pub fn is_digit(c: char) -> bool {
    c >= '0' && c <= '9'
}

// Check [_A-Za-z0-9]
pub fn is_alpha_numeric(c: char) -> bool {
    is_alpha(c) || is_digit(c)
}

// Get substring of <s> from <start> to <end>
pub fn substr(s: &str, start: usize, end: usize) -> String {
    assert!(start < end, "End index less than start index.");
    s.chars().skip(start).take(end - start).collect()
}

impl Scanner {
    // Consume next character in source
    pub(crate) fn advance(&mut self) -> char {
        let ch = self.source.chars().nth(self.current).unwrap();
        self.current += 1;
        ch
    }

    // Add token without literal
    pub(crate) fn add_token(&mut self, token_type: TokenType) {
        self.add_literal(token_type, crate::token::Literal::None);
    }

    // Add token with literal
    pub(crate) fn add_literal(&mut self, token_type: TokenType, literal: Literal) {
        // get lexeme for token
        let text = utils::substr(&self.source, self.start, self.current);
        // add token
        self.tokens
            .push(Token::new(token_type, text, literal, self.line));
    }

    // Consume next character if it matches expected
    pub(crate) fn matches(&mut self, expected: char) -> bool {
        if self.is_at_end() {
            return false;
        }
        if self.source.chars().nth(self.current).unwrap() != expected {
            return false;
        }
        self.current += 1;
        true
    }

    // Check next character
    pub(crate) fn peek(&self) -> char {
        if self.is_at_end() {
            return '\0';
        }
        self.source.chars().nth(self.current).unwrap()
    }

    
}