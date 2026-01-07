use crate::token::TokenKind;

#[derive(Debug, Clone, PartialEq)]
pub enum SExpr {
    Atom(Atom),
    List(Vec<SExpr>),
}
#[derive(Debug, Clone, PartialEq)]
pub enum Atom {
    Symbol(String),
    Number(i32),
    //TODO:
    // Literal,
}

pub fn parse_sexpr(tokens: &[TokenKind]) -> Vec<SExpr> {
    let mut iter = tokens.iter();
    let mut res = Vec::new();
    while let Some(t) = iter.next() {
        let expr = match t {
            TokenKind::LParen => parse_list(&mut iter),
            TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Dash
            | TokenKind::Identifier(_)
            | TokenKind::Number(_) => parse_atom(t),
            _ => todo!(),
        };
        res.push(expr);
    }
    res
}
pub fn parse_atom(tokens: &TokenKind) -> SExpr {
    let atom = match tokens {
        TokenKind::Plus => Atom::Symbol("+".to_string()),
        TokenKind::Minus => Atom::Symbol("-".to_string()),
        TokenKind::Star => Atom::Symbol("*".to_string()),
        TokenKind::Dash => Atom::Symbol("/".to_string()),
        TokenKind::Gt => Atom::Symbol(">".to_string()),
        TokenKind::Lt => Atom::Symbol("<".to_string()),
        TokenKind::Identifier(s) => Atom::Symbol(s.clone()),
        TokenKind::Number(i) => Atom::Number(*i),
        _ => todo!(),
    };

    SExpr::Atom(atom)
}
pub fn parse_list<'a>(it: &mut impl Iterator<Item = &'a TokenKind>) -> SExpr {
    let mut v = Vec::new();
    while let Some(t) = it.next() {
        let s = match t {
            TokenKind::LParen => parse_list(it),
            TokenKind::RParen => break,
            TokenKind::Plus
            | TokenKind::Minus
            | TokenKind::Star
            | TokenKind::Dash
            | TokenKind::Gt
            | TokenKind::Lt
            | TokenKind::Identifier(_)
            | TokenKind::Number(_) => parse_atom(t),
            _ => todo!(),
        };
        v.push(s);
    }
    SExpr::List(v)
}

#[cfg(test)]
mod tests {
    use crate::{sexp::parse_sexpr, token::lexer};

    #[test]
    fn test_sexpr() {
        let inputs = [
            "(1) (2) (3)",
            "1 2 3",
            "(+ 1 2)",
            "foo",
            "(a (b) c (d))",
            "(define x 10)",
            "(+    1     2)",
            "(if (- x 0) 1 0)",
            "(+ (+ 1 2) 2)",
            "(add 2 (+ 1 (add 1 2)))",
        ];
        for i in inputs {
            let tokens = lexer(i);
            let sexpr = parse_sexpr(&tokens);
            println!("{:?}", sexpr);
        }
    }
}
