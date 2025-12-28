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
}
#[derive(Debug, Clone)]
pub struct Closure {
    pub params: Vec<String>,
    pub body: Box<Expr>,
    pub env: P<Env>,
}
