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
}