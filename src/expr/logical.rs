use std::fmt::{Display, Formatter};
use crate::expr::{Expr, ImplExpr};
use crate::token::Token;

pub struct Logical {
    left: ImplExpr,
    operator: Token,
    right: ImplExpr,
}

impl Logical {
    pub fn from(left: ImplExpr, operator: Token, right: ImplExpr) -> Self {
        Self {
            left,
            operator,
            right,
        }
    }
}

impl Display for Logical {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Logical {
}