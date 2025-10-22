use std::fmt::{Display, Formatter};
use std::rc::Rc;
use crate::expr::Expr;
use crate::token::Token;

pub struct Set {
    object: Rc<dyn Expr>,
    name: Token,
    value: Rc<dyn Expr>,
}

impl Set {
    pub fn from(object: Rc<dyn Expr>, name: Token, value: Rc<dyn Expr>) -> Self {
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