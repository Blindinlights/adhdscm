use std::str::Chars;

use crate::token::Span;
use crate::token::Token;

fn is_special_init(c: char) -> bool {
    matches!(
        c,
        '!' | '$' | '%' | '&' | '*' | '/' | '<' | ':' | '=' | '>' | '?' | '_' | '^' | '~'
    )
}
fn is_delimiter(c: char) -> bool {
    c.is_whitespace() || matches!(c, '(' | ')' | '"' | ';' | '\'' | '`' | ',')
}

fn is_initial(c: char) -> bool {
    c.is_ascii_alphabetic() || is_special_init(c)
}
fn is_subsequent(c: char) -> bool {
    is_initial(c) || c.is_ascii_digit() || is_special_subsequent(c)
}
fn is_explicit_sign(c: char) -> bool {
    matches!(c, '+' | '-')
}
fn is_special_subsequent(c: char) -> bool {
    matches!(c, '.' | '@') || is_explicit_sign(c)
}
// fn is_sign_subsequent(c: char) -> bool {
//     is_initial(c) || is_explicit_sign(c) || matches!(c, '@')
// }
fn is_whitespace(c: char) -> bool {
    c.is_whitespace()
}
pub struct Lexer<'a> {
    chars: Chars<'a>,
    src_len: usize,
    token_start: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(src: &'a str) -> Self {
        Self {
            chars: src.chars(),
            src_len: src.len(),
            token_start: 0,
        }
    }

    pub fn as_str(&self) -> &'a str {
        self.chars.as_str()
    }
}
impl Lexer<'_> {
    #[inline]
    pub fn pos(&self) -> usize {
        self.src_len - self.chars.as_str().len()
    }

    #[inline]
    fn begin_token(&mut self) {
        self.token_start = self.pos();
    }

    #[inline]
    fn end_span(&self) -> Span {
        Span {
            start: self.token_start,
            end: self.pos(),
        }
    }

    pub fn eat_while(&mut self, f: fn(char) -> bool) {
        while let Some(c) = self.first() {
            if f(c) {
                self.bump();
            } else {
                break;
            }
        }
    }
    pub fn bump(&mut self) -> Option<char> {
        self.chars.next()
    }
    pub fn first(&self) -> Option<char> {
        let mut it = self.chars.clone();
        it.next()
    }
    pub fn second(&self) -> Option<char> {
        let mut it = self.chars.clone();
        it.next();
        it.next()
    }
    pub fn third(&self) -> Option<char> {
        let mut it = self.chars.clone();
        it.next();
        it.next();
        it.next()
    }
    pub fn whitespace(&mut self) {
        self.eat_while(is_whitespace);
    }
    pub fn line_comment(&mut self) {
        self.eat_while(|c| c != '\n' && c != '\r');
    }
    pub fn literal(&mut self) {
        self.eat_while(|c| {
            return !is_delimiter(c);
        });
    }
    pub fn string(&mut self) -> bool {
        while let Some(c) = self.bump() {
            if c == '\\' {
                if let Some(q) = self.bump() {
                    if q == '\"' {
                        continue;
                    }
                }
            }
            if c == '\"' {
                return true;
            }
        }
        false
    }
}
use crate::token::TokenKind::*;
impl Iterator for Lexer<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.begin_token();
        let first_char = self.bump()?;
        let kind = match first_char {
            c if c.is_whitespace() => {
                self.whitespace();
                Whitespace
            }
            '(' => OpenParen,
            ')' => CloseParen,
            '\'' => Quote,
            '`' => Quasiquote,
            '.' => match self.first() {
                None => Dot,
                Some(c) if is_delimiter(c) => Dot,
                _ => {
                    self.literal();
                    Literal
                }
            },
            '\"' => {
                let terminated = self.string();
                StringLit { terminated }
            }
            '#' => match (self.first(), self.second(), self.third()) {
                (Some('('), _, _) => {
                    self.bump();
                    OpenVector
                }
                (Some('u'), Some('8'), Some('(')) => {
                    self.bump();
                    self.bump();
                    self.bump();
                    OpenByteVector
                }
                _ => {
                    self.literal();
                    Literal
                }
            },
            ';' => {
                self.line_comment();
                Comment
            }
            ',' => match self.first() {
                Some('@') => {
                    self.bump();
                    UnquoteSplicing
                }
                _ => Unquote,
            },
            c if c.is_ascii_digit() || is_explicit_sign(c) => {
                if is_explicit_sign(c) {
                    match self.first() {
                        None => Identifier,
                        Some(n) if n == 'i' || n == 'I' => match self.second() {
                            None => {
                                self.literal();
                                Literal
                            }
                            Some(s) if is_delimiter(s) => {
                                self.literal();
                                Literal
                            }
                            _ => {
                                self.eat_while(is_subsequent);
                                Identifier
                            }
                        },
                        Some(n) if is_delimiter(n) => Identifier,
                        Some(n) if is_initial(n) => {
                            self.eat_while(is_subsequent);
                            Identifier
                        }
                        _ => {
                            self.literal();
                            Literal
                        }
                    }
                } else {
                    self.literal();
                    Literal
                }
            }
            c if is_initial(c) => {
                self.eat_while(is_subsequent);
                Identifier
            }
            _ => Unknown,
        };
        let span = self.end_span();
        Some(Token { span, kind })
    }
}
