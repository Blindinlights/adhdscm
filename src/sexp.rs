use std::char;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{Num, One, ToPrimitive, Zero};

use crate::{
    num::{ExactReal, Number, Real},
    token::{Span, Token, TokenKind},
};

#[derive(Clone, Debug)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl ParseError {
    pub fn new(message: impl Into<String>, span: Span) -> Self {
        Self {
            message: message.into(),
            span,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Sexpr {
    pub span: Span,
    pub kind: SexprKind,
}

#[derive(Clone, Debug)]
pub enum SexprKind {
    Nil,
    Pair(Box<Sexpr>, Box<Sexpr>),
    Vector(Vec<Sexpr>),
    ByteVector(Vec<u8>),

    Symbol(String),
    String(String),

    Boolean(bool),
    Char(char),
    Number(Number),
}

impl Sexpr {
    pub fn to_list(self) -> Vec<Box<Sexpr>> {
        match self.kind {
            SexprKind::Pair(car, cdr) => {
                let mut v = Vec::new();
                let mut icdr = cdr;
                v.push(car);
                while let SexprKind::Pair(car, cdr) = icdr.kind {
                    v.push(car);
                    icdr = cdr;
                }
                v
            }
            _ => vec![],
        }
    }
}

fn span_join(a: Span, b: Span) -> Span {
    Span {
        start: a.start.min(b.start),
        end: a.end.max(b.end),
    }
}

pub struct Reader<'a> {
    src: &'a str,
    tokens: &'a [Token],
    i: usize,
}

impl<'a> Reader<'a> {
    pub fn new(src: &'a str, tokens: &'a [Token]) -> Self {
        Self { src, tokens, i: 0 }
    }

    pub fn read_all(&mut self) -> Result<Vec<Sexpr>, ParseError> {
        let mut out = Vec::new();
        while let Some(d) = self.read_one()? {
            out.push(d);
        }
        Ok(out)
    }

    pub fn read_one(&mut self) -> Result<Option<Sexpr>, ParseError> {
        self.skip_trivia();
        if self.peek_raw().is_none() {
            return Ok(None);
        }
        let d = self.read_datum()?;
        Ok(Some(d))
    }

    fn read_datum(&mut self) -> Result<Sexpr, ParseError> {
        self.skip_trivia();
        let tok = self
            .bump()
            .ok_or_else(|| ParseError::new("unexpected EOF", Span { start: 0, end: 0 }))?;

        match tok.kind {
            TokenKind::OpenParen => self.read_list(tok.span),
            TokenKind::OpenVector => self.read_vector(tok.span),
            TokenKind::OpenByteVector => self.read_bytevector(tok.span),

            TokenKind::Quote => self.read_prefixed_form(tok.span, "quote"),
            TokenKind::Quasiquote => self.read_prefixed_form(tok.span, "quasiquote"),
            TokenKind::Unquote => self.read_prefixed_form(tok.span, "unquote"),
            TokenKind::UnquoteSplicing => self.read_prefixed_form(tok.span, "unquote-splicing"),

            TokenKind::Identifier => {
                let s = self.lexeme(tok.span)?;
                Ok(Sexpr {
                    span: tok.span,
                    kind: SexprKind::Symbol(s.to_string()),
                })
            }

            TokenKind::Literal => {
                let s = self.lexeme(tok.span)?;
                let kind = parse_literal(s).map_err(|msg| ParseError::new(msg, tok.span))?;
                Ok(Sexpr {
                    span: tok.span,
                    kind,
                })
            }

            TokenKind::StringLit { terminated } => {
                if !terminated {
                    return Err(ParseError::new("unterminated string literal", tok.span));
                }
                let raw = self.lexeme(tok.span)?;
                let unescaped =
                    parse_string_literal(raw).map_err(|msg| ParseError::new(msg, tok.span))?;
                Ok(Sexpr {
                    span: tok.span,
                    kind: SexprKind::String(unescaped),
                })
            }

            TokenKind::CloseParen => Err(ParseError::new("unexpected ')'", tok.span)),
            TokenKind::Dot => Err(ParseError::new("unexpected '.'", tok.span)),

            TokenKind::Whitespace | TokenKind::Comment => self.read_datum(),

            TokenKind::Unknown => Err(ParseError::new("unknown token", tok.span)),
        }
    }

    fn read_list(&mut self, open_span: Span) -> Result<Sexpr, ParseError> {
        let mut items: Vec<Sexpr> = Vec::new();

        loop {
            self.skip_trivia();
            let next = self
                .peek_kind()
                .ok_or_else(|| ParseError::new("unexpected EOF while reading list", open_span))?;

            match next {
                TokenKind::CloseParen => {
                    let close = self.bump().unwrap();
                    let span = span_join(open_span, close.span);
                    let tail = Sexpr {
                        span: close.span,
                        kind: SexprKind::Nil,
                    };
                    return Ok(make_list(items, tail, span));
                }

                TokenKind::Dot => {
                    let dot = self.bump().unwrap();
                    if items.is_empty() {
                        return Err(ParseError::new(
                            "dot cannot appear at start of list",
                            dot.span,
                        ));
                    }

                    let tail = self.read_datum()?;

                    self.skip_trivia();
                    let close = self.bump().ok_or_else(|| {
                        ParseError::new("expected ')' after dotted tail", dot.span)
                    })?;
                    if !matches!(close.kind, TokenKind::CloseParen) {
                        return Err(ParseError::new(
                            "expected ')' after dotted tail",
                            close.span,
                        ));
                    }

                    let span = span_join(open_span, close.span);
                    return Ok(make_list(items, tail, span));
                }

                _ => {
                    let d = self.read_datum()?;
                    items.push(d);
                }
            }
        }
    }

    fn read_vector(&mut self, open_span: Span) -> Result<Sexpr, ParseError> {
        let mut items: Vec<Sexpr> = Vec::new();

        loop {
            self.skip_trivia();
            let next = self
                .peek_kind()
                .ok_or_else(|| ParseError::new("unexpected EOF while reading vector", open_span))?;

            if matches!(next, TokenKind::CloseParen) {
                let close = self.bump().unwrap();
                let span = span_join(open_span, close.span);
                return Ok(Sexpr {
                    span,
                    kind: SexprKind::Vector(items),
                });
            }

            let d = self.read_datum()?;
            items.push(d);
        }
    }

    fn read_bytevector(&mut self, open_span: Span) -> Result<Sexpr, ParseError> {
        let mut bytes: Vec<u8> = Vec::new();

        loop {
            self.skip_trivia();
            let next = self.peek_kind().ok_or_else(|| {
                ParseError::new("unexpected EOF while reading bytevector", open_span)
            })?;

            if matches!(next, TokenKind::CloseParen) {
                let close = self.bump().unwrap();
                let span = span_join(open_span, close.span);
                return Ok(Sexpr {
                    span,
                    kind: SexprKind::ByteVector(bytes),
                });
            }

            let d = self.read_datum()?;
            match d.kind {
                SexprKind::Number(Number::Real(Real::Exact(ExactReal::Int(n)))) => {
                    if let Some(v) = n.to_i64() {
                        if (0..=255).contains(&v) {
                            bytes.push(v as u8);
                        } else {
                            return Err(ParseError::new(
                                "bytevector element must be integer in 0..=255",
                                d.span,
                            ));
                        }
                    } else {
                        return Err(ParseError::new("bytevector integer is too large", d.span));
                    }
                }
                _ => {
                    return Err(ParseError::new(
                        "bytevector element must be an exact integer literal",
                        d.span,
                    ));
                }
            }
        }
    }

    fn read_prefixed_form(&mut self, prefix_span: Span, name: &str) -> Result<Sexpr, ParseError> {
        let datum = self.read_datum()?;
        let sym = Sexpr {
            span: prefix_span,
            kind: SexprKind::Symbol(name.to_string()),
        };
        let nil = Sexpr {
            span: datum.span,
            kind: SexprKind::Nil,
        };

        let inner = Sexpr {
            span: span_join(prefix_span, datum.span),
            kind: SexprKind::Pair(Box::new(datum), Box::new(nil)),
        };

        Ok(Sexpr {
            span: span_join(prefix_span, inner.span),
            kind: SexprKind::Pair(Box::new(sym), Box::new(inner)),
        })
    }

    fn lexeme(&self, span: Span) -> Result<&'a str, ParseError> {
        self.src
            .get(span.start..span.end)
            .ok_or_else(|| ParseError::new("invalid span for UTF-8 slicing", span))
    }

    fn skip_trivia(&mut self) {
        while let Some(t) = self.peek_raw() {
            match t.kind {
                TokenKind::Whitespace | TokenKind::Comment => self.i += 1,
                _ => break,
            }
        }
    }

    fn peek_raw(&self) -> Option<&Token> {
        self.tokens.get(self.i)
    }

    fn peek_kind(&self) -> Option<TokenKind> {
        self.peek_raw().map(|t| t.kind.clone())
    }

    fn bump(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.i).cloned();
        if t.is_some() {
            self.i += 1;
        }
        t
    }
}

