#[derive(Clone, Debug)]
pub enum Token {
    LParen,
    RParen,
    Plus,
    Minus,
    Star,
    Dash,
    Gt,
    Lt,
    Identifier(String),
    Number(i32),

    Unknown, //TODO:支持更多的token
             // TODO:
             // 2.支持浮点数
}

pub fn lexer(input: &str) -> Vec<Token> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(c) = chars.peek() {
        match c {
            '(' => {
                tokens.push(Token::LParen);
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
            '>' => {
                tokens.push(Token::Gt);
                chars.next();
            }

            '<' => {
                tokens.push(Token::Lt);
                chars.next();
            }
            '0'..='9' => {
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
            c if is_id_start(c) => {
                let mut id_str = String::new();
                while let Some(&ch) = chars.peek() {
                    if ch.is_ascii_alphanumeric() {
                        id_str.push(ch);
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(Token::Identifier(id_str));
            }
            c if c.is_whitespace() => {
                chars.next();
            }
            _ => todo!(),
        }
    }
    tokens
}
fn is_id_start(c: &char) -> bool {
    c.is_ascii_alphabetic()
}
#[cfg(test)]
mod tests {
    use crate::token::lexer;

    #[test]
    fn test_parse() {
        let input = "(add 1 (+ 1 2))";
        let res = lexer(input);
        println!("{:?}", res);
    }
}
