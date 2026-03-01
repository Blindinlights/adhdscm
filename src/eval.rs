#![allow(unused)]
use std::{cell::RefCell, rc::Rc};

use crate::{
    ast::{ApplyExpr, DefineExpr, Expr, IfExpr, LambdaExpr, parse_ast},
    env::Env,
    error::EvalError,
    sexp::{Reader, Sexpr, SexprKind},
    token::lexer,
    value::{Closure, Value},
};
// fn print_env(env: Rc<RefCell<Env>>) {
//     for i in &env.as_ref().borrow().vars {
//         println!("key:{},v:{:?}", i.0, i.1);
//     }
// }
pub fn eval_ast(expr: &Expr, env: Rc<RefCell<Env>>) -> Result<Value, EvalError> {
    todo!()
    //     match expr {
    //         Expr::Symbol(s) => env
    //             .as_ref()
    //             .borrow()
    //             .get(s)
    //             .ok_or_else(|| EvalError::UndefinedSymbol(s.to_string())),
    //         Expr::Number(i) => Ok(Value::Number(i.clone())),
    //         Expr::Str(s) => Ok(Value::Str(s.clone())),
    //         Expr::Char(c) => Ok(Value::Char(*c)),
    //         Expr::Quote(sexpr) => Ok(quote_to_value(sexpr)?),
    //         Expr::Quasiquote(sexpr) => eval_quasiquote(sexpr, env, 1),
    //         Expr::Unquote(_) => Err(EvalError::Reason("unquote outside quasiquote".to_string())),
    //         Expr::UnquoteSplicing(_) => Err(EvalError::Reason(
    //             "unquote-splicing outside quasiquote".to_string(),
    //         )),
    //         Expr::If(if_expr) => {
    //             let IfExpr {
    //                 cond,
    //                 then_branch,
    //                 else_branch,
    //             } = &**if_expr;
    //             match eval_ast(cond, env.clone())? {
    //                 Value::Boolean(false) => {
    //                     if let Some(else_branch) = else_branch {
    //                         eval_ast(else_branch, env)
    //                     } else {
    //                         Ok(Value::Void)
    //                     }
    //                 }
    //                 _ => eval_ast(then_branch, env),
    //             }
    //         }
    //         Expr::Let(let_expr) => {
    //             let crate::ast::LetExpr { bindings, body } = &**let_expr;
    //             let mut values = Vec::new();
    //             for (_, val_expr) in bindings {
    //                 values.push(eval_ast(val_expr, env.clone())?);
    //             }
    //             let new_env = Env::new(Some(env.clone()));
    //             for ((name, _), val) in bindings.iter().zip(values) {
    //                 new_env.as_ref().borrow_mut().insert(name.clone(), val);
    //             }
    //             eval_ast(body, new_env)
    //         }
    //         Expr::Lambda(lambda_expr) => {
    //             // let LambdaExpr { args, body } = &**lambda_expr;
    //             // let closure = Closure {
    //             //     params: args.clone(),
    //             //     body: Box::new(body.clone()),
    //             //     byte_code: vec![],
    //             //     env,
    //             // };
    //             // Ok(Value::Closure(closure))
    //             todo!()
    //         }
    //         Expr::Apply(apply_expr) => {
    //             let ApplyExpr { func, args } = &**apply_expr;
    //             let func = eval_ast(func, env.clone())?;
    //             let args_value = args
    //                 .iter()
    //                 .map(|e| eval_ast(e, env.clone()))
    //                 .collect::<Result<Vec<_>, _>>()?;
    //             match func {
    //                 Value::Closure(c) => {
    //                     let Closure {
    //                         params, body, env, ..
    //                     } = c;
    //                     // println!("params:{:?}\n body:{:?}", params, body);
    //                     let env = Env::new(Some(env.clone()));
    //                     params.iter().zip(args_value).for_each(|(p, a)| {
    //                         env.as_ref().borrow_mut().insert(p.to_string(), a);
    //                     });
    //                     eval_ast(&body, env)
    //                 }
    //                 Value::Builtin(f) => f(args_value),
    //                 _ => Err(EvalError::NotAFunction(func.to_string())),
    //             }
    //         }
    //         Expr::Define(define_expr) => {
    //             let DefineExpr { id, value } = &**define_expr;
    //             let v = eval_ast(value, env.clone())?;
    //             env.as_ref().borrow_mut().insert(id.clone(), v);

    //             Ok(Value::Void)
    //         }
    //         Expr::Nil => Ok(Value::Nil),
    //         Expr::Boolean(b) => Ok(Value::Boolean(*b)),
    //         Expr::Vector(exprs) => {
    //             let res: Result<Vec<_>, _> = exprs
    //                 .iter()
    //                 .map(|expr| eval_ast(expr, env.clone()))
    //                 .collect();
    //             Ok(Value::Vec(res?))
    //         }
    //         Expr::ByteVec(items) => Ok(Value::ByteVec(items.clone())),
    //         #[allow(unreachable_patterns)]
    //         _ => todo!(),
    //     }
}

