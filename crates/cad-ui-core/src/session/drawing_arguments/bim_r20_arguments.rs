//! The round-22 BIM typed line: `LEGENDREFRESH <name...>`.
//!
//! The whole remainder of the line is the legend name, trimmed at both ends;
//! inner spaces and case are preserved. The host owns the name validation
//! (`legendrefresh.name`), the table lookup and every table refusal, so this
//! parser only builds the payload and never rejects a line.

use cad_app::{ArchCommand, CommandId, CommandPayload, LegendRefreshInput};

/// Parse one `LEGENDREFRESH <name...>` line.
pub(crate) fn parse_legend_refresh_argument(argument: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::LegendRefresh(LegendRefreshInput {
        name: argument.trim().to_string(),
    }))
}

impl super::super::CadSession {
    /// Apply one typed `LEGENDREFRESH <name...>` line.
    pub(crate) fn legend_refresh_argument(
        &self,
        argument: &str,
        _text: &str,
    ) -> Result<(), String> {
        self.dispatch_typed_argument(
            super::super::commands::LEGENDREFRESH_SELECTOR,
            CommandId::LegendRefresh,
            parse_legend_refresh_argument(argument),
        )
    }
}
