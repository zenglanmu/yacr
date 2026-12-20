//! The `INSERT <name>` / `BLOCK <name>` / `-INSERT <name> <x> <y> …` typed
//! grammars, split out of `arguments.rs` for the code-size gate.
//!
//! A bare `INSERT`/`BLOCK` is a point-then-name capture. The typed form only
//! carries the **name**: the session starts the same capture with that name
//! pending, so one click places/defines it and the name does not have to be
//! typed again. Nothing else is admitted; the command layer re-validates the
//! name (single line, non-empty, length limit, duplicate rules).
//!
//! `-INSERT` is the bounded one-line placement form:
//! `-INSERT <name> <x> <y> [SCALE <s>] [ROTATE <deg>]`. It places at `z = 0`
//! (the same plan placement as `INSERTCOMPONENT`), with uniform `SCALE`
//! defaulting to `1` and `ROTATE` in degrees defaulting to `0`. A name with
//! spaces is outside this form; use the interactive `INSERT` capture for it.
//! The command layer still owns every semantic refusal (unknown block, zero /
//! negative / non-finite / oversized scale, non-finite rotation).

/// The `INSERT <name>` selector.
pub const INSERT_SELECTOR: &str = "INSERT";

/// The `-INSERT <name> <x> <y> [SCALE <s>] [ROTATE <deg>]` selector.
pub const DASH_INSERT_SELECTOR: &str = "-INSERT";

/// The `BLOCK <name>` selector.
pub const BLOCK_SELECTOR: &str = "BLOCK";

/// Parse the block name of `INSERT <name>` / `BLOCK <name>`.
///
/// A trimmed, non-empty, single-line name; the caller passes it to the same
/// capture the bare selector starts, and the create command owns duplicates and
/// the length policy.
pub fn parse_block_name_argument(argument: &str) -> Option<String> {
    let name = argument.trim();
    if name.is_empty() || name.contains('\r') || name.contains('\n') {
        return None;
    }
    Some(name.to_string())
}

/// The stable rejection reason for an `INSERT`/`BLOCK` line outside the grammar.
pub fn invalid_block_name_argument_reason(selector: &str, text: &str) -> String {
    format!(
        "unsupported CAD command: {} ({selector} takes at most one trimmed block name, or no \
         argument for the point-then-name capture)",
        text.trim()
    )
}

/// The parsed one-line `-INSERT` placement.
#[derive(Debug, Clone, PartialEq)]
pub struct DashInsertArgument {
    /// The single-token block name.
    pub name: String,
    /// Insertion X (drawing units).
    pub x: f64,
    /// Insertion Y (drawing units).
    pub y: f64,
    /// Uniform scale applied to all three block axes.
    pub scale: [f64; 3],
    /// In-plane rotation about world +Z, in degrees.
    pub rotation_deg: f64,
}

/// Parse `-INSERT <name> <x> <y> [SCALE <s>] [ROTATE <deg>]`.
///
/// Name first, then the two coordinates; the `SCALE` and `ROTATE` options may
/// appear in either order, at most once each. Numeric tokens are parsed as
/// `f64` without a finiteness check here: the command layer owns the named
/// `insert.invalid_*` refusals, so `NaN`/`inf`/zero/negative values reach it
/// with the same sentence as a programmatic payload.
pub fn parse_dash_insert_argument(argument: &str) -> Option<DashInsertArgument> {
    if argument.contains('\r') || argument.contains('\n') {
        return None;
    }
    let mut parts = argument.split_whitespace();
    let name = parts.next()?;
    if name.is_empty() {
        return None;
    }
    let x = parts.next()?.parse::<f64>().ok()?;
    let y = parts.next()?.parse::<f64>().ok()?;
    let mut scale = [1.0; 3];
    let mut rotation_deg = 0.0;
    let mut scale_seen = false;
    let mut rotation_seen = false;
    while let Some(token) = parts.next() {
        match token.to_ascii_uppercase().as_str() {
            "SCALE" => {
                if scale_seen {
                    return None;
                }
                let value = parts.next()?.parse::<f64>().ok()?;
                scale = [value; 3];
                scale_seen = true;
            }
            "ROTATE" => {
                if rotation_seen {
                    return None;
                }
                rotation_deg = parts.next()?.parse::<f64>().ok()?;
                rotation_seen = true;
            }
            _ => return None,
        }
    }
    Some(DashInsertArgument {
        name: name.to_string(),
        x,
        y,
        scale,
        rotation_deg,
    })
}

/// The stable rejection reason for a `-INSERT` line outside the grammar.
pub fn invalid_dash_insert_argument_reason(selector: &str, text: &str) -> String {
    format!(
        "unsupported CAD command: {} ({selector} takes <name> <x> <y> [SCALE <s>] \
         [ROTATE <deg>])",
        text.trim()
    )
}