fn quote_to_value(sexpr: &Sexpr) -> Result<Value, EvalError> {
    match &sexpr.kind {
        SexprKind::Nil => Ok(Value::Nil),
        SexprKind::Symbol(s) => Ok(Value::Symbol(s.clone())),
        SexprKind::Boolean(b) => Ok(Value::Boolean(*b)),
        SexprKind::Number(n) => Ok(Value::Number(n.clone())),
        SexprKind::Char(c) => Ok(Value::Char(*c)),
        SexprKind::String(s) => Ok(Value::Str(s.clone())),
        SexprKind::ByteVector(items) => Ok(Value::ByteVec(items.clone())),
        SexprKind::Vector(items) => {
            let res: Result<Vec<_>, _> = items.iter().map(quote_to_value).collect();
            Ok(Value::Vec(res?))
        }
        SexprKind::Pair(car, cdr) => {
            let car = quote_to_value(car)?;
            let cdr = quote_to_value(cdr)?;
            Ok(Value::Pair(std::rc::Rc::new(car), std::rc::Rc::new(cdr)))
        }
    }
}

fn eval_quasiquote(sexpr: &Sexpr, env: Rc<RefCell<Env>>, depth: usize) -> Result<Value, EvalError> {
    match &sexpr.kind {
        SexprKind::Pair(_, _) => eval_quasiquote_pair(sexpr, env, depth),
        SexprKind::Vector(items) => eval_quasiquote_vector(items, env, depth),
        SexprKind::ByteVector(_) => quote_to_value(sexpr),
        _ => quote_to_value(sexpr),
    }
}

fn eval_quasiquote_pair(
    sexpr: &Sexpr,
    env: Rc<RefCell<Env>>,
    depth: usize,
) -> Result<Value, EvalError> {
    if let Some(arg) = match_prefixed_form(sexpr, "unquote") {
        if depth == 1 {
            return eval_unquote_arg(arg, env);
        }
        let inner = eval_quasiquote(arg, env, depth - 1)?;
        return Ok(list_from_vec(
            vec![Value::Symbol("unquote".to_string()), inner],
            Value::Nil,
        ));
    }

    if let Some(arg) = match_prefixed_form(sexpr, "unquote-splicing") {
        if depth == 1 {
            return Err(EvalError::Reason(
                "unquote-splicing only allowed in list or vector".to_string(),
            ));
        }
        let inner = eval_quasiquote(arg, env, depth - 1)?;
        return Ok(list_from_vec(
            vec![Value::Symbol("unquote-splicing".to_string()), inner],
            Value::Nil,
        ));
    }

    if let Some(arg) = match_prefixed_form(sexpr, "quasiquote") {
        let inner = eval_quasiquote(arg, env, depth + 1)?;
        return Ok(list_from_vec(
            vec![Value::Symbol("quasiquote".to_string()), inner],
            Value::Nil,
        ));
    }

    eval_quasiquote_list(sexpr, env, depth)
}

fn eval_quasiquote_list(
    sexpr: &Sexpr,
    env: Rc<RefCell<Env>>,
    depth: usize,
) -> Result<Value, EvalError> {
    let mut items = Vec::new();
    let mut current = sexpr;

    loop {
        match &current.kind {
            SexprKind::Pair(car, cdr) => {
                if depth == 1
                    && let Some(arg) = match_prefixed_form(car, "unquote-splicing")
                {
                    let spliced = eval_unquote_arg(arg, env.clone())?;
                    let mut values = list_to_vec(spliced)?;
                    items.append(&mut values);
                    current = cdr;
                    continue;
                }
                let item = eval_quasiquote(car, env.clone(), depth)?;
                items.push(item);
                current = cdr;
            }
            SexprKind::Nil => {
                return Ok(list_from_vec(items, Value::Nil));
            }
            _ => {
                let tail = eval_quasiquote(current, env, depth)?;
                return Ok(list_from_vec(items, tail));
            }
        }
    }
}

