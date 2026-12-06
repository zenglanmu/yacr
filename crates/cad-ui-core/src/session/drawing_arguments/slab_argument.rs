//! `FLOOR [thickness]` / `ROOF [thickness]`: one slab from the selected profile.

use cad_app::{ArchCommand, CommandId, CommandPayload, SlabInput};

impl super::super::CadSession {
    pub(crate) fn slab_argument(
        &self,
        argument: &str,
        text: &str,
        floor: bool,
    ) -> Result<(), String> {
        let trimmed = argument.trim();
        let thickness = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.parse::<f64>().map_err(|_| {
                format!(
                    "{}.payload: the thickness is not a number: {trimmed}",
                    if floor { "floor" } else { "roof" }
                )
            })?)
        };
        let _ = text;
        let payload = match thickness {
            Some(thickness) => CommandPayload::Architecture(if floor {
                ArchCommand::Floor(SlabInput { thickness })
            } else {
                ArchCommand::Roof(SlabInput { thickness })
            }),
            None => CommandPayload::None,
        };
        self.dispatch_typed_argument(
            if floor { "FLOOR" } else { "ROOF" },
            if floor {
                CommandId::Floor
            } else {
                CommandId::Roof
            },
            payload,
        )
    }
}
