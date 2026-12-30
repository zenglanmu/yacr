//! The round-17 BIM typed lines: `KEYNOTELEADER <x> <y> <dx> <dy> <key>` and
//! `SPOTELEVATION <x> <y>`.
//!
//! * `KEYNOTELEADER` takes exactly five tokens: four signed decimals (`x`, `y`
//!   anchor and `dx`, `dy` label offset) and the key. The key uses the `KEYNOTE`
//!   rule: one trimmed token of `1..=64` characters with no control characters
//!   and no internal whitespace (`keynoteleader.key`); a count or number
//!   mismatch refuses `keynoteleader.payload`. Case is preserved.
//! * `SPOTELEVATION` takes exactly two signed decimals (`x`, `y` insertion
//!   coordinates); a count or number mismatch refuses `spotelevation.payload`.
//!   The elevation value itself comes from the active viewport work plane and
//!   is owned by the host.
//!
//! The host owns every semantic check (coordinate range, viewport lookup,
//! layer resolution and writes).

use cad_app::{
    ArchCommand, CommandId, CommandPayload, KeynoteLeaderInput, SpotElevationInput,
};

/// Longest accepted keynote-leader key, in characters (after trimming).
const KEYNOTELEADER_KEY_MAX_CHARS: usize = 64;

/// Whether `value` contains a control character in the declared range
/// `U+0000..=U+001F` or `U+007F..=U+009F`.
fn has_control_character(value: &str) -> bool {
    value
        .chars()
        .any(|character| matches!(character as u32, 0x00..=0x1f | 0x7f..=0x9f))
}

/// Parse one `KEYNOTELEADER <x> <y> <dx> <dy> <key>` line.
pub(crate) fn parse_keynote_leader_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 5 {
        return Err(format!(
            "keynoteleader.payload: KEYNOTELEADER takes exactly five tokens \
             <x> <y> <dx> <dy> <key>; got {text}"
        ));
    }
    let mut values = [0.0f64; 4];
    let axes = ["x", "y", "dx", "dy"];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "keynoteleader.payload: the {} value is not a number: {}",
                axes[index], parts[index]
            )
        })?;
    }
    let key = parts[4].trim();
    if key.is_empty()
        || key.chars().count() > KEYNOTELEADER_KEY_MAX_CHARS
        || has_control_character(key)
        || key.chars().any(char::is_whitespace)
    {
        return Err(format!(
            "keynoteleader.key: the key must be one token of 1..={KEYNOTELEADER_KEY_MAX_CHARS} \
             characters without control characters; got {text}"
        ));
    }
    Ok(CommandPayload::Architecture(ArchCommand::KeynoteLeader(
        KeynoteLeaderInput {
            x: values[0],
            y: values[1],
            dx: values[2],
            dy: values[3],
            key: key.to_string(),
        },
    )))
}

/// Parse one `SPOTELEVATION <x> <y>` line.
pub(crate) fn parse_spot_elevation_argument(
    argument: &str,
    text: &str,
) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 2 {
        return Err(format!(
            "spotelevation.payload: SPOTELEVATION takes exactly two tokens <x> <y>; got {text}"
        ));
    }
    let x = super::super::commands::parse_signed_decimal(parts[0]).ok_or_else(|| {
        format!(
            "spotelevation.payload: the x coordinate is not a number: {}",
            parts[0]
        )
    })?;
    let y = super::super::commands::parse_signed_decimal(parts[1]).ok_or_else(|| {
        format!(
            "spotelevation.payload: the y coordinate is not a number: {}",
            parts[1]
        )
    })?;
    Ok(CommandPayload::Architecture(ArchCommand::SpotElevation(
        SpotElevationInput { x, y },
    )))
}

impl super::super::CadSession {
    /// Apply one typed `KEYNOTELEADER <x> <y> <dx> <dy> <key>` line.
    pub(crate) fn keynote_leader_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_keynote_leader_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("KEYNOTELEADER", CommandId::KeynoteLeader, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }

    /// Apply one typed `SPOTELEVATION <x> <y>` line.
    pub(crate) fn spot_elevation_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_spot_elevation_argument(argument, text) {
            Ok(payload) => {
                self.dispatch_typed_argument("SPOTELEVATION", CommandId::SpotElevation, payload)
            }
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
