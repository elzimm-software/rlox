use std::fmt::{Display, Formatter};
use crate::expr::{Expr, ImplExpr};
use crate::token::Token;

pub struct Get {
    object: ImplExpr,
    name: Token,
}

impl Get {
    pub fn from(object: ImplExpr, name: Token) -> Self {
        Self {
            object,
            name,
        }
    }
}

impl Display for Get {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Get {
}