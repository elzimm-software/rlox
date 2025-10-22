use std::fmt::{Display, Formatter};
use std::ops::Deref;
use std::rc::Rc;
use crate::expr::Expr;
use crate::token::Token;

pub struct Assign {
    name: Token,
    value: Rc<dyn Expr>,
}

impl Assign {
    pub fn from(name: Token, value: Rc<dyn Expr>) -> Self {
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