fn make_list(items: Vec<Sexpr>, tail: Sexpr, span: Span) -> Sexpr {
    let mut acc = tail;
    for x in items.into_iter().rev() {
        let s = span_join(x.span, acc.span);
        acc = Sexpr {
            span: s,
            kind: SexprKind::Pair(Box::new(x), Box::new(acc)),
        };
    }
    Sexpr {
        span,
        kind: acc.kind,
    }
}

fn parse_string_literal(raw: &str) -> Result<String, String> {
    if !raw.starts_with('"') || !raw.ends_with('"') || raw.len() < 2 {
        return Err("invalid string literal token text".to_string());
    }
    let inner = &raw[1..raw.len() - 1];
    unescape_scheme_string(inner)
}

fn unescape_scheme_string(s: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut it = s.chars().peekable();

    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }

        let esc = it
            .next()
            .ok_or_else(|| "dangling escape in string".to_string())?;
        match esc {
            '\\' => out.push('\\'),
            '"' => out.push('"'),
            'n' => out.push('\n'),
            't' => out.push('\t'),
            'r' => out.push('\r'),
            'x' => {
                let mut hex = String::new();
                while let Some(&ch) = it.peek() {
                    if ch == ';' {
                        it.next();
                        break;
                    }
                    if ch.is_ascii_hexdigit() {
                        hex.push(ch);
                        it.next();
                    } else {
                        break;
                    }
                }
                if hex.is_empty() {
                    return Err("invalid \\x escape in string".to_string());
                }
                let v = u32::from_str_radix(&hex, 16)
                    .map_err(|_| "invalid hex digits in \\x escape".to_string())?;
                let ch = char::from_u32(v)
                    .ok_or_else(|| "invalid Unicode scalar value in \\x escape".to_string())?;
                out.push(ch);
            }
            other => return Err(format!("unsupported escape \\{}", other)),
        }
    }

    Ok(out)
}

