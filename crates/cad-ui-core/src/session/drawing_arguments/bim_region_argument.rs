//! `BIMAREA <name>` / `BIMSPACE <name>`: bind the selected closed boundary as
//! one region of the corresponding kind. The name is the whole trimmed
//! argument (spaces preserved); a bare selector keeps `CommandPayload::None`
//! so the command auto-names from the drawing.

use cad_app::{ArchCommand, CommandId, CommandPayload, RoomInput};

/// Parse one region name, refusing a blank argument with the selector's marker.
pub(crate) fn parse_bim_region_argument(
    argument: &str,
    text: &str,
    space: bool,
) -> Result<CommandPayload, String> {
    let marker = if space { "bimspace" } else { "bimarea" };
    let selector = if space { "BIMSPACE" } else { "BIMAREA" };
    let name = argument.trim();
    if name.is_empty() {
        return Err(format!(
            "{marker}.payload: {selector} takes <name>; got {text}"
        ));
    }
    let input = RoomInput {
        name: name.to_string(),
    };
    let command = if space {
        ArchCommand::BimSpace(input)
    } else {
        ArchCommand::BimArea(input)
    };
    Ok(CommandPayload::Architecture(command))
}

impl super::super::CadSession {
    pub(crate) fn bim_area_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_bim_region_argument(argument, text, false) {
            Ok(payload) => self.dispatch_typed_argument("BIMAREA", CommandId::BimArea, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }

    pub(crate) fn bim_space_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        match parse_bim_region_argument(argument, text, true) {
            Ok(payload) => self.dispatch_typed_argument("BIMSPACE", CommandId::BimSpace, payload),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
