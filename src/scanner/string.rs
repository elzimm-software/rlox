use crate::error;
use crate::scanner::{utils, Scanner};
use crate::scanner::utils::KEYWORDS;
use crate::token::Literal::Text;
use crate::token_type::TokenType::{IDENTIFIER, STRING};

impl Scanner {
    // String token helper
    pub(crate) fn string(&mut self) {
        // consume characters until end of string
        while self.peek() != '"' && !self.is_at_end() {
            // if multiline string don't let line go out of sync
            if self.peek() == '\n' {
                self.line += 1;
            }
            self.advance();
        }

        // handle unterminated string
        if self.is_at_end() {
            error::error(self.line, "Unterminated string.");
            return;
        }

        // consume closing quote
        self.advance();

        // create string token
        let value = utils::substr(&self.source, self.start + 1, self.current - 1);
        self.add_literal(STRING, Text(value))
    }



    // Two character lookahead
    pub(crate) fn peek_next(&self) -> char {
        if self.current + 1 >= self.source.len() {
            return '\0';
        }
        self.source.chars().nth(self.current + 1).unwrap()
    }

    // Identifier and keyword token helper
    pub(crate) fn identifier(&mut self) {
        // consume characters until end of identifier
        while utils::is_alpha_numeric(self.peek()) {
            self.advance();
        }

        // get raw
        let text = utils::substr(&self.source, self.start, self.current);
        // check if keyword
        let token_type = KEYWORDS.get(&text).copied().unwrap_or(IDENTIFIER);
        // create token
        self.add_token(token_type);
    }
}