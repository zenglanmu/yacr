//! `LEVELEDIT <name> ELEVATION <value>` / `LEVELEDIT <name> NAME <new-name>` /
//! `LEVELEDIT <name> DELETE`.
//!
//! The level name may contain spaces, so the keyword is the last
//! whitespace-delimited `ELEVATION`/`NAME` token; `DELETE` is a suffix. The host
//! resolves the name against the stored `Level Data.Name` and refuses an unknown
//! or ambiguous name.

use cad_app::{ArchCommand, CommandId, CommandPayload};

impl super::super::CadSession {
    /// Parse and dispatch one `LEVELEDIT` line.
    pub(crate) fn level_edit_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(input) = super::super::parse_leveledit_argument(argument) else {
            return self.refuse_argument(format!(
                "leveledit.payload: LEVELEDIT takes <name> ELEVATION <value>, <name> NAME \
                 <new-name> or <name> DELETE; got {text}"
            ));
        };
        self.dispatch_typed_argument(
            "LEVELEDIT",
            CommandId::LevelEdit,
            CommandPayload::Architecture(ArchCommand::LevelEdit(input)),
        )
    }
}
