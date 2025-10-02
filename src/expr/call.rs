use std::fmt::{Display, Formatter};
use crate::expr::{Expr, ImplExpr};
use crate::token::Token;

pub struct Call {
    callee: ImplExpr,
    paren: Token,
    arguments: Vec<ImplExpr>,
}

impl Call {
    pub fn from(callee: ImplExpr, paren: Token, arguments: Vec<ImplExpr>) -> Self {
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