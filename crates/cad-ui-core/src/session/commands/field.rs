//! `FIELD` typed-argument grammar.
//!
//! `FIELD` is one canonical selector (`CommandId::Extended(ExtendedCommandId::Field)`).
//! A bare `FIELD` is answered by the desktop chrome (it opens the Field
//! dialog); the typed form is the real creation line:
//!
//! ```text
//! FIELD <category> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]
//! ```
//!
//! * `<category>` is `DATE` or `DOCUMENT` (case-insensitive; the other
//!   categories are refused by the host with `field.unsupported_category`);
//! * `<name>` is the AcVar property (`Date`; `Title`, `Author`, `Subject`,
//!   `Keywords`, `Comments`); anything else is refused by the host with
//!   `field.unsupported_evaluator`;
//! * `FORMAT <fmt>` is optional. A picture with spaces is one quoted token
//!   (`FORMAT "dd MMM yyyy"`). The host validates the picture against its
//!   supported list (`field.unsupported_format`);
//! * `AT <x> <y>` is required by the host for a write (a line without it is
//!   refused with `field.needs_point`; no insertion point is invented). The
//!   parser accepts its absence so the host owns that named refusal;
//! * `HEIGHT <h>` is optional and overrides the session text height.
//!
//! Options may appear in any order after the two positional tokens, each at
//! most once. The parser only splits tokens; every semantic refusal is the
//! application's.

use cad_app::FieldCreate;
use cad_domain::Point3;

use super::arguments::split_quoted_tokens;

/// `FIELD`: the dynamic-field creation selector.
pub const FIELD_SELECTOR: &str = "FIELD";

fn finite_number(token: &str) -> Option<f64> {
    let value = token.trim().parse::<f64>().ok()?;
    value.is_finite().then_some(value)
}

/// Parse one typed `FIELD …` argument.
///
/// Returns `None` for a malformed line (missing category/name, an unknown
/// option word, an unbalanced quote, a non-numeric AT/HEIGHT token, or an
/// option repeated) so the session refuses it before any dispatch.
pub fn parse_field_argument(argument: &str) -> Option<FieldCreate> {
    let tokens = split_quoted_tokens(argument)?;
    if tokens.len() < 2 {
        return None;
    }
    let category = tokens[0].trim();
    let name = tokens[1].trim();
    if category.is_empty() || name.is_empty() {
        return None;
    }
    let mut format = String::new();
    let mut format_seen = false;
    let mut position = None;
    let mut height = None;
    let mut index = 2;
    while index < tokens.len() {
        let option = tokens[index].trim().to_ascii_uppercase();
        match option.as_str() {
            "FORMAT" => {
                if format_seen {
                    return None;
                }
                format = tokens.get(index + 1)?.clone();
                format_seen = true;
                index += 2;
            }
            "AT" => {
                if position.is_some() {
                    return None;
                }
                let x = finite_number(tokens.get(index + 1)?)?;
                let y = finite_number(tokens.get(index + 2)?)?;
                position = Some(Point3 { x, y, z: 0.0 });
                index += 3;
            }
            "HEIGHT" => {
                if height.is_some() {
                    return None;
                }
                height = Some(finite_number(tokens.get(index + 1)?)?);
                index += 2;
            }
            _ => return None,
        }
    }
    Some(FieldCreate {
        category: category.to_ascii_uppercase(),
        name: name.to_string(),
        format,
        position,
        height,
    })
}

/// The stable refusal for a `FIELD` line outside the typed grammar.
pub fn invalid_field_argument_reason(text: &str) -> String {
    format!(
        "field.invalid_argument: `{}` is not a FIELD line; the typed form is \
         `FIELD <DATE|DOCUMENT> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]` \
         (quote a format that contains spaces; nothing was written)",
        text.trim()
    )
}
