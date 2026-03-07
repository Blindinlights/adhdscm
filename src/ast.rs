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
    Begin(Vec<Expr>),
    Quote(Box<Sexpr>),
    Quasiquote(Box<Sexpr>),
    Unquote(Box<Sexpr>),
    UnquoteSplicing(Box<Sexpr>),
    Char(char),
    Str(String),
    If(Box<IfExpr>),
    Lambda(Box<LambdaExpr>),
    Apply(Box<ApplyExpr>),
    Define(Box<DefineExpr>),
    Set(Box<SetExpr>),
    Vector(Vec<Expr>),
    ByteVec(Vec<u8>),
    Let(Box<LetExpr>),
    LetRec(Box<LetRecExpr>),
    LetStar(Box<LetStarExpr>),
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
pub struct SetExpr {
    pub id: String,
    pub value: Expr,
}
#[derive(Debug, Clone)]
pub struct LetExpr {
    pub base: LetBase,
    pub name: Option<String>,
}
#[derive(Debug, Clone)]
pub struct LetRecExpr(pub LetBase);
#[derive(Debug, Clone)]
pub struct LetStarExpr(pub LetBase);
#[derive(Debug, Clone)]
pub struct LetBase {
    pub bindings: Vec<Binding>,
    pub body: Expr,
}
#[derive(Debug, Clone)]
pub struct Binding {
    pub symbol: String,
    pub init: Expr,
}
#[derive(Debug, Clone)]
pub struct ApplyExpr {
    pub func: Expr,
    pub args: Vec<Expr>,
}
#[derive(Debug, Clone)]
pub struct LambdaExpr {
    pub param: Vec<String>,
    pub body: Expr,
}
use crate::sexp::ParseError;
pub fn parse_ast(sexpr: &Sexpr) -> Result<Expr, ParseError> {
    match &sexpr.kind {
        SexprKind::Pair(car, cdr) => {
            if let SexprKind::Symbol(s) = &car.kind {
                let ret = match s.as_str() {
                    "begin" => parse_begin(cdr),

                    "if" => parse_if(cdr),

                    "let" => parse_let(car, cdr),

                    "letrec" => parse_letrec(car, cdr),

                    "let*" => parse_letstar(car, cdr),

                    "define" => parse_define(car, cdr),

                    "set!" => parse_set(car, cdr),

                    "lambda" => parse_lambda(car, cdr),

                    "quote" => parse_quote(cdr),

                    "unquote" => parse_unquote(cdr),

                    "quasiquote" => parse_quasiquote(cdr),

                    "unquote-splicing" => parse_unquote_splicing(cdr),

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
                let cond = parse_ast(cond)?;
                let then_branch = parse_ast(then_branch)?;
                let else_branch = match &rest.kind {
                    SexprKind::Nil => None,
                    SexprKind::Pair(else_branch, tail) => {
                        if !matches!(tail.kind, SexprKind::Nil) {
                            return Err(ParseError::new(
                                "if expr has too many branches",
                                tail.span,
                            ));
                        }
                        Some(parse_ast(else_branch)?)
                    }
                    _ => {
                        return Err(ParseError::new("if expr missing else branch", rest.span));
                    }
                };
                Ok(Expr::If(Box::new(IfExpr {
                    cond,
                    then_branch,
                    else_branch,
                })))
            }
            _ => Err(ParseError::new("if expr missing then branch", cdr.span)),
        },
        _ => Err(ParseError::new("if expr missing condition", cdr.span)),
    }
}
fn parse_define(car: &Sexpr, cdr: &Sexpr) -> Result<Expr, ParseError> {
    match &cdr.kind {
        SexprKind::Pair(head, body) => match &head.kind {
            SexprKind::Symbol(s) => {
                let id = s.to_owned();
                let body = parse_single_expr(body, "define expects value")?;
                Ok(Expr::Define(Box::new(DefineExpr { id, value: body })))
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
                let body = parse_body(body, "define expects body")?;
                let lambda = Expr::Lambda(Box::new(LambdaExpr { param: args, body }));
                Ok(Expr::Define(Box::new(DefineExpr {
                    id: id.clone(),
                    value: lambda,
                })))
            }
            _ => Err(ParseError::new("define expects body", car.span)),
        },
        _ => Err(ParseError::new("define expects body", car.span)),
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
    let body = parse_body(body, "lambda expects body")?;
    Ok(Expr::Lambda(Box::new(LambdaExpr { param: args, body })))
}

fn parse_set(car: &Sexpr, cdr: &Sexpr) -> Result<Expr, ParseError> {
    let SexprKind::Pair(id, rest) = &cdr.kind else {
        return Err(ParseError::new(
            "set! expects identifier and value",
            car.span,
        ));
    };
    let SexprKind::Symbol(id) = &id.kind else {
        return Err(ParseError::new("set! expects identifier", id.span));
    };
    let value = parse_single_expr(rest, "set! expects value")?;
    Ok(Expr::Set(Box::new(SetExpr {
        id: id.clone(),
        value,
    })))
}

fn parse_let(car: &Sexpr, cdr: &Sexpr) -> Result<Expr, ParseError> {
    let base = parse_let_base(car, cdr)?;
    Ok(Expr::Let(Box::new(LetExpr { base, name: None })))
}
fn parse_letrec(car: &Sexpr, cdr: &Sexpr) -> Result<Expr, ParseError> {
    let base = parse_let_base(car, cdr)?;
    Ok(Expr::LetRec(Box::new(LetRecExpr(base))))
}
fn parse_letstar(car: &Sexpr, cdr: &Sexpr) -> Result<Expr, ParseError> {
    let base = parse_let_base(car, cdr)?;
    Ok(Expr::LetStar(Box::new(LetStarExpr(base))))
}
fn parse_let_base(car: &Sexpr, cdr: &Sexpr) -> Result<LetBase, ParseError> {
    let SexprKind::Pair(bindings_sexp, body_sexp) = &cdr.kind else {
        return Err(ParseError::new("let expects bindings and body", car.span));
    };

    let mut bindings = Vec::new();
    let mut current_binding = bindings_sexp.clone();
    while let SexprKind::Pair(binding, rest) = current_binding.kind {
        let SexprKind::Pair(var_sexp, val_sexp) = &binding.kind else {
            return Err(ParseError::new(
                "invalid binding format in let",
                binding.span,
            ));
        };
        let SexprKind::Symbol(var_name) = &var_sexp.kind else {
            return Err(ParseError::new(
                "expected identifier in let binding",
                var_sexp.span,
            ));
        };
        let SexprKind::Pair(val_expr_sexp, tail) = &val_sexp.kind else {
            return Err(ParseError::new(
                "invalid binding format in let",
                binding.span,
            ));
        };
        if !matches!(tail.kind, SexprKind::Nil) {
            return Err(ParseError::new("binding expects single value", tail.span));
        }

        let binding = Binding {
            symbol: var_name.clone(),
            init: parse_ast(val_expr_sexp)?,
        };
        bindings.push(binding);
        current_binding = rest;
    }
    if !matches!(current_binding.kind, SexprKind::Nil) {
        return Err(ParseError::new(
            "let expects a proper bindings list",
            current_binding.span,
        ));
    }

    let body = parse_body(body_sexp, "let expects body")?;
    let base = LetBase { bindings, body };
    Ok(base)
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
    Ok(Expr::Apply(Box::new(ApplyExpr { func, args })))
}

fn parse_begin(cdr: &Sexpr) -> Result<Expr, ParseError> {
    parse_expr_list(cdr, true, "begin expects a proper list")
}

fn parse_single_expr(cdr: &Sexpr, empty_message: &'static str) -> Result<Expr, ParseError> {
    let SexprKind::Pair(expr, rest) = &cdr.kind else {
        return Err(ParseError::new(empty_message, cdr.span));
    };

    if !matches!(rest.kind, SexprKind::Nil) {
        return Err(ParseError::new("expected a single expression", rest.span));
    }

    parse_ast(expr)
}

fn parse_body(cdr: &Sexpr, empty_message: &'static str) -> Result<Expr, ParseError> {
    parse_expr_list(cdr, false, empty_message)
}

fn parse_expr_list(
    sexpr: &Sexpr,
    allow_empty: bool,
    empty_message: &'static str,
) -> Result<Expr, ParseError> {
    let mut exprs = Vec::new();
    let mut current = sexpr;

    loop {
        match &current.kind {
            SexprKind::Pair(expr, rest) => {
                exprs.push(parse_ast(expr)?);
                current = rest;
            }
            SexprKind::Nil => break,
            _ => {
                return Err(ParseError::new("expected a proper list", current.span));
            }
        }
    }

    if exprs.is_empty() {
        if allow_empty {
            return Ok(Expr::Begin(vec![]));
        }
        return Err(ParseError::new(empty_message, sexpr.span));
    }

    if exprs.len() == 1 {
        Ok(exprs.remove(0))
    } else {
        Ok(Expr::Begin(exprs))
    }
}

fn parse_quote(cdr: &Sexpr) -> Result<Expr, ParseError> {
    let SexprKind::Pair(lit, rest) = &cdr.kind else {
        return Err(ParseError::new("quote expects a single value", cdr.span));
    };

    if !matches!(rest.kind, SexprKind::Nil) {
        return Err(ParseError::new("quote expects a single value", rest.span));
    }

    Ok(Expr::Quote(Box::new((**lit).clone())))
}

fn parse_quasiquote(cdr: &Sexpr) -> Result<Expr, ParseError> {
    let SexprKind::Pair(lit, rest) = &cdr.kind else {
        return Err(ParseError::new(
            "quasiquote expects a single value",
            cdr.span,
        ));
    };

    if !matches!(rest.kind, SexprKind::Nil) {
        return Err(ParseError::new(
            "quasiquote expects a single value",
            rest.span,
        ));
    }

    Ok(Expr::Quasiquote(Box::new((**lit).clone())))
}

fn parse_unquote(cdr: &Sexpr) -> Result<Expr, ParseError> {
    let SexprKind::Pair(lit, rest) = &cdr.kind else {
        return Err(ParseError::new("unquote expects a single value", cdr.span));
    };

    if !matches!(rest.kind, SexprKind::Nil) {
        return Err(ParseError::new("unquote expects a single value", rest.span));
    }

    Ok(Expr::Unquote(Box::new((**lit).clone())))
}

fn parse_unquote_splicing(cdr: &Sexpr) -> Result<Expr, ParseError> {
    let SexprKind::Pair(lit, rest) = &cdr.kind else {
        return Err(ParseError::new(
            "unquote-splicing expects a single value",
            cdr.span,
        ));
    };

    if !matches!(rest.kind, SexprKind::Nil) {
        return Err(ParseError::new(
            "unquote-splicing expects a single value",
            rest.span,
        ));
    }

    Ok(Expr::UnquoteSplicing(Box::new((**lit).clone())))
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
    fn test_apply() {
        let sexpr = parse_one("(cons a b)").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        assert!(matches!(ast, super::Expr::Apply(_)))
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
    fn test_set() {
        let sexpr = parse_one("(set! x 10)").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        let super::Expr::Set(set) = ast else {
            panic!("expected set expr");
        };
        assert_eq!(set.id, "x");
    }

    #[test]
    fn test_begin() {
        let sexpr = parse_one("(begin 1 2 3)").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        let super::Expr::Begin(exprs) = ast else {
            panic!("expected begin expr");
        };
        assert_eq!(exprs.len(), 3);
    }

    #[test]
    fn test_lambda_multiple_body_exprs() {
        let sexpr = parse_one("(lambda (x) (+ x 1) (+ x 2))").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        let super::Expr::Lambda(lambda) = ast else {
            panic!("expected lambda expr");
        };
        assert!(matches!(lambda.body, super::Expr::Begin(_)));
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

    #[test]
    fn test_let() {
        let sexpr = parse_one("(let ((x 1) (y 2)) (+ x y))").unwrap();
        let ast = super::parse_ast(&sexpr).unwrap();
        let super::Expr::Let(let_expr) = ast else {
            panic!("expected let expr");
        };
        assert_eq!(let_expr.base.bindings.len(), 2);
        assert_eq!(let_expr.base.bindings[0].symbol, "x");
        assert_eq!(let_expr.base.bindings[1].symbol, "y");
    }

    #[test]
    fn test_let_requires_proper_binding_list() {
        let sexpr = parse_one("(let ((x 1) . y) x)").unwrap();
        let err = super::parse_ast(&sexpr).unwrap_err();
        assert!(err.message.contains("proper bindings list"));
    }
}
