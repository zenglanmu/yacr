//! `FOOTING <x> <y> <width> <depth> <height> [name]`.

use cad_app::{ArchCommand, CommandId, CommandPayload, FootingInput};
use cad_domain::Point3;

/// Parse one `FOOTING` line, refusing a malformed value with `footing.payload`.
pub(crate) fn parse_footing_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 5 {
        return Err(format!(
            "footing.payload: FOOTING takes <x> <y> <width> <depth> <height> [name]; got {text}"
        ));
    }
    let mut values = [0.0f64; 5];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "footing.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    let name = (parts.len() > 5).then(|| parts[5..].join(" "));
    Ok(CommandPayload::Architecture(ArchCommand::Footing(
        FootingInput {
            center: Point3 {
                x: values[0],
                y: values[1],
                z: 0.0,
            },
            width: values[2],
            depth: values[3],
            height: values[4],
            name,
        },
    )))
}

impl super::super::CadSession {
    pub(crate) fn footing_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_footing_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("FOOTING", CommandId::Footing, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
