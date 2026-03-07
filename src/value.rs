use std::{cell::RefCell, fmt::Display, rc::Rc};

use crate::{error::EvalError, num::Number};
pub type ScmValue = Value;
pub type BindingCell = Rc<RefCell<ScmValue>>;
#[derive(Debug, Clone, Default)]
pub enum Value {
    Number(Number),
    Void,
    Boolean(bool),
    Symbol(String),
    Str(String),
    Char(char),
    Closure(Closure),
    Builtin(fn(Vec<Value>) -> Result<Value, EvalError>),
    Pair(Rc<Value>, Rc<Value>),
    Vec(Vec<Value>),
    ByteVec(Vec<u8>),
    Nil,
    #[default]
    Unit,
}
impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::Number(_) => "number",
            Value::Void => "Void",
            Value::Boolean(_) => "boolean",
            Value::Symbol(_) => "symbol",
            Value::Str(_) => "string",
            Value::Char(_) => "char",
            Value::Closure(_) => "closure",
            Value::Builtin(_) => "closure",
            Value::Pair(_, _) => "pair",
            Value::Vec(_) => "vector",
            Value::ByteVec(_) => "bytevector",
            Value::Nil => "nil",
            Value::Unit => "unit",
        }
    }
}
#[derive(Debug, Clone)]
pub struct Closure {
    pub arity: usize,
    pub ip: usize,
    pub upvalues: Option<Rc<Vec<BindingCell>>>,
    pub up_counts: usize,
    pub slot: usize,
}

impl PartialEq for Value {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Number(l0), Self::Number(r0)) => l0 == r0,
            (Self::Boolean(l0), Self::Boolean(r0)) => l0 == r0,
            (Self::Str(l0), Self::Str(r0)) => l0 == r0,
            (Self::Symbol(l0), Self::Symbol(r0)) => l0 == r0,
            (Self::Closure(_), Self::Closure(_)) => false,
            (Self::Builtin(_), Self::Builtin(_)) => false,
            (Self::Pair(l0, l1), Self::Pair(r0, r1)) => l0 == r0 && l1 == r1,
            _ => core::mem::discriminant(self) == core::mem::discriminant(other),
        }
    }
}

impl Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::Number(n) => write!(f, "{}", n),
            Value::Void => write!(f, "#<void>"),
            Value::Boolean(true) => write!(f, "#t"),
            Value::Boolean(false) => write!(f, "#f"),
            Value::Str(s) => write!(f, "\"{}\"", s),
            Value::Char(c) => write!(f, "#\\{}", c),
            Value::Closure(_) => write!(f, "#<closure>"),
            Value::Builtin(_) => write!(f, "#<builtin>"),
            Value::Symbol(s) => write!(f, "{}", s),
            Value::Pair(car, cdr) => {
                write!(f, "(")?;
                write_pair(car, cdr, f)?;
                write!(f, ")")
            }
            Value::Vec(v) => write!(f, "{:?}", v),
            Value::ByteVec(v) => write!(f, "{:?}", v),
            Value::Nil => write!(f, "nil"),
            Value::Unit => write!(f, "unit"),
        }
    }
}

fn write_pair(
    car: &Rc<Value>,
    cdr: &Rc<Value>,
    f: &mut std::fmt::Formatter<'_>,
) -> std::fmt::Result {
    write!(f, "{}", car)?;
    match &**cdr {
        Value::Nil => Ok(()),
        Value::Pair(next_car, next_cdr) => {
            write!(f, " ")?;
            write_pair(next_car, next_cdr, f)
        }
        _ => write!(f, " . {}", cdr),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn display_number() {
        // assert_eq!(Value::Number(42).to_string(), "42");
    }

    #[test]
    fn display_boolean() {
        assert_eq!(Value::Boolean(true).to_string(), "#t");
        assert_eq!(Value::Boolean(false).to_string(), "#f");
    }

    #[test]
    fn display_void() {
        assert_eq!(Value::Void.to_string(), "#<void>");
    }

    #[test]
    fn display_str() {
        assert_eq!(Value::Str("hello".to_string()).to_string(), "\"hello\"");
    }

    #[test]
    fn display_closure() {
        // let closure = Closure {
        //     params: vec![],
        //     body: Box::new(Expr::Number(1)),
        //     env: Env::new(None),
        // };
        // assert_eq!(Value::Closure(closure).to_string(), "#<closure>");
    }

    #[test]
    fn display_builtin() {
        fn dummy(_: Vec<Value>) -> Result<Value, EvalError> {
            Ok(Value::Void)
        }
        assert_eq!(Value::Builtin(dummy).to_string(), "#<builtin>");
    }

    #[test]
    fn display_nil() {
        assert_eq!(Value::Nil.to_string(), "nil");
    }

    #[test]
    fn display_pair() {
        // let car = Rc::new(Value::Number(1));
        // let cdr = Rc::new(Value::Number(2));
        // let pair = Value::Pair(car, cdr);
        // assert_eq!(pair.to_string(), "(1 . 2)");
    }

    #[test]
    fn display_list() {
        // let nil = Rc::new(Value::Nil);
        // let three = Rc::new(Value::Pair(Rc::new(Value::Number(3)), nil.clone()));
        // let two = Rc::new(Value::Pair(Rc::new(Value::Number(2)), three));
        // let one = Rc::new(Value::Pair(Rc::new(Value::Number(1)), two));
        // assert_eq!(one.to_string(), "(1 2 3)");
    }
}
