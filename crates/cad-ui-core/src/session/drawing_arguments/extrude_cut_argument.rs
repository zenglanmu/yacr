//! `EXTRUDECUT <depth>`: the optional blind depth for the selected closed
//! planar profile and target solid body.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::super::commands::{parse_extrudecut_depth_argument, EXTRUDECUT_SELECTOR};

impl super::super::CadSession {
    /// Parse one typed `EXTRUDECUT <depth>` line and dispatch the existing
    /// `ExtrudeCut` command with the blind depth payload. The selection,
    /// profile plane and target-body side stay host decisions; an argument
    /// outside the grammar is refused before IPC and changes nothing.
    pub(crate) fn extrudecut_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        let depth = match parse_extrudecut_depth_argument(argument) {
            Ok(depth) => depth,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            EXTRUDECUT_SELECTOR,
            CommandId::Extended(ExtendedCommandId::ExtrudeCut),
            CommandPayload::ExtrudeCutDepth(depth),
        )
    }
}
