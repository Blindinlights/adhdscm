use crate::{
    num::Number,
    sexp::{self, Sexpr},
};
#[derive(Debug, Clone)]
pub enum Expr {
    Symbol(String),
    Number(Number),
    If(Box<IfExpr>),
    Let(Box<LetExpr>),
    Lambda(Box<LambdaExpr>),
    Apply(Box<ApplyExpr>),
    Define(Box<DefineExpr>),
}
#[derive(Debug, Clone)]
pub struct IfExpr {
    pub cond: Expr,
    pub then_branch: Expr,
    pub else_branch: Option<Expr>,
}
#[derive(Debug, Clone)]
pub struct DefineExpr {
    pub id: String,
    pub value: Expr,
}
#[derive(Debug, Clone)]
pub struct LetExpr {}
#[derive(Debug, Clone)]
pub struct ApplyExpr {
    pub func: Expr,
    pub args: Vec<Expr>,
}
#[derive(Debug, Clone)]
pub struct LambdaExpr {
    pub args: Vec<String>,
    pub body: Expr,
}

pub fn parse_ast(sexpr: &Sexpr) -> Expr {
    // match sexpr {
    //     Sexpr::Atom(atom) => match atom {
    //         sexp::Atom::Symbol(s) => Expr::Symbol(s.clone()),
    //         sexp::Atom::Number(i) => Expr::Number(i.clone()),
    //         _ => todo!(),
    //     },
    //     Sexpr::List(sexprs) => {
    //         let mut iter = sexprs.iter();
    //         if let Some(first) = iter.next() {
    //             if let Sexpr::Atom(sexp::Atom::Symbol(s)) = first {
    //                 match s.as_str() {
    //                     "if" => {
    //                         let (Some(cond), Some(then_branch)) =
    //                             (iter.next().map(parse_ast), iter.next().map(parse_ast))
    //                         else {
    //                             panic!("syntax error")
    //                         };
    //                         let else_branch = iter.next().map(parse_ast);
    //                         return Expr::If(Box::new(IfExpr {
    //                             cond,
    //                             then_branch,
    //                             else_branch,
    //                         }));
    //                     }
    //                     "define" => {
    //                         let head = iter.next().expect("define no identifier");
    //                         match head {
    //                             Sexpr::Atom(atom) => {
    //                                 if let Atom::Symbol(s) = atom {
    //                                     let id = s.to_owned();
    //                                     let body = parse_ast(iter.next().expect("define no body"));
    //                                     return Expr::Define(Box::new(DefineExpr {
    //                                         id,
    //                                         value: body,
    //                                     }));
    //                                 } else {
    //                                     panic!("expected identifier, found number")
    //                                 }
    //                             }
    //                             Sexpr::List(sexprs) => {
    //                                 let mut lam_iter = sexprs.iter();
    //                                 let Some(Sexpr::Atom(Atom::Symbol(s))) = lam_iter.next() else {
    //                                     panic!("no lambda id")
    //                                 };
    //                                 let args = lam_iter
    //                                     .map(|s| match s {
    //                                         Sexpr::Atom(Atom::Symbol(s)) => s.clone(),
    //                                         _ => panic!("no lambda argument id"),
    //                                     })
    //                                     .collect();
    //                                 let body = iter.next().map(parse_ast).expect("no lambda body");
    //                                 let value = Expr::Lambda(Box::new(LambdaExpr { args, body }));
    //                                 return Expr::Define(Box::new(DefineExpr {
    //                                     id: s.clone(),
    //                                     value,
    //                                 }));
    //                             }
    //                             _ => todo!(),
    //                         }
    //                     }
    //                     "lambda" => {
    //                         let Some(Sexpr::List(ids)) = iter.next() else {
    //                             panic!("no lambda arg id")
    //                         };
    //                         let args = ids
    //                             .iter()
    //                             .map(|s| match s {
    //                                 Sexpr::Atom(Atom::Symbol(id)) => id.clone(),
    //                                 _ => panic!("invalid lambda arg id"),
    //                             })
    //                             .collect();
    //                         let body = iter.next().map(parse_ast).expect("no lambda body");
    //                         return Expr::Lambda(Box::new(LambdaExpr { args, body }));
    //                     }
    //                     _ => {}
    //                 }
    //             }
    //             let func = parse_ast(first);
    //             let args = iter.map(parse_ast).collect();
    //             return Expr::Apply(Box::new(ApplyExpr { func, args }));
    //         }
    //         todo!()
    //     }
    //     _ => todo!(),
    // }
    todo!()
}
#[cfg(test)]
mod tests {
    use crate::{ast::parse_ast, token::lexer};

    #[test]
    fn test_ast() {
        let inputs = [
            "(1)",
            "x",
            "(+ 1 2)",
            "((func) 1 2)",
            "(if (> x 0) 1 1)",
            "(if (if x 1 0) 2 3)",
            "(define x 10)",
            "(define (add a b) (+ a b))",
            "(lambda (x) (+ x x))",
        ];
        // inputs
        //     .into_iter()
        //     .map(lexer)
        //     .map(|v| parse_sexpr(&v))
        //     .flatten()
        //     .map(|e| parse_ast(&e))
        //     .for_each(|e| {
        //         println!("{:?}", e);
        //     });
    }
}
