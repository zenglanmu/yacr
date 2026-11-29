#![allow(unused_imports, unused_macros)]
use super::*;

/// One trimmed non-empty name (the whole remainder, spaces allowed).
///
/// A single fully quoted token (`SET "A B"`) is unquoted here; an unquoted
/// remainder (`SET A B`) is taken verbatim as the one name, exactly as before.
pub(crate) fn single_name(rest: &str) -> Option<String> {
    let name = rest.trim();
    if name.is_empty() {
        return None;
    }
    if name.starts_with('"') {
        let tokens = split_quoted_tokens(name)?;
        if tokens.len() == 1 {
            return (!tokens[0].is_empty()).then(|| tokens[0].clone());
        }
    }
    Some(name.to_string())
}
/// Split one (optionally quoted) value token from the non-empty name list.
///
/// `LTYPE "My Style" WALLS` works because the quoted value keeps its space;
/// unquoted values keep the historical one-whitespace-token rule. The remainder
/// is rejoined with single spaces and handed to the comma-list parser.
pub(crate) fn split_quoted_value_and_rest(rest: &str) -> Option<(String, String)> {
    let tokens = split_quoted_tokens(rest.trim())?;
    if tokens.len() < 2 || tokens[0].is_empty() {
        return None;
    }
    let value = tokens[0].clone();
    let names = tokens[1..].join(" ");
    (!names.is_empty()).then_some((value, names))
}
/// One comma-separated layer-name list; entries trimmed, empty entries refused.
pub(crate) fn parse_layer_name_list(text: &str) -> Option<Vec<String>> {
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    let mut names = Vec::new();
    for part in text.split(',') {
        let name = part.trim();
        if name.is_empty() {
            return None;
        }
        names.push(name.to_string());
    }
    Some(names)
}
/// The `PLOT` flag: `Y`/`N` plus the layer grammar's flag words.
pub(crate) fn parse_plottable_value(value: &str) -> Option<bool> {
    match value.to_ascii_uppercase().as_str() {
        "Y" | "YES" | "TRUE" | "1" => Some(true),
        "N" | "NO" | "FALSE" | "0" => Some(false),
        _ => None,
    }
}
/// Parse a boolean sysvar value used by `SETVAR GRID|SNAP|ORTHO`: `ON`/`OFF`,
/// `1`/`0` (case-insensitive).
pub fn parse_sysvar_toggle(argument: &str) -> Option<bool> {
    match argument.trim().to_ascii_uppercase().as_str() {
        "ON" | "1" => Some(true),
        "OFF" | "0" => Some(false),
        _ => None,
    }
}
/// The stable refusal for a `SETVAR` value outside its variable's grammar.
pub fn invalid_setvar_value_reason(name: &str, value: &str, expected: &str) -> String {
    format!("invalid SETVAR {name} value '{value}' (expected {expected})")
}
/// Split `text` into whitespace-separated tokens, removing double quotes and
/// keeping quoted whitespace inside one token.
///
/// An unbalanced quote is refused (`None`). Empty unquoted runs are ignored; an
/// explicitly quoted empty token (`""`) is preserved as an empty string so the
/// caller can refuse it by name.
pub(crate) fn split_quoted_tokens(text: &str) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut token_started = false;
    for ch in text.chars() {
        match ch {
            '"' => {
                quoted = !quoted;
                token_started = true;
            }
            c if c.is_whitespace() && !quoted => {
                if token_started || !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                    token_started = false;
                }
            }
            c => {
                current.push(c);
                token_started = true;
            }
        }
    }
    if quoted {
        return None;
    }
    if token_started || !current.is_empty() {
        tokens.push(current);
    }
    Some(tokens)
}
