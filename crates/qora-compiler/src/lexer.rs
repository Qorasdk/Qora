use crate::diagnostic::{Diagnostic, Result, Span};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Word(String),
    Number(String),
    String(String),
    Symbol(String),
    Comment(String),
    Eof,
}
#[derive(Clone, Debug)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}
impl Token {
    pub fn text(&self) -> &str {
        match &self.kind {
            TokenKind::Word(s)
            | TokenKind::Number(s)
            | TokenKind::String(s)
            | TokenKind::Symbol(s)
            | TokenKind::Comment(s) => s,
            TokenKind::Eof => "<eof>",
        }
    }
}

pub fn lex(source: &str) -> Result<Vec<Token>> {
    let b = source.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        if b[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        let start = i;
        let kind = if b[i].is_ascii_alphabetic() || b[i] == b'_' {
            i += 1;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            TokenKind::Word(source[start..i].into())
        } else if b[i].is_ascii_digit() {
            i += 1;
            while i < b.len() && (b[i].is_ascii_digit() || b[i] == b'_') {
                i += 1;
            }
            TokenKind::Number(source[start..i].into())
        } else if b[i] == b'"' {
            i += 1;
            let content = i;
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' || b[i] == b'\n' || b[i] == b'\r' {
                    return Err(Diagnostic::new(
                        "E001",
                        Span { start, end: i + 1 },
                        "strings cannot contain escapes or newlines",
                    ));
                }
                i += 1;
            }
            if i == b.len() {
                return Err(Diagnostic::new(
                    "E001",
                    Span { start, end: i },
                    "unterminated string",
                ));
            }
            let s = source[content..i].to_owned();
            i += 1;
            TokenKind::String(s)
        } else if b[i..].starts_with(b"//") {
            while i < b.len() && b[i] != b'\n' {
                i += 1;
            }
            TokenKind::Comment(source[start..i].trim_end().into())
        } else {
            let pair = ["->", "::", "..", "==", "!=", "<=", ">=", "&&", "||"];
            if let Some(s) = pair.iter().find(|s| source[i..].starts_with(**s)) {
                i += 2;
                TokenKind::Symbol((*s).into())
            } else if b"{}()[]<>,;:.=+-*/%!".contains(&b[i]) {
                i += 1;
                TokenKind::Symbol(source[start..i].into())
            } else {
                return Err(Diagnostic::new(
                    "E001",
                    Span {
                        start,
                        end: start + source[start..].chars().next().unwrap().len_utf8(),
                    },
                    "unsupported character",
                ));
            }
        };
        out.push(Token {
            kind,
            span: Span { start, end: i },
        });
    }
    out.push(Token {
        kind: TokenKind::Eof,
        span: Span { start: i, end: i },
    });
    Ok(out)
}
