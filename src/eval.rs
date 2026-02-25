use std::{cell::RefCell, rc::Rc};

use crate::{
    ast::{ApplyExpr, DefineExpr, Expr, IfExpr, LambdaExpr},
    env::Env,
    error::EvalError,
    sexp::Reader,
    token::lexer,
    value::{Closure, Value},
};
fn print_env(env: Rc<RefCell<Env>>) {
    for i in &env.as_ref().borrow().vars {
        println!("key:{},v:{:?}", i.0, i.1);
    }
}
pub fn eval_ast(expr: &Expr, env: Rc<RefCell<Env>>) -> Result<Value, EvalError> {
    match expr {
        Expr::Symbol(s) => env
            .as_ref()
            .borrow()
            .get(s)
            .ok_or_else(|| EvalError::UndefinedSymbol(s.to_string())),
        Expr::Number(i) => Ok(Value::Number(i.clone())),
        Expr::Str(s) => Ok(Value::Str(s.clone())),
        Expr::Char(c) => Ok(Value::Char(*c)),
        Expr::If(if_expr) => {
            let IfExpr {
                cond,
                then_branch,
                else_branch,
            } = &**if_expr;
            match eval_ast(cond, env.clone())? {
                Value::Boolean(false) => {
                    if let Some(else_branch) = else_branch {
                        eval_ast(else_branch, env)
                    } else {
                        Ok(Value::Void)
                    }
                }
                _ => eval_ast(then_branch, env),
            }
        }
        Expr::Let(_let_expr) => todo!(),
        Expr::Lambda(lambda_expr) => {
            let LambdaExpr { args, body } = &**lambda_expr;
            let closure = Closure {
                params: args.clone(),
                body: Box::new(body.clone()),
                env,
            };
            Ok(Value::Closure(closure))
        }
        Expr::Apply(apply_expr) => {
            let ApplyExpr { func, args } = &**apply_expr;
            let func = eval_ast(func, env.clone())?;
            let args_value = args
                .iter()
                .map(|e| eval_ast(e, env.clone()))
                .collect::<Result<Vec<_>, _>>()?;
            match func {
                Value::Closure(c) => {
                    let Closure { params, body, env } = c;
                    // println!("params:{:?}\n body:{:?}", params, body);
                    let env = Env::new(Some(env.clone()));
                    params.iter().zip(args_value).for_each(|(p, a)| {
                        env.as_ref().borrow_mut().insert(p.to_string(), a);
                    });
                    eval_ast(&body, env)
                }
                Value::Builtin(f) => f(args_value),
                _ => Err(EvalError::NotAFunction(func.to_string())),
            }
        }
        Expr::Define(define_expr) => {
            let DefineExpr { id, value } = &**define_expr;
            let v = eval_ast(value, env.clone())?;
            env.as_ref().borrow_mut().insert(id.clone(), v);

            Ok(Value::Void)
        }
        Expr::Nil => Ok(Value::Nil),
        Expr::Boolean(b) => Ok(Value::Boolean(*b)),
        Expr::Vector(exprs) => {
            let res: Result<Vec<_>, _> = exprs
                .iter()
                .map(|expr| eval_ast(expr, env.clone()))
                .collect();
            Ok(Value::Vec(res?))
        }
        Expr::ByteVec(items) => Ok(Value::ByteVec(items.clone())),
        #[allow(unreachable_patterns)]
        _ => todo!(),
    }
}
pub fn eval(input: &str) -> Result<Vec<Value>, EvalError> {
    let tokens = lexer(input);
    let mut reader = Reader::new(input, &tokens);
    let sexprs = reader.read_all().map_err(|e| {
        EvalError::Reason(format!(
            "parse error: {} at {}..{}",
            e.message, e.span.start, e.span.end
        ))
    })?;

    let default_env = Env::new(None);
    builtins::builtins().into_iter().for_each(|(k, v)| {
        default_env
            .as_ref()
            .borrow_mut()
            .insert(k, Value::Builtin(v));
    });
    default_env
        .as_ref()
        .borrow_mut()
        .insert("nil".to_string(), Value::Nil);

    let mut out = Vec::new();
    for sexpr in sexprs {
        let expr = crate::ast::parse_ast(&sexpr).map_err(|e| {
            EvalError::Reason(format!(
                "parse error: {} at {}..{}",
                e.message, e.span.start, e.span.end
            ))
        })?;
        out.push(eval_ast(&expr, default_env.clone())?);
    }
    Ok(out)
}
mod builtins {
    use std::rc::Rc;

    use crate::{num::Number, value::Value};

    use crate::error::EvalError;

    pub type BuiltinFn = fn(Vec<Value>) -> Result<Value, EvalError>;

    fn expect_number(v: Value) -> Result<Number, EvalError> {
        match v {
            Value::Number(i) => Ok(i),
            other => Err(EvalError::TypeError {
                expected: "number",
                got: other.to_string(),
            }),
        }
    }

