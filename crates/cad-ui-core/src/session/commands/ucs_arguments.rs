//! The typed `UCS`, `UCSMAN`, `PLAN` and `UCSICON` command-line grammars.
//!
//! Every parser here is pure and strict: it admits only the documented tokens
//! and never clamps, defaults or repairs. Coordinates and angles use the shared
//! signed-decimal grammar; the command layer owns the geometric/name semantics
//! (degenerate axes, unknown saved names, finite bases).

use cad_app::{PlanCommand, UcsCommand, UcsIconCommand};
use cad_domain::{Point3, WorldAxis};

use super::arguments::parse_signed_decimal;

/// `UCS <option>`: the user-coordinate-system selector.
pub const UCS_SELECTOR: &str = "UCS";
/// `UCSMAN <option>`: the named-UCS manager selector.
pub const UCSMAN_SELECTOR: &str = "UCSMAN";
/// `PLAN <option>`: the XY plan view selector.
pub const PLAN_SELECTOR: &str = "PLAN";
/// `UCSICON [ON|OFF|TOGGLE]`: the UCS icon visibility selector.
pub const UCSICON_SELECTOR: &str = "UCSICON";

/// Split the leading case-insensitive keyword from its trimmed remainder.
fn keyword_and_rest(text: &str) -> (&str, &str) {
    match text.find([' ', '\t']) {
        Some(index) => (&text[..index], text[index..].trim()),
        None => (text, ""),
    }
}

/// Parse `UCS ORIGIN|O x y [z]`: two or three signed decimals.
fn parse_origin(rest: &str) -> Option<UcsCommand> {
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    if tokens.len() != 2 && tokens.len() != 3 {
        return None;
    }
    let x = parse_signed_decimal(tokens[0])?;
    let y = parse_signed_decimal(tokens[1])?;
    let z = match tokens.get(2) {
        Some(token) => parse_signed_decimal(token)?,
        None => 0.0,
    };
    Some(UcsCommand::Origin(Point3 { x, y, z }))
}

/// Parse `UCS 3POINT|3 ox oy oz xx xy xz yx yy yz`: nine signed decimals.
fn parse_three_point(rest: &str) -> Option<UcsCommand> {
    let tokens: Vec<&str> = rest.split_whitespace().collect();
    if tokens.len() != 9 {
        return None;
    }
    let mut values = [0.0; 9];
    for (slot, token) in values.iter_mut().zip(tokens) {
        *slot = parse_signed_decimal(token)?;
    }
    Some(UcsCommand::ThreePoint {
        origin: Point3 {
            x: values[0],
            y: values[1],
            z: values[2],
        },
        x_point: Point3 {
            x: values[3],
            y: values[4],
            z: values[5],
        },
        y_point: Point3 {
            x: values[6],
            y: values[7],
            z: values[8],
        },
    })
}

/// Parse one `X|Y|Z <degrees>` rotation option.
fn parse_rotate(axis: WorldAxis, rest: &str) -> Option<UcsCommand> {
    let mut tokens = rest.split_whitespace();
    let degrees = parse_signed_decimal(tokens.next()?)?;
    if tokens.next().is_some() {
        return None;
    }
    Some(UcsCommand::Rotate { axis, degrees })
}

/// Parse one `UCS <option>` argument.
pub fn parse_ucs_argument(argument: &str) -> Option<UcsCommand> {
    let text = argument.trim();
    let (keyword, rest) = keyword_and_rest(text);
    match keyword.to_ascii_uppercase().as_str() {
        "WORLD" | "W" if rest.is_empty() => Some(UcsCommand::World),
        "ORIGIN" | "O" => parse_origin(rest),
        "3POINT" | "3" => parse_three_point(rest),
        "X" => parse_rotate(WorldAxis::X, rest),
        "Y" => parse_rotate(WorldAxis::Y, rest),
        "Z" => parse_rotate(WorldAxis::Z, rest),
        "SAVE" | "S" if !rest.is_empty() => Some(UcsCommand::Save(rest.to_string())),
        "RESTORE" | "R" if !rest.is_empty() => Some(UcsCommand::Restore(rest.to_string())),
        "DELETE" | "D" | "DEL" if !rest.is_empty() => Some(UcsCommand::Delete(rest.to_string())),
        "LIST" | "?" if rest.is_empty() => Some(UcsCommand::List),
        "PREVIOUS" | "P" if rest.is_empty() => Some(UcsCommand::Previous),
        _ => None,
    }
}

/// Parse one `UCSMAN <option>` argument: `LIST|?`, `RESTORE|R <name>` or
/// `DELETE|D|DEL <name>`.
pub fn parse_ucsman_argument(argument: &str) -> Option<UcsCommand> {
    let text = argument.trim();
    let (keyword, rest) = keyword_and_rest(text);
    match keyword.to_ascii_uppercase().as_str() {
        "LIST" | "?" if rest.is_empty() => Some(UcsCommand::List),
        "RESTORE" | "R" if !rest.is_empty() => Some(UcsCommand::Restore(rest.to_string())),
        "DELETE" | "D" | "DEL" if !rest.is_empty() => Some(UcsCommand::Delete(rest.to_string())),
        _ => None,
    }
}

/// Parse one `PLAN <option>` argument.
pub fn parse_plan_argument(argument: &str) -> Option<PlanCommand> {
    let text = argument.trim();
    let (keyword, rest) = keyword_and_rest(text);
    if !rest.is_empty() {
        return None;
    }
    match keyword.to_ascii_uppercase().as_str() {
        "CURRENT" | "C" | "UCS" | "U" => Some(PlanCommand::Current),
        "WORLD" | "W" => Some(PlanCommand::World),
        _ => None,
    }
}

/// Parse one `UCSICON <option>` argument.
pub fn parse_ucsicon_argument(argument: &str) -> Option<UcsIconCommand> {
    let text = argument.trim();
    let (keyword, rest) = keyword_and_rest(text);
    if !rest.is_empty() {
        return None;
    }
    match keyword.to_ascii_uppercase().as_str() {
        "ON" => Some(UcsIconCommand::On),
        "OFF" => Some(UcsIconCommand::Off),
        "TOGGLE" | "T" => Some(UcsIconCommand::Toggle),
        _ => None,
    }
}

/// The stable rejection reason for a `UCS` argument outside the grammar.
pub fn invalid_ucs_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (ucs.argument: UCS needs WORLD, ORIGIN x y [z], 3POINT ox \
         oy oz xx xy xz yx yy yz, X|Y|Z <degrees>, SAVE <name>, RESTORE <name>, DELETE <name>, \
         LIST or PREVIOUS)",
        text.trim()
    )
}

/// The stable rejection reason for a `UCSMAN` argument outside the grammar.
pub fn invalid_ucsman_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (ucsman.argument: UCSMAN needs LIST, RESTORE <name> or \
         DELETE <name>)",
        text.trim()
    )
}

/// The stable rejection reason for a `PLAN` argument outside the grammar.
pub fn invalid_plan_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (plan.argument: PLAN needs CURRENT, UCS or WORLD)",
        text.trim()
    )
}

/// The stable rejection reason for a `UCSICON` argument outside the grammar.
pub fn invalid_ucsicon_argument_reason(text: &str) -> String {
    format!(
        "unsupported CAD command: {} (ucsicon.argument: UCSICON needs ON, OFF or TOGGLE)",
        text.trim()
    )
}
