use crate::scanner::{utils, Scanner};
use crate::token::Literal::Number;
use crate::token_type::TokenType::NUMBER;

impl Scanner {
    // Number token helper
    pub(crate) fn number(&mut self) {
        // Consume characters until end of digit
        while utils::is_digit(self.peek()) {
            self.advance();
        }

        // check decimal part
        if self.peek() == '.' && utils::is_digit(self.peek_next()) {
            self.advance();

            // consume decimal part
            while utils::is_digit(self.peek()) {
                self.advance();
            }
        }

        // create number token
        let n = utils::substr(&self.source, self.start, self.current)
            .parse::<f32>()
            .unwrap();
        self.add_literal(NUMBER, Number(n));
    }
}