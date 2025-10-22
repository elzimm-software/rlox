use std::fmt::{Display, Formatter};
use std::ops::Deref;
use std::rc::Rc;
use crate::expr::Expr;
use crate::token::Token;

pub struct Binary {
    left: Rc<dyn Expr>,
    operator: Token,
    right: Rc<dyn Expr>,
}

impl Binary {
    pub fn from(left: Rc<dyn Expr>, operator: Token, right: Rc<dyn Expr>) -> Self {
        Self {
            left,
            operator,
            right,
        }
    }
}

impl Display for Binary {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Self::parenthesize(f, self.operator.get_lexeme(), &[self.left.deref(), self.right.deref()])
    }
}

impl Expr for Binary {
}