fn eval_quasiquote_vector(
    items: &[Sexpr],
    env: Rc<RefCell<Env>>,
    depth: usize,
) -> Result<Value, EvalError> {
    let mut out = Vec::new();

    for item in items {
        if depth == 1 {
            if let Some(arg) = match_prefixed_form(item, "unquote") {
                out.push(eval_unquote_arg(arg, env.clone())?);
                continue;
            }
            if let Some(arg) = match_prefixed_form(item, "unquote-splicing") {
                let spliced = eval_unquote_arg(arg, env.clone())?;
                match spliced {
                    Value::Vec(values) => out.extend(values),
                    other => {
                        let mut values = list_to_vec(other)?;
                        out.append(&mut values);
                    }
                }
                continue;
            }
        }
        out.push(eval_quasiquote(item, env.clone(), depth)?);
    }

    Ok(Value::Vec(out))
}

fn match_prefixed_form<'a>(sexpr: &'a Sexpr, name: &str) -> Option<&'a Sexpr> {
    let SexprKind::Pair(car, cdr) = &sexpr.kind else {
        return None;
    };
    let SexprKind::Symbol(sym) = &car.kind else {
        return None;
    };
    if sym != name {
        return None;
    }
    let SexprKind::Pair(arg, rest) = &cdr.kind else {
        return None;
    };
    if !matches!(rest.kind, SexprKind::Nil) {
        return None;
    }
    Some(arg)
}

fn eval_unquote_arg(sexpr: &Sexpr, env: Rc<RefCell<Env>>) -> Result<Value, EvalError> {
    let expr = parse_ast(sexpr).map_err(|e| {
        EvalError::Reason(format!(
            "parse error: {} at {}..{}",
            e.message, e.span.start, e.span.end
        ))
    })?;
    eval_ast(&expr, env)
}

fn list_from_vec(items: Vec<Value>, tail: Value) -> Value {
    let mut acc = tail;
    for item in items.into_iter().rev() {
        acc = Value::Pair(Rc::new(item), Rc::new(acc));
    }
    acc
}

fn list_to_vec(value: Value) -> Result<Vec<Value>, EvalError> {
    let mut out = Vec::new();
    let mut current = value;
    loop {
        match current {
            Value::Nil => return Ok(out),
            Value::Pair(car, cdr) => {
                out.push((*car).clone());
                current = (*cdr).clone();
            }
            other => {
                return Err(EvalError::TypeError {
                    expected: "list",
                    got: other.to_string(),
                });
            }
        }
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
    fn eval_let() {
        let values = eval("(let ((x 10) (y 20)) (+ x y))").unwrap();
        assert_eq!(values, vec![int_value(30)]);

        let values = eval("(define x 5) (let ((x 10) (y x)) (+ x y))").unwrap();
        assert_eq!(values, vec![Value::Void, int_value(15)]);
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
        let values = eval("(define lst (cons 1 (cons 2 nil))) (car lst) (cdr lst)").unwrap();
        assert_eq!(values[0], Value::Void);
        assert_eq!(values[1], int_value(1));
        assert_eq!(values[2].to_string(), "(2)");
    }

    #[test]
    fn eval_quote() {
        let values = eval(r#"'a '(1 (2 3) 4) '#(1 2) '#u8(1 2 255) '"hi" '42 '(+ 1 2)"#).unwrap();
        assert_eq!(values[0], Value::Symbol("a".to_string()));
        assert_eq!(values[1].to_string(), "(1 (2 3) 4)");
        assert_eq!(values[2], Value::Vec(vec![int_value(1), int_value(2)]));
        assert_eq!(values[3], Value::ByteVec(vec![1, 2, 255]));
        assert_eq!(values[4], Value::Str("hi".to_string()));
        assert_eq!(values[5], int_value(42));
        assert_eq!(values[6].to_string(), "(+ 1 2)");
    }

    #[test]
    fn eval_quasiquote() {
        let values = eval("`(1 ,(+ 1 2) 4)").unwrap();
        assert_eq!(values[0].to_string(), "(1 3 4)");

        let values = eval("`(1 ,@(cons 2 (cons 3 nil)) 4)").unwrap();
        assert_eq!(values[0].to_string(), "(1 2 3 4)");

        let values = eval("`#(1 ,(+ 2 3) ,@(cons 4 (cons 5 nil)) 6)").unwrap();
        assert_eq!(
            values[0],
            Value::Vec(vec![
                int_value(1),
                int_value(5),
                int_value(4),
                int_value(5),
                int_value(6),
            ])
        );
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
