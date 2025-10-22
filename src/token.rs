use crate::token_type::TokenType;
use crate::expr::Expr;
use std::fmt::{Display, Formatter};

// Possible literal variants
#[derive(Clone)]
pub enum Literal {
    Number(f32),
    Text(String),
    Boolean(bool),
    Nil,
}

impl Display for Literal {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Literal::Number(x) => {
                write!(f, "{x}")
            }
            Literal::Text(s) => {
                write!(f, "{s}")
            },
            Literal::Boolean(b) => {
                write!(f, "{b}")
            }
            Literal::Nil => {
                write!(f, "None")
            },
        }
    }
}

// Individual unit of code functionality
#[derive(Clone)]
pub struct Token {
    token_type: TokenType,
    lexeme: String,
    literal: Literal,
    line: usize,
}

impl Token {
    // Constructor
    pub fn from(token_type: TokenType, lexeme: String, literal: Literal, line: usize) -> Self {
        Self {
            token_type,
            lexeme,
            literal,
            line,
        }
    }

    // Return lexeme string
    pub fn get_lexeme(&self) -> &str {
        &self.lexeme
    }

    pub fn get_type(&self) -> &TokenType {
        &self.token_type
    }
    
    pub fn get_literal(&self) -> &Literal {
        &self.literal
    }
    
    pub fn get_line(&self) -> usize {
        self.line
    }
}

// Is syntax tree terminal
impl Expr for Token {
}

impl Display for Token {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{} {} {}",
            self.token_type,
            self.lexeme,
            self.literal.clone()
        )?;
        Ok(())
    }
}
