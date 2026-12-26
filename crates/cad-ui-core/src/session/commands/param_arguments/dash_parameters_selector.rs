#![allow(unused_imports, unused_macros)]
use super::*;

/// The `-PARAMETERS` selector (the dashed command-line spelling).
pub const DASH_PARAMETERS_SELECTOR: &str = "-PARAMETERS";
/// One parameter target of a write form.
///
/// A name that the current document knows is resolved to its sequence during
/// parsing (exact match); an unknown token that is not a positive integer stays a
/// [`ParamTarget::Name`], so the session can refuse it with the precise
/// `param.unknown_name` reason instead of guessing a sequence. A token that *is*
/// a positive integer is accepted as a sequence even when no such row exists; the
/// application then refuses it with `param.unknown_reference`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParamTarget {
    /// A resolved or explicitly typed sequence.
    Seq(u64),
    /// An unresolved name (the session refuses it by name).
    Name(String),
}
/// One `-PARAMETERS` typed line.
#[derive(Debug, Clone, PartialEq)]
pub enum DashParametersOps {
    /// The read-only list form (`?`/`LIST`).
    List,
    /// `NEW <name> <kind> <expr>`.
    Create {
        name: String,
        kind: ParamKind,
        expr: Expr,
    },
    /// `SET <target> <expr>`.
    SetValue { target: ParamTarget, expr: Expr },
    /// `RENAME <target> <name>`.
    Rename { target: ParamTarget, name: String },
    /// `DELETE <target>`.
    Delete { target: ParamTarget },
    /// `CONFIG [<name>]`: activate one configuration, or the base table with no
    /// name. Runtime evaluation mode, not a parameter-table edit.
    Config { name: Option<String> },
    /// `CONFIGNEW <name> [PARENT <parent>]`: add one empty named configuration.
    /// This is a stored table edit, not a runtime mode.
    ConfigCreate {
        name: String,
        parent: Option<String>,
    },
    /// `CONFIGRENAME <name> <new-name>`: rename one stored configuration and
    /// every child that names it as its parent.
    ConfigRename { name: String, next: String },
    /// `CONFIGDELETE <name>`: remove one stored configuration.
    ConfigDelete { name: String },
    /// `CONFIGDESC <name> [<description...>]`: set (or clear, with no
    /// description) one stored configuration's free-form description. Stored
    /// metadata, not a runtime mode.
    ConfigDesc { name: String, description: String },
    /// `CONFIGSET <config> <target> <expr>`: set one stored configuration's
    /// override for a base parameter. Stored table data, not a runtime mode.
    ConfigSet {
        name: String,
        target: ParamTarget,
        expr: Expr,
    },
    /// `CONFIGUNSET <config> <target>`: remove one stored configuration's
    /// override for a base parameter.
    ConfigUnset { name: String, target: ParamTarget },
    /// `CONFIGSUPPRESS <config> <target>`: suppress one base parameter in a
    /// stored configuration. Stored table data, not a runtime mode.
    ConfigSuppress { name: String, target: ParamTarget },
    /// `CONFIGUNSUPPRESS <config> <target>`: remove one stored configuration's
    /// suppression of a base parameter.
    ConfigUnsuppress { name: String, target: ParamTarget },
    /// `CONFIGPARENT <config> <parent|NONE>`: reset one stored configuration's
    /// parent link. A bare `NONE` (case-insensitive) clears the parent; a
    /// quoted `"NONE"` is a literal configuration name. Stored table data, not
    /// a runtime mode.
    ConfigParent {
        name: String,
        parent: Option<String>,
    },
}
/// A refusal carrying one stable `param.*` marker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParamArgumentError {
    code: &'static str,
    detail: String,
}
impl ParamArgumentError {
    pub(crate) fn invalid(detail: impl Into<String>) -> Self {
        Self {
            code: "param.invalid_value",
            detail: detail.into(),
        }
    }

    pub(crate) fn unknown_reference(detail: impl Into<String>) -> Self {
        Self {
            code: "param.unknown_reference",
            detail: detail.into(),
        }
    }

