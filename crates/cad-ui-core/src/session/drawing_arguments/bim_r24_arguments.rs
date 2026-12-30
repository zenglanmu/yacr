//! The round-27 BIM typed lines: `ASSEMBLYDELETE <name...>` and `ASSEMBLYLIST`.
//!
//! `ASSEMBLYDELETE` joins the remaining tokens with one space and trims them;
//! inner spaces and case are preserved and quotes are ordinary characters (the
//! same `split_whitespace` + `join(" ")` rule the application sees). The host
//! owns the name validation (`assemblydelete.name`: `1..=64` characters
//! without control characters), so this parser only builds the payload and
//! never rejects a line, including an empty name. `ASSEMBLYLIST` takes no
//! argument: the unit payload is built for an empty tail and a non-empty tail
//! is refused locally as `assemblylist.payload`.

use cad_app::{ArchCommand, AssemblyDeleteInput, CommandId, CommandPayload};

/// Parse one `ASSEMBLYDELETE <name...>` line.
pub(crate) fn parse_assembly_delete_argument(argument: &str) -> CommandPayload {
    let name = argument.split_whitespace().collect::<Vec<_>>().join(" ");
    CommandPayload::Architecture(ArchCommand::AssemblyDelete(AssemblyDeleteInput { name }))
}

/// Parse one `ASSEMBLYLIST` line: no argument, unit payload.
pub(crate) fn parse_assembly_list_argument(argument: &str) -> Result<CommandPayload, String> {
    if argument.trim().is_empty() {
        return Ok(CommandPayload::Architecture(ArchCommand::AssemblyList));
    }
    Err(format!(
        "assemblylist.payload: ASSEMBLYLIST takes no arguments; got {:?}",
        argument
    ))
}

impl super::super::CadSession {
    /// Apply one typed `ASSEMBLYDELETE <name...>` line.
    pub(crate) fn assembly_delete_argument(
        &self,
        argument: &str,
        _text: &str,
    ) -> Result<(), String> {
        self.dispatch_typed_argument(
            super::super::commands::ASSEMBLYDELETE_SELECTOR,
            CommandId::AssemblyDelete,
            parse_assembly_delete_argument(argument),
        )
    }

    /// Apply one typed `ASSEMBLYLIST` line.
    pub(crate) fn assembly_list_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        match parse_assembly_list_argument(argument) {
            Ok(payload) => self.dispatch_typed_argument(
                super::super::commands::ASSEMBLYLIST_SELECTOR,
                CommandId::AssemblyList,
                payload,
            ),
            Err(reason) => self.refuse_argument(reason),
        }
    }
}
