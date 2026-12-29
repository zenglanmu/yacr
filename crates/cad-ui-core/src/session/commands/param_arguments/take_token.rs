/// One token: `"quoted text with spaces"` or a bare whitespace-delimited run.
pub(crate) fn take_token(text: &str) -> Option<(String, &str)> {
    let trimmed = text.trim_start();
    if trimmed.is_empty() {
        return None;
    }
    if let Some(after) = trimmed.strip_prefix('"') {
        let end = after.find('"')?;
        return Some((after[..end].to_string(), &after[end + 1..]));
    }
    let end = trimmed.find(char::is_whitespace).unwrap_or(trimmed.len());
    Some((trimmed[..end].to_string(), &trimmed[end..]))
}
/// One rename target name: a single quoted token, or the whole remainder.
pub(crate) fn take_name(text: &str) -> Result<String, ParamArgumentError> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(ParamArgumentError::invalid("RENAME needs a new name"));
    }
    if trimmed.starts_with('"') {
        let (name, rest) = take_token(trimmed)
            .ok_or_else(|| ParamArgumentError::invalid("RENAME has an unterminated quoted name"))?;
        if !rest.trim().is_empty() {
            return Err(ParamArgumentError::invalid(
                "RENAME takes exactly one new name (quote a name with spaces)",
            ));
        }
        return Ok(name);
    }
    Ok(trimmed.to_string())
}
pub(crate) fn parse_kind(token: &str) -> Result<ParamKind, ParamArgumentError> {
    ParamKind::parse(&token.to_ascii_lowercase()).ok_or_else(|| {
        ParamArgumentError::invalid(format!(
            "unknown parameter kind {token:?} (expected length, number or angle)"
        ))
    })
}
pub(crate) fn parse_target(token: &str, resolve: &impl Fn(&str) -> Option<u64>) -> ParamTarget {
    if let Some(seq) = resolve(token) {
        return ParamTarget::Seq(seq);
    }
    match token.parse::<u64>() {
        Ok(seq) if seq >= 1 => ParamTarget::Seq(seq),
        _ => ParamTarget::Name(token.to_string()),
    }
}

// ---------------------------------------------------------------------------
// The expression text grammar.
// ---------------------------------------------------------------------------
/// Parse one arithmetic expression into the domain's [`Expr`] tree.
///
/// Grammar (precedence low → high):
///
/// ```text
/// expr    := term (('+' | '-') term)*
/// term    := unary (('*' | '/') unary)*
/// unary   := ('+' | '-') unary | power
/// power   := primary ('^' unary)?          (right-associative)
/// primary := number | name | 'pi' | '(' expr ')'
/// ```
///
/// A name resolves through `resolve` to a stored sequence; an unknown name is a
/// `param.unknown_reference` refusal (never a silent `0`). Numbers must be
/// finite. The tree is validated structurally by `Expr::validate_shape` when the
/// application builds the row; dimensions, cycles and reference budgets stay the
/// domain/database call.
pub fn parse_expression(
    text: &str,
    resolve: &impl Fn(&str) -> Option<u64>,
) -> Result<Expr, ParamArgumentError> {
    let tokens = tokenize_expression(text)?;
    let mut parser = ExpressionParser {
        tokens: &tokens,
        position: 0,
        resolve,
    };
    let expr = parser.parse_sum()?;
    if parser.position != tokens.len() {
        return Err(ParamArgumentError::invalid(format!(
            "unexpected token {:?} after the expression",
            tokens[parser.position]
        )));
    }
    expr.validate_shape().map_err(|error| {
        ParamArgumentError::invalid(format!("{}: {}", error.code(), error.detail()))
    })?;
    Ok(expr)
}
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ExpressionToken {
    Number(f64),
    Name(String),
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Open,
    Close,
}
impl std::fmt::Display for ExpressionToken {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Number(value) => write!(formatter, "{value}"),
            Self::Name(name) => formatter.write_str(name),
            Self::Plus => formatter.write_str("+"),
            Self::Minus => formatter.write_str("-"),
            Self::Star => formatter.write_str("*"),
            Self::Slash => formatter.write_str("/"),
            Self::Caret => formatter.write_str("^"),
            Self::Open => formatter.write_str("("),
            Self::Close => formatter.write_str(")"),
        }
    }
}
pub(crate) fn tokenize_expression(text: &str) -> Result<Vec<ExpressionToken>, ParamArgumentError> {
    let chars: Vec<char> = text.chars().collect();
    let mut tokens = Vec::new();
    let mut index = 0usize;
    while index < chars.len() {
        let current = chars[index];
        if current.is_whitespace() {
            index += 1;
            continue;
        }
        match current {
            '+' => {
                tokens.push(ExpressionToken::Plus);
                index += 1;
            }
            '-' => {
                tokens.push(ExpressionToken::Minus);
                index += 1;
            }
            '*' => {
                tokens.push(ExpressionToken::Star);
                index += 1;
            }
            '/' => {
                tokens.push(ExpressionToken::Slash);
                index += 1;
            }
            '^' => {
                tokens.push(ExpressionToken::Caret);
                index += 1;
            }
            '(' => {
                tokens.push(ExpressionToken::Open);
                index += 1;
            }
            ')' => {
                tokens.push(ExpressionToken::Close);
                index += 1;
            }
            _ if current.is_ascii_digit() || current == '.' => {
                let start = index;
                while index < chars.len() && (chars[index].is_ascii_digit() || chars[index] == '.')
                {
                    index += 1;
                }
                if index < chars.len() && (chars[index] == 'e' || chars[index] == 'E') {
                    index += 1;
                    if index < chars.len() && (chars[index] == '+' || chars[index] == '-') {
                        index += 1;
                    }
                    while index < chars.len() && chars[index].is_ascii_digit() {
                        index += 1;
                    }
                }
                let literal: String = chars[start..index].iter().collect();
                let value = literal.parse::<f64>().map_err(|_| {
                    ParamArgumentError::invalid(format!("{literal:?} is not a number"))
                })?;
                if !value.is_finite() {
                    return Err(ParamArgumentError::invalid(format!(
                        "{literal:?} is not a finite number"
                    )));
                }
                tokens.push(ExpressionToken::Number(value));
            }
            _ if current.is_ascii_alphabetic() || current == '_' => {
                let start = index;
                while index < chars.len()
                    && (chars[index].is_ascii_alphanumeric() || chars[index] == '_')
                {
                    index += 1;
                }
                tokens.push(ExpressionToken::Name(chars[start..index].iter().collect()));
            }
            other => {
                return Err(ParamArgumentError::invalid(format!(
                    "unexpected character {other:?} in the expression"
                )));
            }
        }
    }
    if tokens.is_empty() {
        return Err(ParamArgumentError::invalid("the expression is empty"));
    }
    Ok(tokens)
}
pub(crate) struct ExpressionParser<'a, F: Fn(&str) -> Option<u64>> {
    pub(crate) tokens: &'a [ExpressionToken],
    pub(crate) position: usize,
    pub(crate) resolve: &'a F,
}
