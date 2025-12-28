use std::{cell::RefCell, rc::Rc};

use crate::{
    ast::{ApplyExpr, DefineExpr, Expr, IfExpr, LambdaExpr, parse_ast},
    env::Env,
    eval::builtins::builtins,
    sexp::{self, parse_sexpr},
    token::lexer,
    value::{Closure, Value},
};

pub fn eval_ast(expr: &Expr, env: Rc<RefCell<Env>>) -> Value {
    match expr {
        Expr::Symbol(s) => env.as_ref().borrow().get(&s).expect("Unkown symbol"),
        Expr::Number(i) => Value::Number(*i),
        Expr::If(if_expr) => {
            let IfExpr {
                cond,
                then_branch,
                else_branch,
            } = &**if_expr;
            match eval_ast(cond, env.clone()) {
                Value::Boolean(false) => {
                    if let Some(else_branch) = else_branch {
                        eval_ast(else_branch, env)
                    } else {
                        Value::Void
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
            Value::Closure(closure)
        }
        Expr::Apply(apply_expr) => {
            let ApplyExpr { func, args } = &**apply_expr;
            let func = eval_ast(func, env.clone());
            let args_value = args
                .iter()
                .map(|e| eval_ast(e, env.clone()))
                .collect::<Vec<_>>();
            match func {
                Value::Closure(c) => {
                    let Closure { params, body, env } = c;
                    let env = Env::new(Some(env.clone()));
                    params
                        .iter()
                        .zip(args_value.into_iter())
                        .for_each(|(p, a)| {
                            env.as_ref().borrow_mut().insert(p.to_string(), a);
                        });
                    return eval_ast(&body, env);
                }
                Value::Builtin(f) => f(args_value),
                _ => panic!("not a function"),
            }
        }
        Expr::Define(define_expr) => {
            let DefineExpr { id, value } = &**define_expr;
            let v = eval_ast(value, env.clone());
            env.as_ref().borrow_mut().insert(id.clone(), v);

            Value::Void
        }
    }
}
pub fn eval(input: &str) -> Vec<Value> {
    let tokens = lexer(input);
    let sexp = parse_sexpr(&tokens);
    let default_env = Env::new(None);
    builtins().into_iter().for_each(|(k, v)| {
        default_env
            .as_ref()
            .borrow_mut()
            .insert(k, Value::Builtin(v));
    });
    sexp.iter()
        .map(parse_ast)
        .map(|expr| eval_ast(&expr, default_env.clone()))
        .collect()
}
mod builtins {
    use crate::value::Value;

    fn add(v: Vec<Value>) -> Value {
        let res = v
            .iter()
            .map(|v| match v {
                Value::Number(i) => *i,
                _ => panic!("value unsupport"),
            })
            .fold(0, |acc, x| acc + x);
        Value::Number(res)
    }
    fn sub(v: Vec<Value>) -> Value {
        let mut args = v.iter().map(|v| match v {
            Value::Number(i) => *i,
            _ => panic!("value unsupport"),
        });
        if args.len() < 1 {
            panic!(" '-' expect at least one argument")
        }
        let first = args.next().unwrap();
        if args.len() == 1 {
            return Value::Number(-first);
        }

        let res = args.fold(first, |acc, x| acc - x);
        Value::Number(res)
    }
    fn mul(v: Vec<Value>) -> Value {
        let res = v
            .iter()
            .map(|v| match v {
                Value::Number(i) => *i,
                _ => panic!("value unsupport"),
            })
            .fold(1, |acc, x| acc * x);
        Value::Number(res)
    }
    fn div(v: Vec<Value>) -> Value {
        let mut args = v.iter().map(|v| match v {
            Value::Number(i) => *i,
            _ => panic!("value unsupport"),
        });
        if args.len() < 1 {
            panic!(" '/' expect at least one argument")
        }
        let first = args.next().unwrap();
        if args.len() == 1 {
            return Value::Number(1 / first);
        }

        let res = args.fold(first, |acc, x| acc / x);
        Value::Number(res)
    }

    pub fn builtins() -> Vec<(String, fn(Vec<Value>) -> Value)> {
        vec![
            ("+".to_string(), add),
            ("-".to_string(), sub),
            ("*".to_string(), mul),
            ("/".to_string(), div),
        ]
    }
}
#[cfg(test)]
mod tests {
    use crate::eval::eval;

    #[test]
    fn test_eval() {
        let inputs = [
            "(+ 1 2)",
            "(define (add a b) (+ a b)) (add 1 2)",
            "((lambda (x) (* x x)) 5)",
        ];
        inputs.map(eval).iter().for_each(|v| {
            println!("{:?}", v);
        });
    }
}
