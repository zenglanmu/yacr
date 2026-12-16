//! `CEILING <thickness>`: one slab from the selected closed profile.

use cad_app::{ArchCommand, CommandId, CommandPayload, SlabInput};

/// Parse the one signed decimal thickness, refusing anything else by marker.
pub(crate) fn parse_ceiling_argument(argument: &str, text: &str) -> Result<CommandPayload, String> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    if parts.len() != 1 {
        return Err(format!(
            "ceiling.payload: CEILING takes <thickness>; got {text}"
        ));
    }
    let thickness = super::super::commands::parse_signed_decimal(parts[0]).ok_or_else(|| {
        format!(
            "ceiling.payload: the thickness is not a number: {}",
            parts[0]
        )
    })?;
    Ok(CommandPayload::Architecture(ArchCommand::Ceiling(
        SlabInput { thickness },
    )))
}

impl super::super::CadSession {
    pub(crate) fn ceiling_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_ceiling_argument(argument, text) {
            Ok(payload) => self.dispatch_typed_argument("CEILING", CommandId::Ceiling, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
