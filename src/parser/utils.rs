use std::cmp::PartialEq;
use std::process::exit;
use crate::error;
use crate::parser::Parser;
use crate::token::Token;
use crate::token_type::TokenType;
use crate::token_type::TokenType::{EOF, SEMICOLON};

impl Parser {

    pub(super) fn matches(&mut self, types: &[TokenType]) -> bool {
        for &typ in types {
            if self.check(typ) {
                self.advance();
                return true;
            }
        }
        false
    }

    pub(super) fn check(&self, token_type: TokenType) -> bool {
        if self.is_at_end() {
            false
        } else {
            self.peek().get_type() == &token_type
        }
    }
    
    pub (super) fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    pub (super) fn consume(&mut self, token_type: TokenType, message: &str) -> Result<&Token, ()> {
        if self.check(token_type) {
            return Ok(self.advance());
        }

        Self::error(self.peek(), message)
    }

    pub (super) fn error<T>(token: &Token, message: &str) -> Result<T,()>{
        error::error_with_token(token, message);
        Err(())
    }

    pub (super) fn synchronize(&mut self) {
        self.advance();
        while !self.is_at_end() {
            if self.previous().get_type() == &SEMICOLON {
                return;
            }
            match self.peek().get_type() {
                TokenType::CLASS |
                TokenType::FUN |
                TokenType::VAR |
                TokenType::FOR |
                TokenType::IF |
                TokenType::WHILE |
                TokenType::PRINT |
                TokenType::RETURN => return,
                _ => (),
            }
            self.advance();
        }
    }
    
    pub (super) fn is_at_end(&self) -> bool {
        self.peek().get_type() == &EOF
    }

    pub(super) fn peek(&self) -> &Token {
        self.tokens.iter().nth(self.current).unwrap()
    }

    pub(super) fn previous(&self) -> &Token {
        self.tokens.iter().nth(self.current - 1).unwrap()
    }
}