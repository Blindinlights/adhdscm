use std::str::Chars;

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub len: usize,
}

#[derive(Clone, Debug)]
pub enum TokenKind {
    LParen,
    RParen,
    Plus,
    Minus,
    Star,
    Dash,
    Gt,
    Lt,
    Identifier(String),
    Literal(Literal),
    Number(i32),

    Unknown, //TODO:支持更多的token
             // TODO:
             // 2.支持浮点数
}
#[derive(Clone, Debug)]
pub enum Literal {
    Int,
    Real,
    Complex,

    Boolean,
    String,
    Char,
    Vector,
    ByteVector,
}
pub fn lexer(input: &str) -> Vec<TokenKind> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::new();
    while let Some(c) = chars.peek() {
        match c {
            '#' => {}
            '(' => {
                tokens.push(TokenKind::LParen);
                chars.next();
            }
            ')' => {
                tokens.push(TokenKind::RParen);
                chars.next();
            }
            '+' => {
                tokens.push(TokenKind::Plus);
                chars.next();
            }
            '-' => {
                tokens.push(TokenKind::Minus);
                chars.next();
            }
            '*' => {
                tokens.push(TokenKind::Star);
                chars.next();
            }
            '/' => {
                tokens.push(TokenKind::Dash);
                chars.next();
            }
            '>' => {
                tokens.push(TokenKind::Gt);
                chars.next();
            }

            '<' => {
                tokens.push(TokenKind::Lt);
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
                tokens.push(TokenKind::Number(num_str.parse().unwrap()));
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
                tokens.push(TokenKind::Identifier(id_str));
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
pub struct Lexer<'a> {
    chars: Chars<'a>,
    len_remaining: usize,
}
const EOF_CHAR: char = '\0';
impl Lexer<'_> {}
impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Lexer<'a> {
        Lexer {
            chars: input.chars(),
            len_remaining: input.len(),
        }
    }
    pub fn as_str(&self) -> &'a str {
        self.chars.as_str()
    }
    pub fn first(&self) -> char {
        self.chars.clone().next().unwrap_or(EOF_CHAR)
    }
    pub fn eat_while(&self, f: fn(char) -> bool) {}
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
