use crate::lexer::Lexer;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub start: usize, // byte offset
    pub end: usize,   // byte offset, exclusive
}
impl Span {
    pub fn len(&self) -> usize {
        self.end - self.start
    }
    pub fn is_empty(&self) -> bool {
        self.end == self.start
    }
}

pub struct Source {
    pub name: String,
    pub text: String,
    line_starts: Vec<usize>,
}
impl Source {
    pub fn new(name: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        let mut line_starts = vec![0];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i + 1);
            }
        }
        Self {
            name: name.into(),
            text,
            line_starts,
        }
    }
    pub fn line_col(&self, byte_pos: usize) -> (usize, usize) {
        let line_idx = match self.line_starts.binary_search(&byte_pos) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let line_start = self.line_starts[line_idx];
        let line_no = line_idx + 1;
        let col_no = self.text[line_start..byte_pos].chars().count() + 1;
        (line_no, col_no)
    }
    pub fn line_text(&self, line_no_1based: usize) -> &str {
        let idx = line_no_1based - 1;
        let start = self.line_starts[idx];
        let end = self
            .line_starts
            .get(idx + 1)
            .copied()
            .unwrap_or(self.text.len());
        self.text[start..end].trim_end_matches('\n')
    }
}

#[derive(Clone, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub enum TokenKind {
    OpenParen,
    CloseParen,
    OpenVector,
    OpenByteVector,
    Dot,
    Quote,
    Quasiquote,
    Unquote,
    UnquoteSplicing,
    Identifier,
    Literal,
    StringLit { terminated: bool },
    Comment,
    Whitespace,

    Unknown,
}

pub fn lexer(input: &str) -> Vec<Token> {
    Lexer::new(input).collect()
}

#[cfg(test)]
mod tests {
    use crate::token::lexer;

    #[test]
    fn test_lexer() {
        let input = [
            "()",
            r#" "abcdefgqweqwe\\\"" "#,
            "123",
            "#b10",
            "#o12345670",
            "#x1234567890abcd",
            "#d1234567890",
            "#x#e123",
            "(add 1 2)",
            "eq?",
            "null?",
            "(define (add a b) (+ a (* 2 b)))",
        ];
        input.into_iter().map(lexer).for_each(|tokens| {
            println!("{:?}", tokens);
        });
    }
}
