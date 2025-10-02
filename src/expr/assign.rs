use std::fmt::{Display, Formatter};
use crate::expr::{Expr, ImplExpr};
use crate::token::Token;

pub struct Assign {
    name: Token,
    value: ImplExpr,
}

impl Assign {
    pub fn from(name: Token, value: ImplExpr) -> Self {
        Self {
            name,
            value,
        }
    }
}

impl Display for Assign {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Assign {
}