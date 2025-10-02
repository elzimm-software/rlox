use std::fmt::{Display, Formatter};
use crate::expr::Expr;
use crate::token::Token;

pub struct This {
    keyword: Token,
}

impl This {
    pub fn from(keyword: Token) -> Self {
        Self {
            keyword,
        }
    }
}

impl Display for This {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for This {
}