//! `DUCT` / `CABLETRAY <x1> <y1> <z1> <x2> <y2> <z2> <width> <height> [name]`.

use cad_app::{ArchCommand, CommandId, CommandPayload, DuctInput};
use cad_domain::Point3;

/// Parse one rectangular MEP run, refusing a malformed value with the
/// selector's own payload marker.
pub(crate) fn parse_duct_argument(
    argument: &str,
    text: &str,
    cable_tray: bool,
) -> Result<CommandPayload, String> {
    let marker = if cable_tray { "cabletray" } else { "duct" };
    let selector = if cable_tray { "CABLETRAY" } else { "DUCT" };
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 8 {
        return Err(format!(
            "{marker}.payload: {selector} takes <x1> <y1> <z1> <x2> <y2> <z2> \
             <width> <height> [name]; got {text}"
        ));
    }
    let mut values = [0.0f64; 8];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "{marker}.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    let name = (parts.len() > 8).then(|| parts[8..].join(" "));
    let input = DuctInput {
        start: Point3 {
            x: values[0],
            y: values[1],
            z: values[2],
        },
        end: Point3 {
            x: values[3],
            y: values[4],
            z: values[5],
        },
        width: values[6],
        height: values[7],
        name,
    };
    let command = if cable_tray {
        ArchCommand::CableTray(input)
    } else {
        ArchCommand::Duct(input)
    };
    Ok(CommandPayload::Architecture(command))
}

impl super::super::CadSession {
    pub(crate) fn duct_argument(
        &self,
        argument: &str,
        text: &str,
        cable_tray: bool,
    ) -> Result<(), String> {
        match parse_duct_argument(argument, text, cable_tray) {
            Ok(payload) => self.dispatch_typed_argument(
                if cable_tray { "CABLETRAY" } else { "DUCT" },
                if cable_tray {
                    CommandId::CableTray
                } else {
                    CommandId::Duct
                },
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
