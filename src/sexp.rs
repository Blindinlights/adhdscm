use crate::token::Token;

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

pub fn parse_sexpr(tokens: &[Token]) -> Vec<SExpr> {
    let mut iter = tokens.iter();
    let mut res = Vec::new();
    loop {
        let expr = if let Some(t) = iter.next() {
            match t {
                Token::LRaren => parse_list(&mut iter),
                Token::Plus
                | Token::Minus
                | Token::Star
                | Token::Dash
                | Token::Identifier(_)
                | Token::Number(_) => parse_atom(t),
                _ => todo!(),
            }
        } else {
            break;
        };
        res.push(expr);
    }
    res
}
pub fn parse_atom(tokens: &Token) -> SExpr {
    let atom = match tokens {
        Token::Plus => Atom::Symbol("+".to_string()),
        Token::Minus => Atom::Symbol("-".to_string()),
        Token::Star => Atom::Symbol("*".to_string()),
        Token::Dash => Atom::Symbol("/".to_string()),
        Token::Gt => Atom::Symbol(">".to_string()),
        Token::Lt => Atom::Symbol("<".to_string()),
        Token::Identifier(s) => Atom::Symbol(s.clone()),
        Token::Number(i) => Atom::Number(*i),
        _ => todo!(),
    };

    SExpr::Atom(atom)
}
pub fn parse_list<'a>(it: &mut impl Iterator<Item = &'a Token>) -> SExpr {
    let mut v = Vec::new();
    while let Some(t) = it.next() {
        let s = match t {
            Token::LRaren => parse_list(it),
            Token::RParen => break,
            Token::Plus
            | Token::Minus
            | Token::Star
            | Token::Dash
            | Token::Gt
            | Token::Lt
            | Token::Identifier(_)
            | Token::Number(_) => parse_atom(t),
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
