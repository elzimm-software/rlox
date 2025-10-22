use std::fmt::{Display, Formatter};
use std::rc::Rc;
use crate::expr::Expr;
use crate::token::Token;

pub struct Get {
    object: Rc<dyn Expr>,
    name: Token,
}

impl Get {
    pub fn from(object: Rc<dyn Expr>, name: Token) -> Self {
        Self {
            object,
            name,
        }
    }
}

impl Display for Get {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Get {
}