fn parse_literal(lex: &str) -> Result<SexprKind, String> {
    if lex == "#t" || lex == "#true" {
        return Ok(SexprKind::Boolean(true));
    }
    if lex == "#f" || lex == "#false" {
        return Ok(SexprKind::Boolean(false));
    }

    if let Some(ch) = parse_char_literal(lex)? {
        return Ok(SexprKind::Char(ch));
    }

    if let Some(num) = parse_number_literal(lex)? {
        return Ok(SexprKind::Number(num));
    }

    Err(format!("unrecognized literal: {}", lex))
}

fn parse_char_literal(lex: &str) -> Result<Option<char>, String> {
    if !lex.starts_with("#\\") {
        return Ok(None);
    }
    let rest = &lex[2..];

    if rest.eq_ignore_ascii_case("space") {
        return Ok(Some(' '));
    }
    if rest.eq_ignore_ascii_case("newline") {
        return Ok(Some('\n'));
    }
    if rest.eq_ignore_ascii_case("tab") {
        return Ok(Some('\t'));
    }
    if rest.eq_ignore_ascii_case("return") {
        return Ok(Some('\r'));
    }

    if let Some(hex) = rest.strip_prefix('x').or_else(|| rest.strip_prefix('X')) {
        let hex = hex.strip_suffix(';').unwrap_or(hex);
        if hex.is_empty() || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("invalid hex character literal".to_string());
        }
        let v = u32::from_str_radix(hex, 16)
            .map_err(|_| "invalid hex character literal".to_string())?;
        let ch = char::from_u32(v)
            .ok_or_else(|| "invalid Unicode scalar value in character literal".to_string())?;
        return Ok(Some(ch));
    }

    let mut chars = rest.chars();
    let c = chars
        .next()
        .ok_or_else(|| "empty character literal".to_string())?;
    if chars.next().is_some() {
        return Err("character literal must be a single character or a named one".to_string());
    }
    Ok(Some(c))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ExactnessPref {
    Exact,
    Inexact,
}

#[derive(Clone, Copy, Debug)]
struct NumCtx {
    radix: u32,
    exactness: Option<ExactnessPref>,
}

fn parse_number_literal(lex: &str) -> Result<Option<Number>, String> {
    if lex.contains('@') {
        return Err("polar complex form a@b is not supported yet".to_string());
    }

    let (ctx, rest) = parse_num_prefixes(lex)?;

    if rest.is_empty() {
        return Err("invalid numeric literal".to_string());
    }

    let is_i = rest.ends_with('i') || rest.ends_with('I');
    if !is_i {
        let r = parse_real_with_ctx(rest, ctx)?;
        return Ok(Some(Number::Real(r)));
    }

    let core = &rest[..rest.len() - 1]; // strip trailing i/I

    let (re_part, im_part_opt) = split_rectangular_re_im(core);

    let re = if let Some(re_str) = re_part {
        parse_real_with_ctx(re_str, ctx)?
    } else {
        zero_real_for_ctx(ctx)
    };

    let im = match im_part_opt {
        Some(im_str) => parse_imag_coeff_with_ctx(im_str, ctx)?,
        None => {
            // pure imaginary: core itself is the imag coefficient
            parse_imag_coeff_with_ctx(core, ctx)?
        }
    };

    Ok(Some(Number::Complex { re, im }))
}

// 返回：如果能分成 a(+ | -)b 形式，则 re_part=Some(a)，im_part_opt=Some((+|-)b)
// 如果不能分（比如 "2"、"+", "-"），则 re_part=None，im_part_opt=None，表示纯虚部系数在 core 里
fn split_rectangular_re_im(core: &str) -> (Option<&str>, Option<&str>) {
    let s = core;
    if s.is_empty() || s == "+" || s == "-" {
        return (None, None);
    }

    let bytes = s.as_bytes();
    for idx in (1..bytes.len()).rev() {
        let b = bytes[idx];
        if b == b'+' || b == b'-' {
            let prev = bytes[idx - 1];
            if prev == b'e' || prev == b'E' {
                continue; // 跳过科学计数法的符号
            }
            let (a, bstr) = s.split_at(idx);
            return (Some(a), Some(bstr));
        }
    }

    (None, None)
}

fn parse_imag_coeff_with_ctx(s: &str, ctx: NumCtx) -> Result<Real, String> {
    if s.is_empty() || s == "+" {
        return Ok(one_real_for_ctx(ctx));
    }
    if s == "-" {
        return Ok(neg_one_real_for_ctx(ctx));
    }
    parse_real_with_ctx(s, ctx)
}

