use std::fmt::{Display, Formatter};
use crate::expr::{Expr, ImplExpr};

pub struct Grouping {
    expression: ImplExpr,
}

impl Grouping {
    pub fn new(expression: ImplExpr) -> Self {
        Self {
            expression,
        }
    }
}

impl Display for Grouping {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        todo!()
    }
}

impl Expr for Grouping {
}