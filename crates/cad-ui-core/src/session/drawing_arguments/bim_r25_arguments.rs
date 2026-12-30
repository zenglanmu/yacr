//! The round-28 BIM typed line: `ASSEMBLYRENAME <old> <new>`.
//!
//! The quoted-field grammar lives in `cad-app`
//! (`parse_assembly_rename_argument`), so the argument layer and the
//! application share one parser: exactly two whitespace-separated fields, each
//! either an unquoted token (where a non-leading `"` stays literal) or a
//! double-quoted field with `\"`/`\\` escapes. The application owns the name
//! validation (`assemblyrename.name`), the lookup
//! (`assemblyrename.not_found`), the duplicate refusal
//! (`assemblyrename.duplicate`) and the one-revision write; this module maps a
//! parser refusal to `assemblyrename.payload` and forwards the payload.

use cad_app::{ArchCommand, AssemblyRenameInput, CommandId, CommandPayload};

/// Parse one `ASSEMBLYRENAME <old> <new>` line.
pub(crate) fn parse_assembly_rename_argument(argument: &str) -> Result<CommandPayload, String> {
    match cad_app::parse_assembly_rename_argument(argument) {
        Ok(input) => Ok(CommandPayload::Architecture(ArchCommand::AssemblyRename(
            AssemblyRenameInput {
                old_name: input.old_name,
                new_name: input.new_name,
            },
        ))),
        Err(error) => Err(format!("assemblyrename.payload: {error}")),
    }
}

impl super::super::CadSession {
    /// Apply one typed `ASSEMBLYRENAME <old> <new>` line.
    pub(crate) fn assembly_rename_argument(
        &self,
        argument: &str,
        _text: &str,
    ) -> Result<(), String> {
        match parse_assembly_rename_argument(argument) {
            Ok(payload) => self.dispatch_typed_argument(
                super::super::commands::ASSEMBLYRENAME_SELECTOR,
                CommandId::AssemblyRename,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
