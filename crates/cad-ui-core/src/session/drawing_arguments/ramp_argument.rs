//! `RAMP <x1> <y1> <x2> <y2> <width> <rise> [name]`.

use cad_app::{ArchCommand, CommandId, CommandPayload, RampInput};
use cad_domain::Point3;

/// Parse one `RAMP` line, refusing a malformed value with `ramp.payload`.
pub(crate) fn parse_ramp_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 6 {
        return Err(format!(
            "ramp.payload: RAMP takes <x1> <y1> <x2> <y2> <width> <rise> [name]; got {text}"
        ));
    }
    let mut values = [0.0f64; 6];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "ramp.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    let name = (parts.len() > 6).then(|| parts[6..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Ramp(RampInput {
        start: Point3 {
            x: values[0],
            y: values[1],
            z: 0.0,
        },
        end: Point3 {
            x: values[2],
            y: values[3],
            z: 0.0,
        },
        width: values[4],
        rise: values[5],
        name,
    })))
}

impl super::super::CadSession {
    pub(crate) fn ramp_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_ramp_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("RAMP", CommandId::Ramp, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
