//! The round-52 BIM typed line: `ASSEMBLYVIEW <name...>`.
//!
//! The remaining tokens are joined by one space and trimmed; inner spaces and
//! case are preserved and quotes are ordinary characters (the same
//! `split_whitespace` + `join(" ")` rule the application sees). The host owns
//! the name validation (`assemblyview.name`: `1..=64` characters without
//! control characters), so this parser only builds the payload and never
//! rejects a line, including an empty name.

use cad_app::{ArchCommand, AssemblyViewInput, CommandId, CommandPayload};

/// Parse one `ASSEMBLYVIEW <name...>` line.
pub(crate) fn parse_assemblyview_argument(argument: &str) -> CommandPayload {
    let name = argument.split_whitespace().collect::<Vec<_>>().join(" ");
    CommandPayload::Architecture(ArchCommand::AssemblyView(AssemblyViewInput { name }))
}

impl super::super::CadSession {
    /// Apply one typed `ASSEMBLYVIEW <name...>` line.
    pub(crate) fn assemblyview_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        self.dispatch_typed_argument(
            super::super::commands::ASSEMBLYVIEW_SELECTOR,
            CommandId::AssemblyView,
            parse_assemblyview_argument(argument),
        )
    }
}
