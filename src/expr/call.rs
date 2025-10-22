use std::fmt::{Display, Formatter};
use std::rc::Rc;
use crate::expr::Expr;
use crate::token::Token;

pub struct Call {
    callee: Rc<dyn Expr>,
    paren: Token,
    arguments: Vec<Rc<dyn Expr>>,
}

impl Call {
    pub fn from(callee: Rc<dyn Expr>, paren: Token, arguments: Vec<Rc<dyn Expr>>) -> Self {
        Self {
            callee,
            paren,
            arguments,
        }
    }
}

impl Display for Call {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Call {
}