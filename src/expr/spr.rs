use std::fmt::{Display, Formatter};
use crate::expr::Expr;
use crate::token::Token;

pub struct Super {
    keyword: Token,
    method: Token,
}

impl Super {
    pub fn from(keyword: Token, method: Token) -> Self {
        Self {
            keyword,
            method,
        }
    }
}

impl Display for Super {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Super {
}