    fn add(v: Vec<Value>) -> Result<Value, EvalError> {
        let mut acc = Number::zero();
        for value in v {
            acc = acc + expect_number(value)?;
        }
        Ok(Value::Number(acc))
    }
    fn sub(v: Vec<Value>) -> Result<Value, EvalError> {
        if v.is_empty() {
            return Err(EvalError::ArityError {
                expected: "at least 1",
                got: 0,
            });
        }
        let mut iter = v.into_iter();
        let first = expect_number(iter.next().unwrap())?;
        let mut acc = first.clone();
        if iter.len() == 0 {
            return Ok(Value::Number(first.neg()));
        }
        for value in iter {
            acc = acc - expect_number(value)?;
        }
        Ok(Value::Number(acc))
    }
    fn mul(v: Vec<Value>) -> Result<Value, EvalError> {
        let mut acc = Number::one();
        for value in v {
            acc = acc * expect_number(value)?;
        }
        Ok(Value::Number(acc))
    }
    fn div(v: Vec<Value>) -> Result<Value, EvalError> {
        if v.is_empty() {
            return Err(EvalError::ArityError {
                expected: "at least 1",
                got: 0,
            });
        }
        let mut iter = v.into_iter();
        let first = expect_number(iter.next().unwrap())?;
        let mut acc = first.clone();
        if iter.len() == 0 {
            return Ok(Value::Number(Number::one() / first));
        }
        for value in iter {
            acc = acc / expect_number(value)?;
        }
        Ok(Value::Number(acc))
    }
    fn gt(v: Vec<Value>) -> Result<Value, EvalError> {
        if v.len() != 2 {
            return Err(EvalError::ArityError {
                expected: "2",
                got: v.len(),
            });
        }
        let a = expect_number(v[0].clone())?;
        let b = expect_number(v[1].clone())?;
        Ok(Value::Boolean(a > b))
    }

    fn lt(v: Vec<Value>) -> Result<Value, EvalError> {
        if v.len() != 2 {
            return Err(EvalError::ArityError {
                expected: "2",
                got: v.len(),
            });
        }
        let a = expect_number(v[0].clone())?;
        let b = expect_number(v[1].clone())?;
        Ok(Value::Boolean(a < b))
    }
    fn cons(v: Vec<Value>) -> Result<Value, EvalError> {
        if v.len() != 2 {
            return Err(EvalError::ArityError {
                expected: "2",
                got: v.len(),
            });
        }
        let (car, cdr) = (Rc::new(v[0].clone()), Rc::new(v[1].clone()));
        Ok(Value::Pair(car, cdr))
    }
    fn car(v: Vec<Value>) -> Result<Value, EvalError> {
        if v.len() != 1 {
            return Err(EvalError::ArityError {
                expected: "1",
                got: v.len(),
            });
        }
        let value = v[0].clone();
        match &value {
            Value::Pair(car, _) => Ok(car.as_ref().clone()),
            other => Err(EvalError::TypeError {
                expected: "pair",
                got: other.to_string(),
            }),
        }
    }
    fn cdr(v: Vec<Value>) -> Result<Value, EvalError> {
        if v.len() != 1 {
            return Err(EvalError::ArityError {
                expected: "1",
                got: v.len(),
            });
        }
        let value = v[0].clone();
        match &value {
            Value::Pair(_, cdr) => Ok(cdr.as_ref().clone()),
            other => Err(EvalError::TypeError {
                expected: "pair",
                got: other.to_string(),
            }),
        }
    }
    fn eq(v: Vec<Value>) -> Result<Value, EvalError> {
        if v.len() != 2 {
            return Err(EvalError::ArityError {
                expected: "2",
                got: v.len(),
            });
        }
        Ok(Value::Boolean(v[0] == v[1]))
    }
    pub fn builtins() -> Vec<(String, BuiltinFn)> {
        vec![
            ("+".to_string(), add),
            ("-".to_string(), sub),
            ("*".to_string(), mul),
            ("/".to_string(), div),
            ("<".to_string(), lt),
            (">".to_string(), gt),
            ("=".to_string(), eq),
            ("eq".to_string(), eq),
            ("cons".to_string(), cons),
            ("car".to_string(), car),
            ("cdr".to_string(), cdr),
        ]
    }
}
#[cfg(test)]
mod tests {
    use super::eval;
    use crate::num::{ExactReal, Number, Real};
    use crate::value::Value;
    use num_bigint::BigInt;

    fn int_value(n: i64) -> Value {
        Value::Number(Number::Real(Real::Exact(ExactReal::Int(BigInt::from(n)))))
    }

    #[test]
    fn eval_arithmetic() {
        let values = eval("(+ 1 2 3)").unwrap();
        assert_eq!(values, vec![int_value(6)]);

        let values = eval("(- 5 2)").unwrap();
        assert_eq!(values, vec![int_value(3)]);

        let values = eval("(* 2 4 3)").unwrap();
        assert_eq!(values, vec![int_value(24)]);

        let values = eval("(/ 8 2)").unwrap();
        assert_eq!(values, vec![int_value(4)]);
    }

    #[test]
    fn eval_define_and_lambda() {
        let values = eval("(define (add a b) (+ a b)) (add 1 2)").unwrap();
        assert_eq!(values, vec![Value::Void, int_value(3)]);

        let values = eval("((lambda (x) (* x x)) 5)").unwrap();
        assert_eq!(values, vec![int_value(25)]);
    }

    #[test]
    fn eval_if() {
        let values = eval("(if #t 1 2)").unwrap();
        assert_eq!(values, vec![int_value(1)]);

        let values = eval("(if #f 1 2)").unwrap();
        assert_eq!(values, vec![int_value(2)]);
    }

    #[test]
    fn eval_lists() {
        let values =
            eval("(define lst (cons 1 (cons 2 nil))) (car lst) (cdr lst)").unwrap();
        assert_eq!(values[0], Value::Void);
        assert_eq!(values[1], int_value(1));
        assert_eq!(values[2].to_string(), "(2)");
    }

    #[test]
    fn eval_errors() {
        let err = eval("unknown").unwrap_err();
        assert!(err.to_string().contains("undefined symbol"));

        let err = eval("(car 1)").unwrap_err();
        assert!(err.to_string().contains("type error"));

        let err = eval("(+ 1 (lambda (x) x))").unwrap_err();
        assert!(err.to_string().contains("type error"));

        let err = eval("(1 2 3)").unwrap_err();
        assert!(err.to_string().contains("not a function"));

        let err = eval("(car)").unwrap_err();
        assert!(err.to_string().contains("arity error"));
    }
}