fn parse_num_prefixes(mut s: &str) -> Result<(NumCtx, &str), String> {
    let mut radix: u32 = 10;
    let mut exactness: Option<ExactnessPref> = None;

    loop {
        if let Some(rest) = s.strip_prefix("#e").or_else(|| s.strip_prefix("#E")) {
            exactness = Some(ExactnessPref::Exact);
            s = rest;
            continue;
        }
        if let Some(rest) = s.strip_prefix("#i").or_else(|| s.strip_prefix("#I")) {
            exactness = Some(ExactnessPref::Inexact);
            s = rest;
            continue;
        }
        if let Some(rest) = s.strip_prefix("#b").or_else(|| s.strip_prefix("#B")) {
            radix = 2;
            s = rest;
            continue;
        }
        if let Some(rest) = s.strip_prefix("#o").or_else(|| s.strip_prefix("#O")) {
            radix = 8;
            s = rest;
            continue;
        }
        if let Some(rest) = s.strip_prefix("#d").or_else(|| s.strip_prefix("#D")) {
            radix = 10;
            s = rest;
            continue;
        }
        if let Some(rest) = s.strip_prefix("#x").or_else(|| s.strip_prefix("#X")) {
            radix = 16;
            s = rest;
            continue;
        }
        break;
    }

    Ok((NumCtx { radix, exactness }, s))
}

fn parse_real_with_ctx(s: &str, ctx: NumCtx) -> Result<Real, String> {
    if s.is_empty() {
        return Err("empty real part".to_string());
    }

    let has_decimal_or_exp = s.contains('.') || s.contains('e') || s.contains('E');

    if ctx.radix != 10 && has_decimal_or_exp {
        return Err("non-decimal radix does not support decimal point or exponent".to_string());
    }

    match ctx.exactness {
        Some(ExactnessPref::Inexact) => {
            if has_decimal_or_exp {
                let norm = normalize_decimal_for_rust(s);
                let f: f64 = norm
                    .parse()
                    .map_err(|_| "invalid inexact float literal".to_string())?;
                return Ok(Real::Inexact(f));
            }
            let exact = parse_exact_real(s, ctx.radix)?;
            let f = exact_real_to_f64(&exact)?;
            Ok(Real::Inexact(f))
        }

        Some(ExactnessPref::Exact) => {
            if has_decimal_or_exp {
                let rat = decimal_to_rational_exact(s)?;
                return Ok(Real::Exact(ExactReal::Rat(rat)));
            }
            Ok(Real::Exact(parse_exact_real(s, ctx.radix)?))
        }

        None => {
            if has_decimal_or_exp {
                let norm = normalize_decimal_for_rust(s);
                let f: f64 = norm
                    .parse()
                    .map_err(|_| "invalid float literal".to_string())?;
                Ok(Real::Inexact(f))
            } else {
                Ok(Real::Exact(parse_exact_real(s, ctx.radix)?))
            }
        }
    }
}

fn parse_exact_real(s: &str, radix: u32) -> Result<ExactReal, String> {
    if let Some((a, b)) = s.split_once('/') {
        let na = parse_bigint_radix_signed(a, radix)
            .map_err(|e| format!("invalid rational numerator: {e}"))?;
        let nb = parse_bigint_radix_signed(b, radix)
            .map_err(|e| format!("invalid rational denominator: {e}"))?;
        if nb.is_zero() {
            return Err("rational denominator cannot be zero".to_string());
        }
        let rat = BigRational::new(na, nb);
        return Ok(ExactReal::Rat(rat));
    }

    let n = parse_bigint_radix_signed(s, radix).map_err(|e| format!("invalid integer: {e}"))?;
    Ok(ExactReal::Int(n))
}

fn parse_bigint_radix_signed(s: &str, radix: u32) -> Result<BigInt, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty".to_string());
    }

    let (neg, digits) = if let Some(rest) = s.strip_prefix('+') {
        (false, rest)
    } else if let Some(rest) = s.strip_prefix('-') {
        (true, rest)
    } else {
        (false, s)
    };

    if digits.is_empty() {
        return Err("missing digits".to_string());
    }

    let mut n =
        BigInt::from_str_radix(digits, radix).map_err(|_| "bad digits for radix".to_string())?;
    if neg {
        n = -n;
    }
    Ok(n)
}

fn exact_real_to_f64(ex: &ExactReal) -> Result<f64, String> {
    match ex {
        ExactReal::Int(n) => n
            .to_f64()
            .ok_or_else(|| "integer too large to convert to f64".to_string()),
        ExactReal::Rat(r) => r
            .to_f64()
            .ok_or_else(|| "rational too large to convert to f64".to_string()),
    }
}

