use std::fmt::{Display, Formatter};
use std::ops::Deref;
use std::rc::Rc;
use crate::expr::Expr;

pub struct Grouping {
    expression: Rc<dyn Expr>,
}

impl Grouping {
    pub fn from(expression: Rc<dyn Expr>) -> Self {
        Self {
            expression,
        }
    }
}

impl Display for Grouping {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Self::parenthesize(f, "group", &[self.expression.deref()])
    }
}

impl Expr for Grouping {
}