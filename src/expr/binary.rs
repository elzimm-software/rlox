use std::fmt::{Display, Formatter};
use std::ops::Deref;
use crate::expr::{Expr, ImplExpr};
use crate::token::Token;

pub struct Binary {
    left: ImplExpr,
    operator: Token,
    right: ImplExpr,
}

impl Binary {
    pub fn from(left: ImplExpr, operator: Token, right: ImplExpr) -> Self {
        Self {
            left,
            operator,
            right,
        }
    }
}

impl Display for Binary {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Self::parenthesize(f, self.operator.get_lexeme(), vec![self.left.deref(), self.right.deref()])
    }
}

impl Expr for Binary {
}