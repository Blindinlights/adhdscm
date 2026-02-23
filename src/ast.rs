use crate::{
    num::Number,
    sexp::{Sexpr, SexprKind},
};
#[derive(Debug, Clone)]
pub enum Expr {
    Nil,
    Symbol(String),
    Boolean(bool),
    Number(Number),
    If(Box<IfExpr>),
    Let(Box<LetExpr>),
    Lambda(Box<LambdaExpr>),
    Apply(Box<ApplyExpr>),
    Define(Box<DefineExpr>),
    Vector(Vec<Expr>),
    ByteVec(Vec<u8>),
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
use crate::sexp::ParseError;
pub fn parse_ast(sexpr: &Sexpr) -> Result<Expr, ParseError> {
    match &sexpr.kind {
        SexprKind::Pair(car, cdr) => {
            if let SexprKind::Symbol(s) = &car.kind {
                let ret = match s.as_str() {
                    "if" => parse_if(cdr),

                    "define" => parse_define(car, cdr),

                    "lambda" => parse_lambda(car, cdr),

                    _ => parse_apply(car, cdr),
                };
                return ret;
            }
            todo!()
        }
        SexprKind::Vector(sexprs) => {
            let res: Result<Vec<_>, _> = sexprs.iter().map(parse_ast).collect();
            Ok(Expr::Vector(res?))
        }
        SexprKind::ByteVector(items) => Ok(Expr::ByteVec(items.clone())),
        SexprKind::Symbol(s) => Ok(Expr::Symbol(s.clone())),
        SexprKind::Boolean(b) => Ok(Expr::Boolean(*b)),
        SexprKind::Number(number) => Ok(Expr::Number(number.clone())),
        SexprKind::Char(_) => todo!(),
        SexprKind::Nil => todo!(),
        SexprKind::String(_) => todo!(),
        _ => todo!(),
    }
}
fn parse_if(cdr: &Sexpr) -> Result<Expr, ParseError> {
    match &cdr.kind {
        SexprKind::Pair(cond, branch) => match &branch.kind {
            SexprKind::Pair(then_branch, else_branch) => {
                let cond = parse_ast(&cond)?;
                let then_branch = parse_ast(&then_branch)?;
                let else_branch = parse_ast(&else_branch)?;
                let else_branch = if matches!(else_branch, Expr::Nil) {
                    None
                } else {
                    Some(else_branch)
                };
                return Ok(Expr::If(Box::new(IfExpr {
                    cond,
                    then_branch,
                    else_branch,
                })));
            }
            _ => {
                return Err(ParseError::new("if expr missing then branch", cdr.span));
            }
        },
        _ => {
            return Err(ParseError::new("if expr missing condition", cdr.span));
        }
    }
}
fn parse_define(car: &Sexpr, cdr: &Sexpr) -> Result<Expr, ParseError> {
    match &cdr.kind {
        SexprKind::Pair(head, body) => match &head.kind {
            SexprKind::Symbol(s) => {
                let id = s.to_owned();
                let body = parse_ast(&body)?;
                return Ok(Expr::Define(Box::new(DefineExpr { id, value: body })));
            }
            SexprKind::Pair(id, args) => {
                let SexprKind::Symbol(id) = &id.kind else {
                    return Err(ParseError::new(
                        "define statement expect an identifier",
                        car.span,
                    ));
                };
                let args = args
                    .clone()
                    .to_list()
                    .into_iter()
                    .map(|s| match s.kind {
                        SexprKind::Symbol(s) => Ok(s),
                        _ => Err(ParseError::new("lambds expects identifier", s.span)),
                    })
                    .collect::<Result<Vec<String>, ParseError>>()?;
                let body = parse_ast(&body)?;
                let lambda = Expr::Lambda(Box::new(LambdaExpr { args, body }));
                return Ok(Expr::Define(Box::new(DefineExpr {
                    id: id.clone(),
                    value: lambda,
                })));
            }
            _ => {
                return Err(ParseError::new("define expects body", car.span));
            }
        },
        _ => {
            return Err(ParseError::new("define expects body", car.span));
        }
    }
}

fn parse_lambda(car: &Sexpr, cdr: &Sexpr) -> Result<Expr, ParseError> {
    let SexprKind::Pair(args, body) = &cdr.kind else {
        return Err(ParseError::new("lambda expects body", car.span));
    };
    let args = args
        .clone()
        .to_list()
        .into_iter()
        .map(|s| match s.kind {
            SexprKind::Symbol(id) => Ok(id),
            _ => Err(ParseError::new("lambds expects identifier", s.span)),
        })
        .collect::<Result<Vec<String>, ParseError>>()?;
    let body = parse_ast(&body)?;
    return Ok(Expr::Lambda(Box::new(LambdaExpr { args, body })));
}

fn parse_apply(car: &Sexpr, cdr: &Sexpr) -> Result<Expr, ParseError> {
    let func = parse_ast(car)?;
    let mut args = vec![];
    let mut m = cdr;
    while let SexprKind::Pair(car, cdr) = &m.kind {
        let car = parse_ast(car)?;
        args.push(car);
        m = cdr;
    }
    return Ok(Expr::Apply(Box::new(ApplyExpr { func, args })));
}

#[cfg(test)]
mod tests {
    // use crate::{ast::parse_ast, token::lexer};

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
