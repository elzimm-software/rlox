use std::fmt::{Display, Formatter};
use crate::expr::{Expr, ImplExpr};
use crate::token::Token;

pub struct Unary {
    operator: Token,
    right: ImplExpr,
}

impl Unary {
    pub fn new(operator: Token, right: ImplExpr) -> Self {
        Self {
            operator,
            right,
        }
    }
}

impl Display for Unary {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Unary {
}