// 把十进制小数/科学计数法精确转成 BigRational，例如 "-12.34e-2" -> -617/5000
fn decimal_to_rational_exact(s: &str) -> Result<BigRational, String> {
    let s = s.trim();
    if s.is_empty() {
        return Err("empty decimal".to_string());
    }

    let (neg, rest) = if let Some(r) = s.strip_prefix('-') {
        (true, r)
    } else if let Some(r) = s.strip_prefix('+') {
        (false, r)
    } else {
        (false, s)
    };

    let (mantissa, exp10) =
        if let Some((m, e)) = rest.split_once('e').or_else(|| rest.split_once('E')) {
            let exp: i32 = e.parse().map_err(|_| "invalid exponent".to_string())?;
            (m, exp)
        } else {
            (rest, 0)
        };

    let (int_part, frac_part) = if let Some((a, b)) = mantissa.split_once('.') {
        (a, b)
    } else {
        (mantissa, "")
    };

    if int_part.is_empty() && frac_part.is_empty() {
        return Err("invalid decimal mantissa".to_string());
    }
    if !int_part.chars().all(|c| c.is_ascii_digit())
        || !frac_part.chars().all(|c| c.is_ascii_digit())
    {
        return Err("decimal mantissa must be digits and optional '.'".to_string());
    }

    let mut digits = String::new();
    digits.push_str(if int_part.is_empty() { "0" } else { int_part });
    digits.push_str(frac_part);

    let mut num =
        BigInt::from_str_radix(&digits, 10).map_err(|_| "invalid decimal digits".to_string())?;
    if neg {
        num = -num;
    }

    let frac_len: i32 = frac_part.len() as i32;

    // mantissa = num / 10^frac_len
    // value = mantissa * 10^exp10 = num * 10^(exp10 - frac_len)
    let shift = exp10 - frac_len;
    if shift >= 0 {
        let mul = big_pow10(shift as u32);
        Ok(BigRational::from_integer(num * mul))
    } else {
        let den = big_pow10((-shift) as u32);
        Ok(BigRational::new(num, den))
    }
}

fn big_pow10(n: u32) -> BigInt {
    let ten = BigInt::from(10u32);
    ten.pow(n)
}

fn normalize_decimal_for_rust(s: &str) -> String {
    // Rust 的 f64::from_str 不接受 ".5"，但 Scheme 常允许；这里做一下补零
    // 同时 "2." 补成 "2.0"
    let mut out = s.trim().to_string();

    if out.starts_with(".") {
        out.insert(0, '0');
    } else if out.starts_with("+.") || out.starts_with("-.") {
        out.insert(1, '0');
    }

    // 处理 "2." 或 "-2." 这种（但别破坏 "1.e2" 之类；简单处理：如果最后一个字符是 '.' 就补 0）
    if out.ends_with('.') {
        out.push('0');
    }

    out
}

fn zero_real_for_ctx(ctx: NumCtx) -> Real {
    match ctx.exactness {
        Some(ExactnessPref::Inexact) => Real::Inexact(0.0),
        _ => Real::Exact(ExactReal::Int(BigInt::zero())),
    }
}

fn one_real_for_ctx(ctx: NumCtx) -> Real {
    match ctx.exactness {
        Some(ExactnessPref::Inexact) => Real::Inexact(1.0),
        _ => Real::Exact(ExactReal::Int(BigInt::one())),
    }
}

fn neg_one_real_for_ctx(ctx: NumCtx) -> Real {
    match ctx.exactness {
        Some(ExactnessPref::Inexact) => Real::Inexact(-1.0),
        _ => Real::Exact(ExactReal::Int(-BigInt::one())),
    }
}

#[cfg(test)]
mod tests {
    use crate::lexer::Lexer;
    use crate::num::{ExactReal, Number, Real};
    use crate::sexp::{Reader, Sexpr, SexprKind};
    use num_bigint::BigInt;
    use num_rational::BigRational;

    fn parse(src: &str) -> Result<Vec<Sexpr>, String> {
        let tokens: Vec<_> = Lexer::new(src).collect();
        let mut reader = Reader::new(src, &tokens);
        reader.read_all().map_err(|e| e.message)
    }

    // fn parse_one(src: &str) -> Result<Sexpr, String> {
    //     let mut result = parse(src)?;
    //     if result.len() != 1 {
    //         return Err(format!("Expected 1 expression, got {}", result.len()));
    //     }
    //     Ok(result.remove(0))
    // }

