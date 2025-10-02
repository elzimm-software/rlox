use std::fmt::{Display, Formatter};
use crate::expr::Expr;
use crate::token::Token;

pub struct Variable {
    name: Token,
}

impl Variable {
    pub fn from(name: Token) -> Self {
        Self {
            name,
        }
    }
}

impl Display for Variable {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Variable {
}