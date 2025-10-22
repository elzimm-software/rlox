use std::fmt::{Display, Formatter};
use crate::expr::Expr;
use crate::token::Literal as LiteralToken;

pub struct Literal {
    value: LiteralToken,
}

impl Literal {
    pub fn from(value: LiteralToken) -> Self {
        Self {
            value,
        }
    }
}

impl Display for Literal {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.value)
    }
}

impl Expr for Literal {
}