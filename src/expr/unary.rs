use std::fmt::{Display, Formatter};
use std::ops::Deref;
use std::rc::Rc;
use crate::expr::Expr;
use crate::token::Token;

pub struct Unary {
    operator: Token,
    right: Rc<dyn Expr>,
}

impl Unary {
    pub fn from(operator: Token, right: Rc<dyn Expr>) -> Self {
        Self {
            operator,
            right,
        }
    }
}

impl Display for Unary {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Self::parenthesize(f, self.operator.get_lexeme(), &[self.right.deref()])
    }
}

impl Expr for Unary {
}