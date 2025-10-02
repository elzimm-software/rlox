use std::fmt::{Display, Formatter};
mod assign;
mod binary;
mod call;
mod get;
mod grouping;
mod literal;
mod logical;
mod set;
mod spr;
mod ths;
mod unary;
mod variable;

// Primary unit of the abstract syntax tree
pub trait Expr where Self: Display {

    fn parenthesize(f: &mut Formatter<'_>, name: &str, exprs: Vec<&dyn Expr>) -> std::fmt::Result where Self: Sized {
        write!(f, "({}", name)?;
        for expr in exprs {
            write!(f, " {}", &expr.to_string())?;
        }
        write!(f, ")")
    }

}

type ImplExpr = Box<dyn Expr>;

pub use crate::expr::{
    assign::Assign,
    binary::Binary,
    call::Call,
    get::Get,
    grouping::Grouping,
    literal::Literal,
    logical::Logical,
    set::Set,
    spr::Super,
    ths::This,
    unary::Unary,
    variable::Variable
};