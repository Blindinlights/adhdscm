use std::{cell::RefCell, rc::Rc};

use crate::{
    ast::{ApplyExpr, DefineExpr, Expr, IfExpr, LambdaExpr, parse_ast},
    env::Env,
    token::lexer,
    value::{Closure, Value},
};
fn print_env(env: Rc<RefCell<Env>>) {
    for i in &env.as_ref().borrow().vars {
        println!("key:{},v:{:?}", i.0, i.1);
    }
}
pub fn eval_ast(expr: &Expr, env: Rc<RefCell<Env>>) -> Value {
    match expr {
        Expr::Symbol(n) if n == "nil" => Value::Nil,
        Expr::Symbol(s) => env
            .as_ref()
            .borrow()
            .get(&s)
            .expect(&format!("Unkown symbol:{}", s)),
        Expr::Number(i) => Value::Number(i.clone()),
        Expr::Str(s) => Value::Str(s.clone()),
        Expr::Char(c) => Value::Char(*c),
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
                // .map(|v| {
                //     println!("argu value:{}", v);
                //     v
                // })
                .collect::<Vec<_>>();
            match func {
                Value::Closure(c) => {
                    let Closure { params, body, env } = c;
                    // println!("params:{:?}\n body:{:?}", params, body);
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
        _ => todo!(),
    }
}
pub fn eval(input: &str) -> Vec<Value> {
    let tokens = lexer(input);
    // let sexp = parse_sexpr(&tokens);
    // let default_env = Env::new(None);
    // builtins().into_iter().for_each(|(k, v)| {
    //     default_env
    //         .as_ref()
    //         .borrow_mut()
    //         .insert(k, Value::Builtin(v));
    // });
    // sexp.iter()
    //     .map(parse_ast)
    //     // .map(|expr| {
    //     //     println!("Ast:{:?}", expr);
    //     //     expr
    //     // })
    //     .map(|expr| eval_ast(&expr, default_env.clone()))
    //     .collect()
    todo!()
}
mod builtins {
    use std::rc::Rc;

    use crate::{num::Number, value::Value};

    fn add(v: Vec<Value>) -> Value {
        let res = v
            .into_iter()
            .map(|v| match v {
                Value::Number(i) => i,
                _ => panic!("value unsupport"),
            })
            .fold(Number::zero(), |acc, x| acc + x);
        Value::Number(res)
    }
    fn sub(v: Vec<Value>) -> Value {
        let mut args = v.into_iter().map(|v| match v {
            Value::Number(i) => i,
            _ => panic!("value unsupport"),
        });
        if args.len() < 1 {
            panic!(" '-' expect at least one argument")
        }
        let first = args.next().unwrap();
        if args.len() == 0 {
            return Value::Number(first.neg());
        }

        let res = args.fold(first, |acc, x| acc - x);
        Value::Number(res)
    }
    fn mul(v: Vec<Value>) -> Value {
        let res = v
            .into_iter()
            .map(|v| match v {
                Value::Number(i) => i,
                _ => panic!("value unsupport"),
            })
            .fold(Number::one(), |acc, x| acc * x);
        Value::Number(res)
    }
    fn div(v: Vec<Value>) -> Value {
        let mut args = v.into_iter().map(|v| match v {
            Value::Number(i) => i,
            _ => panic!("value unsupport"),
        });
        if args.len() < 1 {
            panic!(" '/' expect at least one argument")
        }
        let first = args.next().unwrap();
        if args.len() == 0 {
            return Value::Number(Number::one() / first);
        }

        let res = args.fold(first, |acc, x| acc / x);
        Value::Number(res)
    }
    fn gt(v: Vec<Value>) -> Value {
        if v.len() != 2 {
            panic!(" invalid argument number")
        }
        match (&v[0], &v[1]) {
            (Value::Number(a), Value::Number(b)) => return Value::Boolean(a > b),
            _ => panic!(" unsupport operation"),
        }
    }

    fn lt(v: Vec<Value>) -> Value {
        if v.len() != 2 {
            panic!(" invalid argument number")
        }
        match (&v[0], &v[1]) {
            (Value::Number(a), Value::Number(b)) => return Value::Boolean(a < b),
            _ => panic!(" unsupport operation"),
        }
    }
    fn cons(v: Vec<Value>) -> Value {
        if v.len() != 2 {
            panic!(" invalid argument number")
        }
        let (car, cdr) = (Rc::new(v[0].clone()), Rc::new(v[1].clone()));
        Value::Pair(car, cdr)
    }
    fn car(v: Vec<Value>) -> Value {
        if v.len() != 1 {
            panic!("invalid argument number");
        }
        let v = v[0].clone();
        match &v {
            Value::Pair(car, _) => {
                return car.as_ref().clone();
            }
            v => {
                eprintln!("{:?}", v);
                panic!()
            }
        }
    }
    fn cdr(v: Vec<Value>) -> Value {
        if v.len() != 1 {
            panic!("invalid argument number");
        }
        let v = v[0].clone();
        match &v {
            Value::Pair(_, cdr) => {
                return cdr.as_ref().clone();
            }

            v => {
                eprintln!("{:?}", v);
                panic!()
            }
        }
    }
    fn eq(v: Vec<Value>) -> Value {
        if v.len() != 2 {
            panic!("")
        }
        return Value::Boolean(v[0] == v[1]);
    }
    pub fn builtins() -> Vec<(String, fn(Vec<Value>) -> Value)> {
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
    use crate::eval::eval;

    #[test]
    fn test_eval() {
        let inputs = [
            // "(+ 1 2)",
            // "(- 5 1)",
            // "(- 4 1)",
            // "(- 3 1)",
            // "(- 2 1)",
            // "(define (add a b) (+ a b)) (add 1 2)",
            // "((lambda (x) (* x x)) 5)",
            // r#"(define fact
            //   (lambda (n)
            //     (if (< n 1)
            //         1
            //         (* n (fact (- n 1))))))

            // (fact 5)"#,
            // "(define lst (cons 1 2)) lst",
            // "(define lst (cons 1 2)) (car lst)",
            // "(car (cons 1 2))"
            "(define map
              (lambda (func lst)
                (if (eq lst nil)
                    nil
                    (cons (func (car lst))
                          (map func (cdr lst))))))
             (define lst (cons 5 (cons 2 nil)))
             (define (f x) (* x x))
             (map f lst)",
        ];
        inputs.map(eval).iter().for_each(|v| {
            for v in v {
                print!("{},", v);
            }
            println!()
        });
    }
}
