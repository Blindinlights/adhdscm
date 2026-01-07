use std::{cell::RefCell, rc::Rc};

use crate::{ast::Expr, env::Env};
type P<T> = Rc<RefCell<T>>;
#[derive(Debug, Clone)]
pub enum Value {
    Number(i32),
    Void,
    Boolean(bool),
    Str(String),
    Closure(Closure),
    Builtin(fn(Vec<Value>) -> Value),
    Pair(Rc<Value>, Rc<Value>),
    Nil,
}
#[derive(Debug, Clone)]
pub struct Closure {
    pub params: Vec<String>,
    pub body: Box<Expr>,
    pub env: P<Env>,
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Number(l0), Self::Number(r0)) => l0 == r0,
            (Self::Boolean(l0), Self::Boolean(r0)) => l0 == r0,
            (Self::Str(l0), Self::Str(r0)) => l0 == r0,
            (Self::Closure(_), Self::Closure(_)) => false,
            (Self::Builtin(_), Self::Builtin(_)) => false,
            (Self::Pair(l0, l1), Self::Pair(r0, r1)) => l0 == r0 && l1 == r1,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }
}
