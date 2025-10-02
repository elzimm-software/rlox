use std::fmt::{Display, Formatter};
use std::ops::Deref;
use crate::expr::{Expr, ImplExpr};
use crate::token::Token;

pub struct Unary {
    operator: Token,
    right: ImplExpr,
}

impl Unary {
    pub fn from(operator: Token, right: ImplExpr) -> Self {
        Self {
            operator,
            right,
        }
    }
}

impl Display for Unary {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Self::parenthesize(f, self.operator.get_lexeme(), vec![self.right.deref()])
    }
}

impl Expr for Unary {
}