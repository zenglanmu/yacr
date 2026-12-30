//! The round-20 BIM typed lines: `AREATAG <x> <y> <name...>` and
//! `SPACETAG <x> <y> <name...>`.
//!
//! Both take at least three tokens: signed-decimal `x` and `y`, then the
//! remaining name tokens joined by one space and trimmed. A count or number
//! mismatch refuses `areatag.payload` / `spacetag.payload`; an empty,
//! over-64-character or control-character name refuses `areatag.name` /
//! `spacetag.name`. Case and internal spaces are preserved.
//!
//! The host owns every semantic check (coordinate range, layer resolution and
//! the geometry/BIM write).

use cad_app::{ArchCommand, AreaTagInput, CommandId, CommandPayload, SpaceTagInput};

/// Longest accepted annotation name, in characters (after trimming).
const NAME_MAX_CHARS: usize = 64;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Parse one `AREATAG <x> <y> <name...>` line.
pub(crate) fn parse_area_tag_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(format!(
            "areatag.payload: AREATAG takes <x> <y> <name...>; got {text}"
        ));
    }
    let x = super::super::commands::parse_signed_decimal(parts[0]).ok_or_else(|| {
        format!(
            "areatag.payload: the x coordinate is not a signed decimal: {}",
            parts[0]
        )
    })?;
    let y = super::super::commands::parse_signed_decimal(parts[1]).ok_or_else(|| {
        format!(
            "areatag.payload: the y coordinate is not a signed decimal: {}",
            parts[1]
        )
    })?;
    let name = parts[2..].join(" ");
    let name = name.trim();
    if name.is_empty() || name.chars().count() > NAME_MAX_CHARS || has_control_character(name) {
        return Err(format!(
            "areatag.name: the area name must be 1..={NAME_MAX_CHARS} characters without control \
             characters; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(ArchCommand::AreaTag(
        AreaTagInput {
            x,
            y,
            name: name.to_string(),
        },
    )))
}

/// Parse one `SPACETAG <x> <y> <name...>` line.
pub(crate) fn parse_space_tag_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 3 {
        return Err(format!(
            "spacetag.payload: SPACETAG takes <x> <y> <name...>; got {text}"
        ));
    }
    let x = super::super::commands::parse_signed_decimal(parts[0]).ok_or_else(|| {
        format!(
            "spacetag.payload: the x coordinate is not a signed decimal: {}",
            parts[0]
        )
    })?;
    let y = super::super::commands::parse_signed_decimal(parts[1]).ok_or_else(|| {
        format!(
            "spacetag.payload: the y coordinate is not a signed decimal: {}",
            parts[1]
        )
    })?;
    let name = parts[2..].join(" ");
    let name = name.trim();
    if name.is_empty() || name.chars().count() > NAME_MAX_CHARS || has_control_character(name) {
        return Err(format!(
            "spacetag.name: the space name must be 1..={NAME_MAX_CHARS} characters without control \
             characters; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(ArchCommand::SpaceTag(
        SpaceTagInput {
            x,
            y,
            name: name.to_string(),
        },
    )))
}

impl super::super::CadSession {
    /// Apply one typed `AREATAG <x> <y> <name...>` line.
    pub(crate) fn area_tag_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_area_tag_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("AREATAG", CommandId::AreaTag, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SPACETAG <x> <y> <name...>` line.
    pub(crate) fn space_tag_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_space_tag_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("SPACETAG", CommandId::SpaceTag, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
