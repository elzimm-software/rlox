use std::fmt::{Display, Formatter};

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum TokenType {
    LEFT_PAREN,
    RIGHT_PAREN,
    LEFT_BRACE,
    RIGHT_BRACE,
    COMMA,
    DOT,
    MINUS,
    PLUS,
    SEMICOLON,
    SLASH,
    STAR,

    // One or two character tokens.
    BANG,
    BANG_EQUAL,
    EQUAL,
    EQUAL_EQUAL,
    GREATER,
    GREATER_EQUAL,
    LESS,
    LESS_EQUAL,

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

impl Display for TokenType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                TokenType::LEFT_PAREN => {
                    "Left Paren"
                }
                TokenType::RIGHT_PAREN => {
                    "Right Paren"
                }
                TokenType::LEFT_BRACE => {
                    "Left Brace"
                }
                TokenType::RIGHT_BRACE => {
                    "Right Brace"
                }
                TokenType::COMMA => {
                    "Comma"
                }
                TokenType::DOT => {
                    "Dot"
                }
                TokenType::MINUS => {
                    "Minus"
                }
                TokenType::PLUS => {
                    "Plus"
                }
                TokenType::SEMICOLON => {
                    "Semicolon"
                }
                TokenType::SLASH => {
                    "Slash"
                }
                TokenType::STAR => {
                    "Star"
                }
                TokenType::BANG => {
                    "Bang"
                }
                TokenType::BANG_EQUAL => {
                    "Bang Equal"
                }
                TokenType::EQUAL => {
                    "Equal"
                }
                TokenType::EQUAL_EQUAL => {
                    "Equal Equal"
                }
                TokenType::GREATER => {
                    "Greater"
                }
                TokenType::GREATER_EQUAL => {
                    "Greater Equal"
                }
                TokenType::LESS => {
                    "Less"
                }
                TokenType::LESS_EQUAL => {
                    "Less Equal"
                }
                TokenType::IDENTIFIER => {
                    "Identifier"
                }
                TokenType::STRING => {
                    "String"
                }
                TokenType::NUMBER => {
                    "Number"
                }
                TokenType::AND => {
                    "And"
                }
                TokenType::CLASS => {
                    "Class"
                }
                TokenType::ELSE => {
                    "Else"
                }
                TokenType::FALSE => {
                    "False"
                }
                TokenType::FUN => {
                    "Fun"
                }
                TokenType::FOR => {
                    "For"
                }
                TokenType::IF => {
                    "If"
                }
                TokenType::NIL => {
                    "Nil"
                }
                TokenType::OR => {
                    "Or"
                }
                TokenType::PRINT => {
                    "Print"
                }
                TokenType::RETURN => {
                    "Return"
                }
                TokenType::SUPER => {
                    "Super"
                }
                TokenType::THIS => {
                    "This"
                }
                TokenType::TRUE => {
                    "True"
                }
                TokenType::VAR => {
                    "Var"
                }
                TokenType::WHILE => {
                    "While"
                }
                TokenType::EOF => {
                    "EOF"
                }
            }
        )
    }
}
