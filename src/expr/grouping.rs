use std::fmt::{write, Display, Formatter};
use std::ops::Deref;
use crate::expr::{Expr, ImplExpr};

pub struct Grouping {
    expression: ImplExpr,
}

impl Grouping {
    pub fn from(expression: ImplExpr) -> Self {
        Self {
            expression,
        }
    }
}

impl Display for Grouping {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Self::parenthesize(f, "group", vec![self.expression.deref()])
    }
}

impl Expr for Grouping {
}