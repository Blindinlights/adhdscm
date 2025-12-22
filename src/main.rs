use std::char;

fn main() {
    println!("Hello, world!");
}
#[derive(Clone, Debug)]
pub enum Token {
    LRaren,
    RParen,
    Plus,
    Minus,
    Star,
    Dash,
    Number(i32),

    Unknow, //TODO:支持更多的token
            // TODO:
            // 1.支持多位数字
            // 2.支持浮点数
}
fn lexer(input: &str) -> Vec<Token> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(c) = chars.peek() {
        match c {
            '(' => {
                tokens.push(Token::LRaren);
                chars.next();
            }
            ')' => {
                tokens.push(Token::RParen);
                chars.next();
            }
            '+' => {
                tokens.push(Token::Plus);
                chars.next();
            }
            '-' => {
                tokens.push(Token::Minus);
                chars.next();
            }
            '*' => {
                tokens.push(Token::Star);
                chars.next();
            }
            '/' => {
                tokens.push(Token::Dash);
                chars.next();
            }
            '0'..'9' => {
                let mut num_str = String::new();
                while let Some(&ch) = chars.peek() {
                    if ch.is_ascii_digit() {
                        num_str.push(ch);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Number(num_str.parse().unwrap()));
            }
            c if c.is_whitespace() => {
                chars.next();
            }
            _ => todo!(),
        }
    }
    tokens
}
fn parse(tokens: Vec<Token>) -> (Token, Token, Token) {
    (tokens[1].clone(), tokens[2].clone(), tokens[3].clone())
}
fn eval_expr(op: Token, arg1: Token, arg2: Token) -> Token {
    match op {
        Token::Plus => match (arg1, arg2) {
            (Token::Number(a), Token::Number(b)) => Token::Number(a + b),
            _ => panic!("unvalid number"),
        },
        Token::Minus => match (arg1, arg2) {
            (Token::Number(a), Token::Number(b)) => Token::Number(a - b),
            _ => panic!("unvalid number"),
        },
        Token::Star => match (arg1, arg2) {
            (Token::Number(a), Token::Number(b)) => Token::Number(a * b),
            _ => panic!("unvalid number"),
        },
        Token::Dash => match (arg1, arg2) {
            (Token::Number(a), Token::Number(b)) => Token::Number(a / b),
            _ => panic!("unvalid number"),
        },
        _ => panic!("Unsupported op"),
    }
}
fn eval(input: &str) {
    let tokens = lexer(input);
    let (op, a, b) = parse(tokens);
    let res = eval_expr(op, a, b);
    println!("eval: {:?}", res);
}
#[cfg(test)]
mod tests {
    use crate::eval;

    #[test]
    fn test_plus() {
        let input = "(+ 112 222)";
        eval(input);
    }
    #[test]
    fn test_minus() {
        let input = "(- 112 222)";
        eval(input);
    }
    #[test]
    fn test_mul() {
        let input = "(* 112 222)";
        eval(input);
    }
    #[test]
    fn test_div() {
        let input = "(/ 112 222)";
        eval(input);
    }
}
