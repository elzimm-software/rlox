use std::fmt::{Display, Formatter};
use crate::expr::{Expr, ImplExpr};
use crate::token::Token;

pub struct Set {
    object: ImplExpr,
    name: Token,
    value: ImplExpr,
}

impl Set {
    pub fn from(object: ImplExpr, name: Token, value: ImplExpr) -> Self {
        Self {
            object,
            name,
            value,
        }
    }
}

impl Display for Set {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Set {
}