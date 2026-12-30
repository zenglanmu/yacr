//! The round-31 BIM typed line:
//! `MULLION <x> <y> <z> <height> <width> <depth> [name...]`.
//!
//! Every numeric token is a finite signed decimal (the same
//! `parse_signed_decimal` shape `ZOOM`/`SNAPUNIT` use: no exponent, no bare
//! `.`/`5.`); the host owns the coordinate/positive-size bounds and reports
//! `mullion.x`/`mullion.y`/`mullion.z`/`mullion.size`. The remaining tokens
//! join with one space and trim into the optional name; the host owns the
//! `mullion.name` validation (`1..=64` characters, no control characters),
//! while the name tokens are passed through unchanged.

use cad_app::{ArchCommand, CommandId, CommandPayload, MullionInput};

/// Parse one `MULLION <x> <y> <z> <height> <width> <depth> [name...]` line.
pub(crate) fn parse_mullion_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 6 {
        return Err(format!(
            "mullion.payload: MULLION takes <x> <y> <z> <height> <width> <depth> [name...]; got {text}"
        ));
    }
    let mut values = [0.0f64; 6];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "mullion.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    let name = (parts.len() > 6).then(|| parts[6..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Mullion(
        MullionInput {
            x: values[0],
            y: values[1],
            z: values[2],
            height: values[3],
            width: values[4],
            depth: values[5],
            name,
        },
    )))
}

impl super::super::CadSession {
    /// Apply one typed `MULLION <x> <y> <z> <height> <width> <depth> [name...]`
    /// line.
    pub(crate) fn mullion_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_mullion_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("MULLION", CommandId::Mullion, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
