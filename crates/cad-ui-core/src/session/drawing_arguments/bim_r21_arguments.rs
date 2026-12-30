//! The round-23 BIM typed lines: `FAMILYTYPE DELETE <family> <type>` and
//! `FAMILYTYPE RENAME <family> <type> <new-type>`.
//!
//! The quoted-field grammar lives in `cad-app`
//! (`parse_family_type_argument`), so the argument layer and the application
//! share one parser. The application owns the action and field validation
//! (`familytype.action`/`family`/`type`/`name`/`payload`), the row lookup and
//! every definition-table refusal; this module only maps a parser refusal to
//! `familytype.argument` and forwards the payload.

use cad_app::{ArchCommand, CommandId, CommandPayload, FamilyTypeInput};

/// Parse one `FAMILYTYPE DELETE <family> <type>` /
/// `FAMILYTYPE RENAME <family> <type> <new-type>` line.
pub(crate) fn parse_family_type_argument(argument: &str) -> Result<CommandPayload, String> {
    match cad_app::parse_family_type_argument(argument) {
        Ok(input) => Ok(CommandPayload::Architecture(ArchCommand::FamilyType(
            FamilyTypeInput {
                action: input.action,
                family: input.family,
                type_name: input.type_name,
                new_name: input.new_name,
            },
        ))),
        Err(error) => Err(format!("familytype.argument: {error}")),
    }
}

impl super::super::CadSession {
    /// Apply one typed `FAMILYTYPE DELETE|RENAME ...` line.
    pub(crate) fn family_type_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        match parse_family_type_argument(argument) {
            Ok(payload) => self.dispatch_typed_argument(
                super::super::commands::FAMILYTYPE_SELECTOR,
                CommandId::FamilyType,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
