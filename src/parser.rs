mod utils;

use std::rc::Rc;
use crate::expr::{Binary, Expr, Grouping, Literal, Unary};
use crate::token::Literal::{Boolean, Nil};
use crate::token::Token;
use crate::token_type::TokenType::{BANG, BANG_EQUAL, EQUAL_EQUAL, FALSE, GREATER, GREATER_EQUAL, LEFT_PAREN, LESS, LESS_EQUAL, MINUS, NIL, NUMBER, PLUS, RIGHT_PAREN, SLASH, STAR, STRING, TRUE};

#[derive(Clone)]
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
}

impl Parser {
    pub fn from(tokens: Vec<Token>) -> Self {
        Self {
            tokens,
            current: 0
        }
    }

    pub fn parse(&mut self) -> Option<Rc<dyn Expr>> {
        match self.expression() {
            Ok(expr) => Some(expr),
            Err(_) => None,
        }
    }

    fn expression(&mut self) -> Result<Rc<dyn Expr>, ()> {
        self.equality()
    }

    fn equality(&mut self) -> Result<Rc<dyn Expr>, ()> {
        let mut expr: Rc<dyn Expr> = self.comparison()?;

        while self.matches(&[BANG_EQUAL, EQUAL_EQUAL]) {
            let operator: Token = self.previous().clone();
            let right: Rc<dyn Expr> = self.comparison()?;
            expr = Rc::new(Binary::from(expr, operator, right));
        }
        Ok(expr)
    }

    fn comparison(&mut self) -> Result<Rc<dyn Expr>, ()> {
        let mut expr: Rc<dyn Expr>= self.term()?;

        while self.matches(&[GREATER, GREATER_EQUAL, LESS, LESS_EQUAL]) {
            let operator: Token = self.previous().clone();
            let right: Rc<dyn Expr> = self.term()?;
            expr = Rc::new(Binary::from(expr, operator, right));
        }
        Ok(expr)
    }

    fn term(&mut self) -> Result<Rc<dyn Expr>, ()> {
        let mut expr: Rc<dyn Expr> = self.factor()?;

        while self.matches(&[MINUS, PLUS]) {
            let operator: Token = self.previous().clone();
            let right: Rc<dyn Expr> = self.factor()?;
            expr = Rc::new(Binary::from(expr, operator, right));
        }

        Ok(expr)
    }

    fn factor(&mut self) -> Result<Rc<dyn Expr>, ()> {
        let mut expr: Rc<dyn Expr> = self.unary()?;

        while self.matches(&[SLASH, STAR]) {
            let operator: Token = self.previous().clone();
            let right: Rc<dyn Expr> = self.unary()?;
            expr = Rc::new(Binary::from(expr, operator, right))
        }

        Ok(expr)
    }

    fn unary(&mut self) -> Result<Rc<dyn Expr>, ()> {
        if self.matches(&[BANG, MINUS]) {
            let operator: Token = self.previous().clone();
            let right = self.unary();
            return Ok(Rc::new(Unary::from(operator, right?)));
        }

        self.primary()
    }

    fn primary(&mut self) -> Result<Rc<dyn Expr>, ()> {
        if self.matches(&[FALSE]) {
            return Ok(Rc::new(Literal::from(Boolean(false))));
        }
        if self.matches(&[TRUE]) {
            return Ok(Rc::new(Literal::from(Boolean(true))));
        }
        if self.matches(&[NIL]) {
            return Ok(Rc::new(Literal::from(Nil)));
        }
        if self.matches(&[NUMBER, STRING]) {
            return Ok(Rc::new(Literal::from(self.previous().get_literal().clone())));
        }
        if self.matches(&[LEFT_PAREN]) {
            let expr = self.expression()?;
            self.consume(RIGHT_PAREN, "Expect ')' after expression.")?;
            return Ok(Rc::new(Grouping::from(expr)));
        }
        Self::error(self.peek(), "Expect expression.")
    }
}