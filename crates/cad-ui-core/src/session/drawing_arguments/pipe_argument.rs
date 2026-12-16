//! `PIPE` / `CONDUIT <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`.

use cad_app::{ArchCommand, CommandId, CommandPayload, PipeInput};
use cad_domain::Point3;

/// Parse one round MEP run, refusing a malformed value with the selector's own
/// payload marker.
pub(crate) fn parse_pipe_argument(
    argument: &str,
    text: &str,
    conduit: bool,
) -> Result<CommandPayload, String> {
    let marker = if conduit { "conduit" } else { "pipe" };
    let selector = if conduit { "CONDUIT" } else { "PIPE" };
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() < 7 {
        return Err(format!(
            "{marker}.payload: {selector} takes <x1> <y1> <z1> <x2> <y2> <z2> \
             <diameter> [name]; got {text}"
        ));
    }
    let mut values = [0.0f64; 7];
    for (index, value) in values.iter_mut().enumerate() {
        *value = super::super::commands::parse_signed_decimal(parts[index]).ok_or_else(|| {
            format!(
                "{marker}.payload: value {} is not a number: {}",
                index + 1,
                parts[index]
            )
        })?;
    }
    let name = (parts.len() > 7).then(|| parts[7..].join(" "));
    let input = PipeInput {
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
        diameter: values[6],
        name,
    };
    let command = if conduit {
        ArchCommand::Conduit(input)
    } else {
        ArchCommand::Pipe(input)
    };
    Ok(CommandPayload::Architecture(command))
}

impl super::super::CadSession {
    pub(crate) fn pipe_argument(
        &self,
        argument: &str,
        text: &str,
        conduit: bool,
    ) -> Result<(), String> {
        match parse_pipe_argument(argument, text, conduit) {
            Ok(payload) => self.dispatch_typed_argument(
                if conduit { "CONDUIT" } else { "PIPE" },
                if conduit {
                    CommandId::Conduit
                } else {
                    CommandId::Pipe
                },
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
