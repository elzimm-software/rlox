use std::fmt::{Display, Formatter};
use std::rc::Rc;
use crate::expr::Expr;
use crate::token::Token;

pub struct Logical {
    left: Rc<dyn Expr>,
    operator: Token,
    right: Rc<dyn Expr>,
}

impl Logical {
    pub fn from(left: Rc<dyn Expr>, operator: Token, right: Rc<dyn Expr>) -> Self {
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