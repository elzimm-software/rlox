use std::sync::atomic::{AtomicBool, Ordering};
use crate::token::Token;
use crate::token_type::TokenType;

// Error flag
static HAD_ERROR: AtomicBool = AtomicBool::new(false);

// Set error flag
pub fn set_error(val: bool) {
    HAD_ERROR.store(val, Ordering::Relaxed);
}

// Get error flag
pub fn is_error() -> bool {
    HAD_ERROR.load(Ordering::Relaxed)
}

// Throw error
pub fn error(line: usize, message: &str) {
    report(line, "", message);
}

// Throw error on token
pub fn error_with_token(token: &Token, message: &str) {
    if token.get_type() == &TokenType::EOF {
        report(token.get_line(), " at end", message);
    } else {
        report(token.get_line(), &format!(" at '{}'", token.get_lexeme()), message);
    }
}

// Print report
pub fn report(line: usize, location: &str, message: &str) {
    eprintln!("[line {}] Error {}: {}", line, location, message);
    set_error(true)
}
