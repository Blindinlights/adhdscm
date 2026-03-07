use std::fmt;

use crate::value::Value;

#[derive(Debug, Clone)]
pub enum EvalError {
    UndefinedSymbol(String),
    NotAFunction(String),
    InvalidAssignmentTarget(String),
    TypeError { expected: &'static str, got: String },
    ArityError { expected: &'static str, got: usize },
    Reason(String),
}

impl EvalError {
    pub fn new_type_error(expected: &Value, got: &Value) -> Self {
        let expected = expected.type_name().into();
        let got = got.to_string();
        Self::TypeError { expected, got }
    }
}
impl fmt::Display for EvalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            EvalError::UndefinedSymbol(s) => write!(f, "undefined symbol: {}", s),
            EvalError::NotAFunction(s) => write!(f, "not a function: {}", s),
            EvalError::InvalidAssignmentTarget(s) => {
                write!(f, "invalid assignment target: {}", s)
            }
            EvalError::TypeError { expected, got } => {
                write!(f, "type error: expected {}, got {}", expected, got)
            }
            EvalError::ArityError { expected, got } => {
                write!(f, "arity error: expected {}, got {}", expected, got)
            }
            EvalError::Reason(s) => write!(f, "{}", s),
        }
    }
}

impl std::error::Error for EvalError {}
