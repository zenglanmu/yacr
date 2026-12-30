//! The round-21 BIM typed line: `SCHEDULEREFRESH <name...>`.
//!
//! The whole remainder of the line is the schedule name, trimmed at both ends;
//! inner spaces and case are preserved. The host owns the name validation
//! (`schedulerefresh.name`), the table lookup and every table refusal, so this
//! parser only builds the payload and never rejects a line.

use cad_app::{ArchCommand, CommandId, CommandPayload, ScheduleRefreshInput};

/// Parse one `SCHEDULEREFRESH <name...>` line.
pub(crate) fn parse_schedule_refresh_argument(argument: &str) -> CommandPayload {
    CommandPayload::Architecture(ArchCommand::ScheduleRefresh(ScheduleRefreshInput {
        name: argument.trim().to_string(),
    }))
}

impl super::super::CadSession {
    /// Apply one typed `SCHEDULEREFRESH <name...>` line.
    pub(crate) fn schedule_refresh_argument(
        &self,
        argument: &str,
        _text: &str,
    ) -> Result<(), String> {
        self.dispatch_typed_argument(
            super::super::commands::SCHEDULEREFRESH_SELECTOR,
            CommandId::ScheduleRefresh,
            parse_schedule_refresh_argument(argument),
        )
    }
}
