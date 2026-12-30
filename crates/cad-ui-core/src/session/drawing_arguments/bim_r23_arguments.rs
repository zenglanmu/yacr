//! The round-26 BIM typed line: `ASSEMBLY <name...>`.
//!
//! The remaining tokens are joined by one space and trimmed; inner spaces and
//! case are preserved and quotes are ordinary characters (the same
//! `split_whitespace` + `join(" ")` rule the application sees). The host owns
//! the name validation (`assembly.name`: `1..=64` characters without control
//! characters), so this parser only builds the payload and never rejects a
//! line, including an empty name.

use cad_app::{ArchCommand, AssemblyInput, CommandId, CommandPayload};

/// Parse one `ASSEMBLY <name...>` line.
pub(crate) fn parse_assembly_argument(argument: &str) -> CommandPayload {
    let name = argument.split_whitespace().collect::<Vec<_>>().join(" ");
    CommandPayload::Architecture(ArchCommand::Assembly(AssemblyInput { name }))
}

impl super::super::CadSession {
    /// Apply one typed `ASSEMBLY <name...>` line.
    pub(crate) fn assembly_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        self.dispatch_typed_argument(
            super::super::commands::ASSEMBLY_SELECTOR,
            CommandId::Assembly,
            parse_assembly_argument(argument),
        )
    }
}
