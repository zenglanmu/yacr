//! `ELEVATION <name> <FRONT|BACK|LEFT|RIGHT|TOP>`: define one named elevation.

use cad_app::{CommandId, CommandPayload, ElevationInput};

impl super::super::CadSession {
    /// The name is the first token (no spaces); the direction is the second.
    pub(crate) fn elevation_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.len() != 2 {
            return self.refuse_argument(format!(
                "elevation.payload: ELEVATION takes <name> <FRONT|BACK|LEFT|RIGHT|TOP>; got {text}"
            ));
        }
        let direction = parts[1].to_ascii_uppercase();
        if !matches!(
            direction.as_str(),
            "FRONT" | "BACK" | "LEFT" | "RIGHT" | "TOP" | "PLAN"
        ) {
            return self.refuse_argument(format!(
                "elevation.direction: expected FRONT, BACK, LEFT, RIGHT or TOP, got {:?}",
                parts[1]
            ));
        }
        self.dispatch_typed_argument(
            "ELEVATION",
            CommandId::Elevation,
            CommandPayload::Architecture(cad_app::ArchCommand::ElevationView(ElevationInput {
                name: parts[0].to_string(),
                direction,
            })),
        )
    }
}
