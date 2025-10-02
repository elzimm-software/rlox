use std::fmt::Display;
mod assign;
mod binary;
mod cell;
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
}

type ImplExpr = Box<dyn Expr>;

