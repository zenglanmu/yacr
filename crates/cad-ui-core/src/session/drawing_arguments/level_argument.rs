//! `LEVEL <elevation> [name]`.

use cad_app::{CommandId, CommandPayload, LevelInput};

impl super::super::CadSession {
    /// The elevation is a signed world-unit Z; the optional name is the whole
    /// remainder.
    pub(crate) fn level_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let parts: Vec<&str> = argument.split_whitespace().collect();
        if parts.is_empty() {
            return self.refuse_argument(format!(
                "level.payload: LEVEL takes <elevation> [name]; got {text}"
            ));
        }
        let elevation = parts[0].parse::<f64>().map_err(|_| {
            format!(
                "level.elevation: the elevation is not a number: {}",
                parts[0]
            )
        })?;
        let name = (parts.len() > 1).then(|| parts[1..].join(" "));
        self.dispatch_typed_argument(
            "LEVEL",
            CommandId::Level,
            CommandPayload::Architecture(cad_app::ArchCommand::Level(LevelInput {
                elevation,
                name,
            })),
        )
    }
}