    /// The stable marker (`param.invalid_value` / `param.unknown_reference`).
    pub fn code(&self) -> &'static str {
        self.code
    }

    /// Human-readable context. Not part of the contract.
    pub fn detail(&self) -> &str {
        &self.detail
    }
}
/// Parse the argument of a `-PARAMETERS` line.
///
/// `resolve` maps an exact parameter name to its stored sequence; it is the
/// caller's read of the authoritative table (the session's projection), so this
/// parser stays pure and a test can supply a fixed table.
pub fn parse_dash_parameters_argument(
    argument: &str,
    resolve: impl Fn(&str) -> Option<u64>,
) -> Result<DashParametersOps, ParamArgumentError> {
    let text = argument.trim();
    if text.is_empty() {
        return Err(ParamArgumentError::invalid(
            "-PARAMETERS needs ?/LIST or one option: NEW, SET, RENAME, DELETE, CONFIG, \
             CONFIGNEW, CONFIGRENAME, CONFIGDELETE, CONFIGDESC, CONFIGSET, CONFIGUNSET, \
             CONFIGSUPPRESS, CONFIGUNSUPPRESS or CONFIGPARENT",
        ));
    }
    let (keyword, rest) = take_token(text)
        .ok_or_else(|| ParamArgumentError::invalid("missing -PARAMETERS option"))?;
    match keyword.to_ascii_uppercase().as_str() {
        "?" | "LIST" => {
            if !rest.trim().is_empty() {
                return Err(ParamArgumentError::invalid(
                    "the -PARAMETERS list form takes no further arguments",
                ));
            }
            Ok(DashParametersOps::List)
        }
        "NEW" | "N" => {
            let (name, rest) = take_token(rest).ok_or_else(|| {
                ParamArgumentError::invalid("NEW needs a name, a kind and an expression")
            })?;
            let (kind, rest) = take_token(rest).ok_or_else(|| {
                ParamArgumentError::invalid("NEW needs a kind after the name (length|number|angle)")
            })?;
            let kind = parse_kind(&kind)?;
            let expr_text = rest.trim();
            if expr_text.is_empty() {
                return Err(ParamArgumentError::invalid(
                    "NEW needs an expression after the kind",
                ));
            }
            Ok(DashParametersOps::Create {
                name,
                kind,
                expr: parse_expression(expr_text, &resolve)?,
            })
        }
        "SET" | "S" => {
            let (target, rest) = take_token(rest).ok_or_else(|| {
                ParamArgumentError::invalid("SET needs a target and an expression")
            })?;
            let expr_text = rest.trim();
            if expr_text.is_empty() {
                return Err(ParamArgumentError::invalid(
                    "SET needs an expression after the target",
                ));
            }
            Ok(DashParametersOps::SetValue {
                target: parse_target(&target, &resolve),
                expr: parse_expression(expr_text, &resolve)?,
            })
        }
        "RENAME" | "R" => {
            let (target, rest) = take_token(rest).ok_or_else(|| {
                ParamArgumentError::invalid("RENAME needs a target and a new name")
            })?;
            let name = take_name(rest)?;
            Ok(DashParametersOps::Rename {
                target: parse_target(&target, &resolve),
                name,
            })
        }
        "CONFIG" if rest.trim().is_empty() => Ok(DashParametersOps::Config { name: None }),
        "CONFIG" => Ok(DashParametersOps::Config {
            name: Some(take_name(rest)?),
        }),
        "CONFIGNEW" => parse_config_create(rest),
        "CONFIGDESC" => parse_config_description(rest),
        "CONFIGSET" => parse_config_set(rest, &resolve),
        "CONFIGUNSET" => parse_config_unset(rest, &resolve),
        "CONFIGSUPPRESS" => parse_config_suppress(rest, &resolve),
        "CONFIGUNSUPPRESS" => parse_config_unsuppress(rest, &resolve),
        "CONFIGPARENT" => parse_config_parent(rest),
        "CONFIGRENAME" => {
            let (name, rest) = take_token(rest).ok_or_else(|| {
                ParamArgumentError::invalid("CONFIGRENAME needs a name and a new name")
            })?;
            let (next, rest) = take_token(rest).ok_or_else(|| {
                ParamArgumentError::invalid("CONFIGRENAME needs a new name after the old name")
            })?;
            if !rest.trim().is_empty() {
                return Err(ParamArgumentError::invalid(
                    "CONFIGRENAME takes exactly two names",
                ));
            }
            Ok(DashParametersOps::ConfigRename { name, next })
        }
        "CONFIGDELETE" => {
            let (name, rest) = take_token(rest)
                .ok_or_else(|| ParamArgumentError::invalid("CONFIGDELETE needs a name"))?;
            if !rest.trim().is_empty() {
                return Err(ParamArgumentError::invalid(
                    "CONFIGDELETE takes exactly one name",
                ));
            }
            Ok(DashParametersOps::ConfigDelete { name })
        }
        "DELETE" | "D" => {
            let (target, rest) = take_token(rest)
                .ok_or_else(|| ParamArgumentError::invalid("DELETE needs a target"))?;
            if !rest.trim().is_empty() {
                return Err(ParamArgumentError::invalid(
                    "DELETE takes exactly one target",
                ));
            }
            Ok(DashParametersOps::Delete {
                target: parse_target(&target, &resolve),
            })
        }
        other => Err(ParamArgumentError::invalid(format!(
            "unknown -PARAMETERS option {other:?} (expected NEW, SET, RENAME, DELETE, CONFIG, \
             CONFIGNEW, CONFIGRENAME, CONFIGDELETE, CONFIGDESC, CONFIGSET, CONFIGUNSET, \
             CONFIGSUPPRESS, CONFIGUNSUPPRESS or CONFIGPARENT)"
        ))),
    }
}
/// `CONFIGNEW <name> [PARENT <parent>]`.
fn parse_config_create(rest: &str) -> Result<DashParametersOps, ParamArgumentError> {
    let (name, rest) =
        take_token(rest).ok_or_else(|| ParamArgumentError::invalid("CONFIGNEW needs a name"))?;
    if rest.trim().is_empty() {
        return Ok(DashParametersOps::ConfigCreate { name, parent: None });
    }
    let (keyword, rest) =
        take_token(rest).ok_or_else(|| ParamArgumentError::invalid("CONFIGNEW needs a name"))?;
    if !keyword.eq_ignore_ascii_case("PARENT") {
        return Err(ParamArgumentError::invalid(
            "CONFIGNEW takes one name and an optional PARENT <parent>",
        ));
    }
    let (parent, rest) = take_token(rest)
        .ok_or_else(|| ParamArgumentError::invalid("CONFIGNEW PARENT needs a parent name"))?;
    if !rest.trim().is_empty() {
        return Err(ParamArgumentError::invalid(
            "CONFIGNEW takes one name and an optional PARENT <parent>",
        ));
    }
    Ok(DashParametersOps::ConfigCreate {
        name,
        parent: Some(parent),
    })
}
/// `CONFIGDESC <name> [<description...>]`.
///
/// The name is one bare token or one double-quoted token; everything after it
/// (trimmed) is the description, so the text may contain spaces. An empty
/// description clears the stored value. A control character is a grammar
/// refusal, matching the domain's own `param.config_description` rule (the
/// domain still owns the byte budget and the unknown-name refusal).
fn parse_config_description(rest: &str) -> Result<DashParametersOps, ParamArgumentError> {
    let (name, tail) = take_config_name(rest)?;
    if name.chars().any(char::is_control) {
        return Err(ParamArgumentError::invalid(
            "CONFIGDESC name must not contain control characters",
        ));
    }
    let description = tail.trim();
    if description.chars().any(char::is_control) {
        return Err(ParamArgumentError::invalid(
            "CONFIGDESC description must not contain control characters",
        ));
    }
    Ok(DashParametersOps::ConfigDesc {
        name,
        description: description.to_string(),
    })
}
/// `CONFIGSET <config> <target> <expr>`.
///
/// The configuration name is one token (quote a name with spaces); the target
/// is an exact parameter name or a positive sequence, resolved exactly like
/// `SET`; the remaining text is one arithmetic expression parsed by the shared
/// expression grammar.
fn parse_config_set(
    rest: &str,
    resolve: &impl Fn(&str) -> Option<u64>,
) -> Result<DashParametersOps, ParamArgumentError> {
    let (name, rest) = take_token(rest).ok_or_else(|| {
        ParamArgumentError::invalid(
            "CONFIGSET needs a configuration name, a parameter target and an expression",
        )
    })?;
    if name.is_empty() {
        return Err(ParamArgumentError::invalid(
            "CONFIGSET needs a non-empty configuration name",
        ));
    }
    if name.chars().any(char::is_control) {
        return Err(ParamArgumentError::invalid(
            "CONFIGSET configuration name must not contain control characters",
        ));
    }
    let (target, rest) = take_token(rest).ok_or_else(|| {
        ParamArgumentError::invalid(
            "CONFIGSET needs a parameter target after the configuration name",
        )
    })?;
    let expr_text = rest.trim();
    if expr_text.is_empty() {
        return Err(ParamArgumentError::invalid(
            "CONFIGSET needs an expression after the parameter target",
        ));
    }
    Ok(DashParametersOps::ConfigSet {
        name,
        target: parse_target(&target, resolve),
        expr: parse_expression(expr_text, resolve)?,
    })
}
/// `CONFIGUNSET <config> <target>`.
fn parse_config_unset(
    rest: &str,
    resolve: &impl Fn(&str) -> Option<u64>,
) -> Result<DashParametersOps, ParamArgumentError> {
    let (name, target) = take_config_and_target(rest, "CONFIGUNSET")?;
    Ok(DashParametersOps::ConfigUnset {
        name,
        target: parse_target(&target, resolve),
    })
}
/// `CONFIGSUPPRESS <config> <target>`.
fn parse_config_suppress(
    rest: &str,
    resolve: &impl Fn(&str) -> Option<u64>,
) -> Result<DashParametersOps, ParamArgumentError> {
    let (name, target) = take_config_and_target(rest, "CONFIGSUPPRESS")?;
    Ok(DashParametersOps::ConfigSuppress {
        name,
        target: parse_target(&target, resolve),
    })
}
/// `CONFIGUNSUPPRESS <config> <target>`.
fn parse_config_unsuppress(
    rest: &str,
    resolve: &impl Fn(&str) -> Option<u64>,
) -> Result<DashParametersOps, ParamArgumentError> {
    let (name, target) = take_config_and_target(rest, "CONFIGUNSUPPRESS")?;
    Ok(DashParametersOps::ConfigUnsuppress {
        name,
        target: parse_target(&target, resolve),
    })
}
/// `CONFIGPARENT <config> <parent|NONE>`.
///
/// Both operands are one token each (quote a name with spaces). A bare operand
/// equal to `NONE` (case-insensitive) clears the configuration's parent; a
/// double-quoted `"NONE"` is the literal configuration name `NONE`, matching
/// the host's stored-name rule. The configuration name follows the same
/// non-empty/control-character rules as the other configuration forms; the
/// parent operand is held to the same rules. Whether the names exist and
/// whether the link closes a cycle stay the table/database call, exactly like
/// `CONFIGNEW ... PARENT`.
fn parse_config_parent(rest: &str) -> Result<DashParametersOps, ParamArgumentError> {
    let (name, rest) = take_token(rest).ok_or_else(|| {
        ParamArgumentError::invalid(
            "CONFIGPARENT needs a configuration name and a parent name or NONE",
        )
    })?;
    if name.is_empty() {
        return Err(ParamArgumentError::invalid(
            "CONFIGPARENT needs a non-empty configuration name",
        ));
    }
    if name.chars().any(char::is_control) {
        return Err(ParamArgumentError::invalid(
            "CONFIGPARENT configuration name must not contain control characters",
        ));
    }
    let tail = rest.trim_start();
    if tail.is_empty() {
        return Err(ParamArgumentError::invalid(
            "CONFIGPARENT needs a parent name or NONE after the configuration name",
        ));
    }
    let quoted = tail.starts_with('"');
    let (parent_token, rest) = take_token(tail).ok_or_else(|| {
        ParamArgumentError::invalid("CONFIGPARENT has an unterminated quoted parent name")
    })?;
    if !rest.trim().is_empty() {
        return Err(ParamArgumentError::invalid(
            "CONFIGPARENT takes exactly a configuration name and a parent name or NONE",
        ));
    }
    if parent_token.is_empty() {
        return Err(ParamArgumentError::invalid(
            "CONFIGPARENT needs a non-empty parent name",
        ));
    }
    if parent_token.chars().any(char::is_control) {
        return Err(ParamArgumentError::invalid(
            "CONFIGPARENT parent name must not contain control characters",
        ));
    }
    let parent = if !quoted && parent_token.eq_ignore_ascii_case("NONE") {
        None
    } else {
        Some(parent_token)
    };
    Ok(DashParametersOps::ConfigParent { name, parent })
}
/// Exactly `<config> <target>` for the two-operand configuration forms.
///
/// The configuration name is one token (quote a name with spaces); the target
/// is parsed by the caller (`parse_target`, the same exact-name/sequence rule
/// as `SET`). An empty or control-character configuration name and a missing or
/// extra operand are grammar refusals.
fn take_config_and_target(
    rest: &str,
    option: &str,
) -> Result<(String, String), ParamArgumentError> {
    let (name, rest) = take_token(rest).ok_or_else(|| {
        ParamArgumentError::invalid(format!(
            "{option} needs a configuration name and a parameter target"
        ))
    })?;
    if name.is_empty() {
        return Err(ParamArgumentError::invalid(format!(
            "{option} needs a non-empty configuration name"
        )));
    }
    if name.chars().any(char::is_control) {
        return Err(ParamArgumentError::invalid(format!(
            "{option} configuration name must not contain control characters"
        )));
    }
    let (target, rest) = take_token(rest).ok_or_else(|| {
        ParamArgumentError::invalid(format!(
            "{option} needs a parameter target after the configuration name"
        ))
    })?;
    if !rest.trim().is_empty() {
        return Err(ParamArgumentError::invalid(format!(
            "{option} takes exactly a configuration name and a parameter target"
        )));
    }
    Ok((name, target))
}
/// One `CONFIGDESC` name: a bare token or a double-quoted token, plus the
/// remainder (the description tail).
///
/// Unlike [`take_name`] (whose name is the whole remainder), text after the
/// name is the description rather than a refusal.
fn take_config_name(text: &str) -> Result<(String, &str), ParamArgumentError> {
    let trimmed = text.trim_start();
    if trimmed.is_empty() {
        return Err(ParamArgumentError::invalid("CONFIGDESC needs a name"));
    }
    if trimmed.starts_with('"') {
        let (name, tail) = take_token(trimmed).ok_or_else(|| {
            ParamArgumentError::invalid("CONFIGDESC has an unterminated quoted name")
        })?;
        if name.is_empty() {
            return Err(ParamArgumentError::invalid(
                "CONFIGDESC needs a non-empty configuration name",
            ));
        }
        return Ok((name, tail));
    }
    let (name, tail) = take_token(trimmed)
        .ok_or_else(|| ParamArgumentError::invalid("CONFIGDESC needs a name"))?;
    Ok((name, tail))
}
/// The stable refusal for a `-PARAMETERS` argument outside the grammar.
pub fn invalid_dash_parameters_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (-PARAMETERS takes ?/LIST or one option: \
         NEW <name> <length|number|angle> <expr>, SET <target> <expr>, RENAME <target> <name>, \
         DELETE <target>, CONFIG [<name>], CONFIGNEW <name> [PARENT <parent>], \
         CONFIGRENAME <name> <new-name>, CONFIGDELETE <name>, CONFIGDESC <name> \
         [<description...>], CONFIGSET <config> <target> <expr>, CONFIGUNSET <config> \
         <target>, CONFIGSUPPRESS <config> <target>, CONFIGUNSUPPRESS <config> <target> \
         or CONFIGPARENT <config> <parent|NONE>; \
         <target> is an exact name or a sequence and <expr> is a number or an arithmetic \
         expression over parameter names)",
        text.trim()
    )
}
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
