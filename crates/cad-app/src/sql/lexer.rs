//! The `yacr-sql` lexer.
//!
//! Produces tokens with byte spans. Keywords are ordinary identifiers; the
//! parser compares their lowercase spelling. Quoted identifiers (`"name"`),
//! single-quoted strings (`'a''b'`) and comments are handled here. Parameters
//! (`?`, `?3`, `:name`, `@name`, `$name`) are one token kind so the binder can
//! assign positional indices.

use cad_domain::CadError;
use cad_domain::CadResult;

use super::ast::Span;
use super::SqlError;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Ident { name: String, quoted: bool },
    Number { value: f64, integer: bool },
    String(String),
    Parameter(ParameterToken),
    Symbol(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParameterToken {
    Positional(Option<u32>),
    Named(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

/// Split one script into statements at top-level semicolons.
///
/// A semicolon inside a quoted string, a quoted identifier or a block comment is
/// not a separator. Empty statements are dropped.
pub fn split_statements(text: &str) -> CadResult<Vec<String>> {
    let bytes = text.as_bytes();
    let mut statements = Vec::new();
    let mut start = 0usize;
    let mut index = 0usize;
    let mut quote: Option<u8> = None;
    while index < bytes.len() {
        match bytes[index] {
            b'\'' | b'"' => {
                if quote == Some(bytes[index]) {
                    quote = None;
                } else if quote.is_none() {
                    quote = Some(bytes[index]);
                }
                index += 1;
            }
            b'-' if quote.is_none() && bytes.get(index + 1) == Some(&b'-') => {
                index += 2;
                while index < bytes.len() && bytes[index] != b'\n' {
                    index += 1;
                }
            }
            b'/' if quote.is_none() && bytes.get(index + 1) == Some(&b'*') => {
                index += 2;
                while index + 1 < bytes.len() && !(bytes[index] == b'*' && bytes[index + 1] == b'/')
                {
                    index += 1;
                }
                index = (index + 2).min(bytes.len());
            }
            b';' if quote.is_none() => {
                push_statement(&mut statements, &text[start..index]);
                index += 1;
                start = index;
            }
            _ => index += 1,
        }
    }
    push_statement(&mut statements, &text[start..]);
    Ok(statements)
}

fn push_statement(statements: &mut Vec<String>, text: &str) {
    let trimmed = text.trim();
    if !trimmed.is_empty() {
        statements.push(trimmed.to_string());
    }
}

/// Tokenise one statement.
pub fn tokenize(text: &str) -> CadResult<Vec<Token>> {
    let bytes = text.as_bytes();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte.is_ascii_whitespace() {
            index += 1;
            continue;
        }
        if byte == b'-' && bytes.get(index + 1) == Some(&b'-') {
            index += 2;
            while index < bytes.len() && bytes[index] != b'\n' {
                index += 1;
            }
            continue;
        }
        if byte == b'/' && bytes.get(index + 1) == Some(&b'*') {
            index += 2;
            while index + 1 < bytes.len() && !(bytes[index] == b'*' && bytes[index + 1] == b'/') {
                index += 1;
            }
            if index + 1 >= bytes.len() {
                return Err(syntax(text, index, "unterminated block comment"));
            }
            index += 2;
            continue;
        }
        if byte == b'\'' {
            let start = index;
            index += 1;
            let mut value = String::new();
            loop {
                if index >= bytes.len() {
                    return Err(syntax(text, start, "unterminated string literal"));
                }
                if bytes[index] == b'\'' {
                    if bytes.get(index + 1) == Some(&b'\'') {
                        value.push('\'');
                        index += 2;
                        continue;
                    }
                    index += 1;
                    break;
                }
                let character = text[index..]
                    .chars()
                    .next()
                    .ok_or_else(|| syntax(text, start, "invalid UTF-8"))?;
                value.push(character);
                index += character.len_utf8();
            }
            tokens.push(Token {
                kind: TokenKind::String(value),
                span: Span::new(start, index),
            });
            continue;
        }
        if byte == b'"' {
            let start = index;
            index += 1;
            let mut value = String::new();
            loop {
                if index >= bytes.len() {
                    return Err(syntax(text, start, "unterminated quoted identifier"));
                }
                if bytes[index] == b'"' {
                    if bytes.get(index + 1) == Some(&b'"') {
                        value.push('"');
                        index += 2;
                        continue;
                    }
                    index += 1;
                    break;
                }
                let character = text[index..]
                    .chars()
                    .next()
                    .ok_or_else(|| syntax(text, start, "invalid UTF-8"))?;
                value.push(character);
                index += character.len_utf8();
            }
            tokens.push(Token {
                kind: TokenKind::Ident {
                    name: value,
                    quoted: true,
                },
                span: Span::new(start, index),
            });
            continue;
        }
        if byte == b'?' {
            let start = index;
            index += 1;
            let digits = index;
            while index < bytes.len() && bytes[index].is_ascii_digit() {
                index += 1;
            }
            let parsed = if digits == index {
                None
            } else {
                Some(
                    text[digits..index]
                        .parse::<u32>()
                        .map_err(|_| syntax(text, start, "parameter index is too large"))?,
                )
            };
            tokens.push(Token {
                kind: TokenKind::Parameter(ParameterToken::Positional(parsed)),
                span: Span::new(start, index),
            });
            continue;
        }
        if matches!(byte, b':' | b'@' | b'$')
            && bytes.get(index + 1).is_some_and(|b| is_ident_start(*b))
        {
            let start = index;
            index += 1;
            let name_start = index;
            while index < bytes.len() && is_ident_continue(bytes[index]) {
                index += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Parameter(ParameterToken::Named(
                    text[name_start..index].to_ascii_lowercase(),
                )),
                span: Span::new(start, index),
            });
            continue;
        }
        if byte.is_ascii_digit()
            || (byte == b'.' && bytes.get(index + 1).is_some_and(u8::is_ascii_digit))
        {
            let start = index;
            let mut integer = true;
            while index < bytes.len() && bytes[index].is_ascii_digit() {
                index += 1;
            }
            if index < bytes.len() && bytes[index] == b'.' {
                integer = false;
                index += 1;
                while index < bytes.len() && bytes[index].is_ascii_digit() {
                    index += 1;
                }
            }
            if index < bytes.len() && (bytes[index] == b'e' || bytes[index] == b'E') {
                integer = false;
                let exponent = index;
                index += 1;
                if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
                    index += 1;
                }
                let digits = index;
                while index < bytes.len() && bytes[index].is_ascii_digit() {
                    index += 1;
                }
                if digits == index {
                    return Err(syntax(text, exponent, "malformed exponent"));
                }
            }
            let value = text[start..index]
                .parse::<f64>()
                .map_err(|_| syntax(text, start, "malformed number"))?;
            if !value.is_finite() {
                return Err(syntax(text, start, "non-finite number"));
            }
            tokens.push(Token {
                kind: TokenKind::Number { value, integer },
                span: Span::new(start, index),
            });
            continue;
        }
        if is_ident_start(byte) {
            let start = index;
            index += 1;
            while index < bytes.len() && is_ident_continue(bytes[index]) {
                index += 1;
            }
            tokens.push(Token {
                kind: TokenKind::Ident {
                    name: text[start..index].to_string(),
                    quoted: false,
                },
                span: Span::new(start, index),
            });
            continue;
        }
        let two = text.get(index..index + 2).unwrap_or("");
        if matches!(two, "!=" | "<>" | "<=" | ">=" | "||" | "==") {
            tokens.push(Token {
                kind: TokenKind::Symbol(two.to_string()),
                span: Span::new(index, index + 2),
            });
            index += 2;
            continue;
        }
        if matches!(
            byte,
            b',' | b'('
                | b')'
                | b'*'
                | b'='
                | b'<'
                | b'>'
                | b'+'
                | b'-'
                | b'/'
                | b'%'
                | b'.'
                | b';'
        ) {
            tokens.push(Token {
                kind: TokenKind::Symbol((byte as char).to_string()),
                span: Span::new(index, index + 1),
            });
            index += 1;
            continue;
        }
        return Err(syntax(
            text,
            index,
            &format!("unexpected character '{}'", byte as char),
        ));
    }
    Ok(tokens)
}

fn is_ident_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn is_ident_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'$'
}

pub fn syntax(text: &str, offset: usize, detail: &str) -> CadError {
    let near = text
        .get(offset..)
        .unwrap_or("")
        .chars()
        .take(24)
        .collect::<String>();
    Span::new(offset, offset);
    CadError::Unsupported(format!(
        "{}: {detail} near byte {offset} ({near:?})",
        SqlError::Syntax.marker()
    ))
}
