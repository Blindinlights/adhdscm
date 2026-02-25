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
    Char(char),
    Str(String),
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
            parse_apply(car, cdr)
        }
        SexprKind::Vector(sexprs) => {
            let res: Result<Vec<_>, _> = sexprs.iter().map(parse_ast).collect();
            Ok(Expr::Vector(res?))
        }
        SexprKind::ByteVector(items) => Ok(Expr::ByteVec(items.clone())),
        SexprKind::Symbol(s) => Ok(Expr::Symbol(s.clone())),
        SexprKind::Boolean(b) => Ok(Expr::Boolean(*b)),
        SexprKind::Number(number) => Ok(Expr::Number(number.clone())),
        SexprKind::Char(c) => Ok(Expr::Char(*c)),
        SexprKind::Nil => Ok(Expr::Nil),
        SexprKind::String(s) => Ok(Expr::Str(s.clone())),
        #[allow(unreachable_patterns)]
        _ => Err(ParseError::new("unsupported expression", sexpr.span)),
    }
}
fn parse_if(cdr: &Sexpr) -> Result<Expr, ParseError> {
    match &cdr.kind {
        SexprKind::Pair(cond, branch) => match &branch.kind {
            SexprKind::Pair(then_branch, rest) => {
                let cond = parse_ast(&cond)?;
                let then_branch = parse_ast(&then_branch)?;
                let else_branch = match &rest.kind {
                    SexprKind::Nil => None,
                    SexprKind::Pair(else_branch, tail) => {
                        if !matches!(tail.kind, SexprKind::Nil) {
                            return Err(ParseError::new(
                                "if expr has too many branches",
                                tail.span,
                            ));
                        }
                        Some(parse_ast(&else_branch)?)
                    }
                    _ => {
                        return Err(ParseError::new("if expr missing else branch", rest.span));
                    }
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
                let body = match &body.kind {
                    SexprKind::Pair(expr, tail) => {
                        if !matches!(tail.kind, SexprKind::Nil) {
                            return Err(ParseError::new("define expects single value", tail.span));
                        }
                        parse_ast(&expr)?
                    }
                    _ => {
                        return Err(ParseError::new("define expects value", body.span));
                    }
                };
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
                let body = match &body.kind {
                    SexprKind::Pair(expr, tail) => {
                        if !matches!(tail.kind, SexprKind::Nil) {
                            return Err(ParseError::new("define expects single body", tail.span));
                        }
                        parse_ast(&expr)?
                    }
                    _ => {
                        return Err(ParseError::new("define expects body", body.span));
                    }
                };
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
    let body = match &body.kind {
        SexprKind::Pair(expr, tail) => {
            if !matches!(tail.kind, SexprKind::Nil) {
                return Err(ParseError::new("lambda expects single body", tail.span));
            }
            parse_ast(&expr)?
        }
        _ => {
            return Err(ParseError::new("lambda expects body", body.span));
        }
    };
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
    if !matches!(m.kind, SexprKind::Nil) {
        return Err(ParseError::new("apply expects a proper list", m.span));
    }
    return Ok(Expr::Apply(Box::new(ApplyExpr { func, args })));
}

#[cfg(test)]
mod tests {
    use crate::lexer::Lexer;
    use crate::sexp::Reader;

    fn parse_one(src: &str) -> Result<crate::sexp::Sexpr, String> {
        let tokens: Vec<_> = Lexer::new(src).collect();
        let mut reader = Reader::new(src, &tokens);
        let mut exprs = reader.read_all().map_err(|e| e.message)?;
        if exprs.len() != 1 {
            return Err(format!("expected 1 expression, got {}", exprs.len()));
        }
        Ok(exprs.remove(0))
    }

    #[test]
    fn test_if_with_else() {
        let sexpr = parse_one("(if (> x 0) 1 2)").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        assert!(matches!(ast, super::Expr::If(_)));
    }

    #[test]
    fn test_if_without_else() {
        let sexpr = parse_one("(if (> x 0) 1)").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        let super::Expr::If(if_expr) = ast else {
            panic!("expected if expr");
        };
        assert!(if_expr.else_branch.is_none());
    }

    #[test]
    fn test_define_value() {
        let sexpr = parse_one("(define x 10)").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        let super::Expr::Define(def) = ast else {
            panic!("expected define expr");
        };
        assert_eq!(def.id, "x");
    }

    #[test]
    fn test_define_function() {
        let sexpr = parse_one("(define (add a b) (+ a b))").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        let super::Expr::Define(def) = ast else {
            panic!("expected define expr");
        };
        assert!(matches!(def.value, super::Expr::Lambda(_)));
    }

    #[test]
    fn test_lambda() {
        let sexpr = parse_one("(lambda (x) (+ x x))").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        assert!(matches!(ast, super::Expr::Lambda(_)));
    }

    #[test]
    fn test_char_literal() {
        let sexpr = parse_one("#\\a").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        let super::Expr::Char(c) = ast else {
            panic!("expected char expr");
        };
        assert_eq!(c, 'a');
    }

    #[test]
    fn test_string_literal() {
        let sexpr = parse_one("\"hello\"").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        let super::Expr::Str(s) = ast else {
            panic!("expected string expr");
        };
        assert_eq!(s, "hello");
    }

    #[test]
    fn test_apply_requires_proper_list() {
        let sexpr = parse_one("(f . x)").unwrap();
        let err = super::parse_ast(&sexpr).unwrap_err();
        assert!(err.message.contains("proper list"));
    }
}
