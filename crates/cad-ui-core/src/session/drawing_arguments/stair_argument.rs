//! `STAIR <x1> <y1> <x2> <y2> <width> <risers> <riser_height> [name]`.
//!
//! The baseline points are world XY coordinates (z = 0; the command resolves
//! the active work plane), `risers` is a strict positive unsigned integer, and
//! the optional name is the whole remainder (spaces preserved).

use cad_app::{ArchCommand, CommandId, CommandPayload, StairInput};
use cad_domain::Point3;

/// Parse one `STAIR` line, refusing a malformed value with `stair.payload`.
pub(crate) fn parse_stair_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 7 {
        return Err(format!(
            "stair.payload: STAIR takes <x1> <y1> <x2> <y2> <width> <risers> \
             <riser_height> [name]; got {text}"
        ));
    }
    let value = |index: usize| -> Result<f64, String> {
        super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "stair.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })
    };
    let x1 = value(0)?;
    let y1 = value(1)?;
    let x2 = value(2)?;
    let y2 = value(3)?;
    let width = value(4)?;
    let riser_token = parts[5];
    if riser_token.is_empty() || !riser_token.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(format!(
            "stair.payload: the riser count is not a positive integer: {riser_token}"
        ));
    }
    let risers: u32 = riser_token
        .parse()
        .map_err(|_| format!("stair.payload: the riser count is out of range: {riser_token}"))?;
    if risers == 0 {
        return Err(format!(
            "stair.payload: the riser count must be positive: {riser_token}"
        ));
    }
    let riser_height = value(6)?;
    let name = (parts.len() > 7).then(|| parts[7..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Stair(
        StairInput {
            start: Point3 {
                x: x1,
                y: y1,
                z: 0.0,
            },
            end: Point3 {
                x: x2,
                y: y2,
                z: 0.0,
            },
            width,
            risers,
            riser_height,
            name,
        },
    )))
}

impl super::super::CadSession {
    pub(crate) fn stair_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_stair_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("STAIR", CommandId::Stair, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