    #[test]
    fn test_basic_lists() {
        let result = parse("()").unwrap();
        assert_eq!(result.len(), 1);
        assert!(matches!(result[0].kind, SexprKind::Nil));

        let result = parse("(a)").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));

        let result = parse("(a b c)").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));

        let result = parse("((a) (b) (c))").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));
    }

    #[test]
    fn test_improper_lists() {
        let result = parse("(a . b)").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));

        let result = parse("(a b . c)").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));

        let result = parse("(a b c . d)").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));

        let result = parse("(a . ())").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));
    }

    #[test]
    fn test_empty_vectors() {
        let result = parse("#()").unwrap();
        assert_eq!(result.len(), 1);
        match &result[0].kind {
            SexprKind::Vector(v) => assert!(v.is_empty()),
            _ => panic!("Expected vector"),
        }
    }

    #[test]
    fn test_vectors() {
        let result = parse("#(1 2 3)").unwrap();
        match &result[0].kind {
            SexprKind::Vector(v) => assert_eq!(v.len(), 3),
            _ => panic!("Expected vector"),
        }

        let result = parse("#(a b c)").unwrap();
        match &result[0].kind {
            SexprKind::Vector(v) => assert_eq!(v.len(), 3),
            _ => panic!("Expected vector"),
        }

        let result = parse("#((a) (b) (c))").unwrap();
        match &result[0].kind {
            SexprKind::Vector(v) => assert_eq!(v.len(), 3),
            _ => panic!("Expected vector"),
        }
    }

    #[test]
    fn test_empty_bytevector() {
        let result = parse("#u8()").unwrap();
        assert_eq!(result.len(), 1);
        match &result[0].kind {
            SexprKind::ByteVector(v) => assert!(v.is_empty()),
            _ => panic!("Expected bytevector"),
        }
    }

    #[test]
    fn test_bytevectors() {
        let result = parse("#u8(0 127 255)").unwrap();
        match &result[0].kind {
            SexprKind::ByteVector(v) => {
                assert_eq!(v, &[0, 127, 255]);
            }
            _ => panic!("Expected bytevector"),
        }
    }

    #[test]
    fn test_bytevector_edge_values() {
        let result = parse("#u8(0 255)").unwrap();
        match &result[0].kind {
            SexprKind::ByteVector(v) => {
                assert_eq!(v, &[0, 255]);
            }
            _ => panic!("Expected bytevector"),
        }
    }

    #[test]
    fn test_bytevector_negative_value() {
        let result = parse("#u8(-1)");
        assert!(result.is_err());
    }

    #[test]
    fn test_bytevector_too_large() {
        let result = parse("#u8(256)");
        assert!(result.is_err());
    }

    #[test]
    fn test_bytevector_non_integer() {
        let result = parse("#u8(1.5)");
        assert!(result.is_err());
    }

    #[test]
    fn test_quote_forms() {
        let result = parse("'a").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));
        dbg!(&result[0]);

        let result = parse("'()").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));
        // dbg!(&result[0]);

        let result = parse("`a").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));

        let result = parse(",a").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));

        let result = parse(",@a").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));

        let result = parse("'(a b c)").unwrap();
        assert!(matches!(result[0].kind, SexprKind::Pair(_, _)));
    }

    #[test]
    fn test_symbols() {
        let result = parse("abc").unwrap();
        match &result[0].kind {
            SexprKind::Symbol(s) => assert_eq!(s, "abc"),
            _ => panic!("Expected symbol"),
        }

        let result = parse("!abc").unwrap();
        match &result[0].kind {
            SexprKind::Symbol(s) => assert_eq!(s, "!abc"),
            _ => panic!("Expected symbol"),
        }

        let result = parse("$abc").unwrap();
        match &result[0].kind {
            SexprKind::Symbol(s) => assert_eq!(s, "$abc"),
            _ => panic!("Expected symbol"),
        }

        let result = parse("a$b").unwrap();
        match &result[0].kind {
            SexprKind::Symbol(s) => assert_eq!(s, "a$b"),
            _ => panic!("Expected symbol"),
        }
    }

    #[test]
    fn test_booleans() {
        let result = parse("#t #true #f #false").unwrap();
        assert_eq!(result.len(), 4);
        assert!(matches!(result[0].kind, SexprKind::Boolean(true)));
        assert!(matches!(result[1].kind, SexprKind::Boolean(true)));
        assert!(matches!(result[2].kind, SexprKind::Boolean(false)));
        assert!(matches!(result[3].kind, SexprKind::Boolean(false)));
    }

    #[test]
    fn test_characters() {
        let result = parse("#\\a #\\A #\\0 #\\space #\\newline #\\tab #\\return").unwrap();
        assert_eq!(result.len(), 7);
        assert!(matches!(result[0].kind, SexprKind::Char('a')));
        assert!(matches!(result[1].kind, SexprKind::Char('A')));
        assert!(matches!(result[2].kind, SexprKind::Char('0')));
        assert!(matches!(result[3].kind, SexprKind::Char(' ')));
        assert!(matches!(result[4].kind, SexprKind::Char('\n')));
        assert!(matches!(result[5].kind, SexprKind::Char('\t')));
        assert!(matches!(result[6].kind, SexprKind::Char('\r')));
    }

    #[test]
    fn test_character_hex_literal() {
        let result = parse("#\\x41 #\\X41 #\\x10FFFF;").unwrap();
        assert_eq!(result.len(), 3);
        assert!(matches!(result[0].kind, SexprKind::Char('A')));
        assert!(matches!(result[1].kind, SexprKind::Char('A')));
        assert!(matches!(result[2].kind, SexprKind::Char('\u{10FFFF}')));
    }

    #[test]
    fn test_character_case_insensitive() {
        let result = parse("#\\SPACE #\\Newline #\\TAB #\\Return").unwrap();
        assert_eq!(result.len(), 4);
        assert!(matches!(result[0].kind, SexprKind::Char(' ')));
        assert!(matches!(result[1].kind, SexprKind::Char('\n')));
        assert!(matches!(result[2].kind, SexprKind::Char('\t')));
        assert!(matches!(result[3].kind, SexprKind::Char('\r')));
    }

    #[test]
    fn test_strings() {
        let result = parse(r#""hello""#).unwrap();
        match &result[0].kind {
            SexprKind::String(s) => assert_eq!(s, "hello"),
            _ => panic!("Expected string"),
        }

        let result = parse(r#""""#).unwrap();
        match &result[0].kind {
            SexprKind::String(s) => assert_eq!(s, ""),
            _ => panic!("Expected string"),
        }

        let result = parse(r#""a\nb\tc\rd""#).unwrap();
        match &result[0].kind {
            SexprKind::String(s) => assert_eq!(s, "a\nb\tc\rd"),
            _ => panic!("Expected string"),
        }
    }

    #[test]
    fn test_string_escapes() {
        let result = parse(r#""\\\"""#).unwrap();
        match &result[0].kind {
            SexprKind::String(s) => assert_eq!(s, "\\\""),
            _ => panic!("Expected string"),
        }

        let result = parse(r#""\x41;""#).unwrap();
        match &result[0].kind {
            SexprKind::String(s) => assert_eq!(s, "A"),
            _ => panic!("Expected string"),
        }

        let result = parse(r#""\x0;""#).unwrap();
        match &result[0].kind {
            SexprKind::String(s) => assert_eq!(s, "\0"),
            _ => panic!("Expected string"),
        }

        let result = parse(r#""\x10FFFF;""#).unwrap();
        match &result[0].kind {
            SexprKind::String(s) => assert_eq!(s, "\u{10FFFF}"),
            _ => panic!("Expected string"),
        }
    }

    #[test]
    fn test_numbers_integers() {
        let result = parse("0 1 -1 +123 -456").unwrap();
        assert_eq!(result.len(), 5);

        match &result[0].kind {
            SexprKind::Number(Number::Real(Real::Exact(ExactReal::Int(n)))) => {
                assert_eq!(*n, BigInt::from(0));
            }
            _ => panic!("Expected integer"),
        }

        match &result[1].kind {
            SexprKind::Number(Number::Real(Real::Exact(ExactReal::Int(n)))) => {
                assert_eq!(*n, BigInt::from(1));
            }
            _ => panic!("Expected integer"),
        }

        match &result[2].kind {
            SexprKind::Number(Number::Real(Real::Exact(ExactReal::Int(n)))) => {
                assert_eq!(*n, BigInt::from(-1));
            }
            _ => panic!("Expected integer"),
        }
    }

    #[test]
    fn test_numbers_fractions() {
        let result = parse("1/2 -3/4 +5/2").unwrap();
        assert_eq!(result.len(), 3);

        match &result[0].kind {
            SexprKind::Number(Number::Real(Real::Exact(ExactReal::Rat(r)))) => {
                assert_eq!(*r, BigRational::new(1.into(), 2.into()));
            }
            _ => panic!("Expected rational"),
        }

        match &result[1].kind {
            SexprKind::Number(Number::Real(Real::Exact(ExactReal::Rat(r)))) => {
                assert_eq!(*r, BigRational::new(BigInt::from(-3), BigInt::from(4)));
            }
            _ => panic!("Expected rational"),
        }
    }

    #[test]
    fn test_numbers_decimal() {
        let result = parse("0.5 1.0 -2.5 +3.14").unwrap();
        assert_eq!(result.len(), 4);
        assert!(matches!(
            result[0].kind,
            SexprKind::Number(Number::Real(Real::Inexact(_)))
        ));
    }

    #[test]
    fn test_numbers_scientific() {
        let result = parse("1e10 1.5e-2 +2.5E+3").unwrap();
        assert_eq!(result.len(), 3);
        assert!(matches!(
            result[0].kind,
            SexprKind::Number(Number::Real(Real::Inexact(_)))
        ));
    }

    #[test]
    fn test_numbers_radix() {
        let result = parse("#b101 #o755 #d123 #xFF").unwrap();
        assert_eq!(result.len(), 4);

        match &result[0].kind {
            SexprKind::Number(Number::Real(Real::Exact(ExactReal::Int(n)))) => {
                assert_eq!(*n, BigInt::from(5));
            }
            _ => panic!("Expected binary integer"),
        }

        match &result[1].kind {
            SexprKind::Number(Number::Real(Real::Exact(ExactReal::Int(n)))) => {
                assert_eq!(*n, BigInt::from(493));
            }
            _ => panic!("Expected octal integer"),
        }

        match &result[2].kind {
            SexprKind::Number(Number::Real(Real::Exact(ExactReal::Int(n)))) => {
                assert_eq!(*n, BigInt::from(123));
            }
            _ => panic!("Expected decimal integer"),
        }

        match &result[3].kind {
            SexprKind::Number(Number::Real(Real::Exact(ExactReal::Int(n)))) => {
                assert_eq!(*n, BigInt::from(255));
            }
            _ => panic!("Expected hex integer"),
        }
    }

    #[test]
    fn test_numbers_exactness() {
        let result = parse("#e1.5 #i1 #e1/2 #i1/2").unwrap();
        assert_eq!(result.len(), 4);

        assert!(matches!(
            result[0].kind,
            SexprKind::Number(Number::Real(Real::Exact(_)))
        ));

        assert!(matches!(
            result[1].kind,
            SexprKind::Number(Number::Real(Real::Inexact(_)))
        ));

        assert!(matches!(
            result[2].kind,
            SexprKind::Number(Number::Real(Real::Exact(_)))
        ));

        assert!(matches!(
            result[3].kind,
            SexprKind::Number(Number::Real(Real::Inexact(_)))
        ));
    }

    #[test]
    fn test_complex_numbers() {
        let result = parse("1+2i -1-2i +i -i 1+0i").unwrap();
        assert_eq!(result.len(), 5);

        assert!(matches!(
            result[0].kind,
            SexprKind::Number(Number::Complex { .. })
        ));
        assert!(matches!(
            result[1].kind,
            SexprKind::Number(Number::Complex { .. })
        ));
        assert!(matches!(
            result[2].kind,
            SexprKind::Number(Number::Complex { .. })
        ));
        assert!(matches!(
            result[3].kind,
            SexprKind::Number(Number::Complex { .. })
        ));
        assert!(matches!(
            result[4].kind,
            SexprKind::Number(Number::Complex { .. })
        ));
    }

    #[test]
    fn test_complex_float() {
        let result = parse("1.5+2.5i 1.5e-2+2.5e+3i").unwrap();
        assert_eq!(result.len(), 2);

        assert!(matches!(
            result[0].kind,
            SexprKind::Number(Number::Complex { .. })
        ));
        assert!(matches!(
            result[1].kind,
            SexprKind::Number(Number::Complex { .. })
        ));
    }

    #[test]
    fn test_whitespace() {
        let result = parse("  a   b   c  ").unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_comments() {
        let result = parse("a ; comment\nb ; another comment\nc").unwrap();
        assert_eq!(result.len(), 3);
    }

    #[test]
    fn test_multiple_expressions() {
        let result = parse("1 2 3 a b c (a b)").unwrap();
        assert_eq!(result.len(), 7);
    }

    #[test]
    fn test_deeply_nested() {
        let result = parse("((((((a))))))").unwrap();
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn test_very_long_list() {
        let mut src = String::from("(");
        for i in 0..1000 {
            src.push_str(&format!("{} ", i));
        }
        src.push_str(")");
        let result = parse(&src).unwrap();
        assert_eq!(result.len(), 1);
    }

    #[test]
    fn test_polar_complex_not_supported() {
        let result = parse("1@2");
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_radix_with_decimal() {
        let result = parse("#b1.5");
        assert!(result.is_err());

        let result = parse("#o1.5");
        assert!(result.is_err());

        let result = parse("#x1.5");
        assert!(result.is_err());
    }

    #[test]
    fn test_rational_zero_denominator() {
        let result = parse("1/0");
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_character_literal() {
        let result = parse("#\\");
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_character_literal() {
        let result = parse("#\\ab");
        assert!(result.is_err());
    }

    #[test]
    fn test_invalid_hex_character() {
        let result = parse("#\\x");
        assert!(result.is_err());

        let result = parse("#\\xG");
        assert!(result.is_err());
    }

    #[test]
    fn test_unsupported_escape() {
        let result = parse(r#""\a""#);
        assert!(result.is_err());
    }

    #[test]
    fn test_dangling_escape() {
        let result = parse(r#""\""#);
        assert!(result.is_err());
    }

    #[test]
    fn test_unterminated_string() {
        let src = "\"unterminated";
        let tokens: Vec<_> = Lexer::new(src).collect();
        let mut reader = Reader::new(src, &tokens);
        let result = reader.read_all();
        assert!(result.is_err());
    }

    #[test]
    fn test_unexpected_close_paren() {
        let result = parse(")");
        assert!(result.is_err());
    }

    #[test]
    fn test_unexpected_dot() {
        let result = parse(".");
        assert!(result.is_err());
    }

    #[test]
    fn test_dot_at_list_start() {
        let result = parse(". a");
        assert!(result.is_err());
    }

    #[test]
    fn test_unclosed_list() {
        let result = parse("(a b c");
        assert!(result.is_err());
    }

    #[test]
    fn test_unclosed_vector() {
        let result = parse("#(a b c");
        assert!(result.is_err());
    }

    #[test]
    fn test_unclosed_bytevector() {
        let result = parse("#u8(1 2 3");
        assert!(result.is_err());
    }

    #[test]
    fn test_dotted_list_missing_close() {
        let result = parse("(a . b");
        assert!(result.is_err());
    }

    #[test]
    fn test_dotted_list_close_after_dot() {
        let result = parse("(a .");
        assert!(result.is_err());
    }

    #[test]
    fn test_empty_source() {
        let result = parse("").unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_only_whitespace() {
        let result = parse("   \n\t  ").unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_only_comments() {
        let result = parse("; comment\n; another comment\n").unwrap();
        assert_eq!(result.len(), 0);
    }

    #[test]
    fn test_reader() {
        let src = "(add 1 2 ) #(#o123 #b0101 12+4i 2.5-1.2i +1.2e3+4.5e-2i) #u8(1 2 3 4)";
        let tokens: Vec<_> = Lexer::new(src).collect();
        let mut reader = Reader::new(src, &tokens);
        let res = reader.read_all().unwrap();
        println!("{:?}", res);
    }
}
