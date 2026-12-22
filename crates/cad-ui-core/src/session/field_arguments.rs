//! Typed `FIELD` dispatch.
//!
//! The parser (`commands::parse_field_argument`) splits the line; the
//! application validates the supported category/evaluator/format and writes the
//! MTEXT host plus its field row in one transaction. This module only routes
//! the parsed payload through the ordinary command funnel.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::commands::{invalid_field_argument_reason, parse_field_argument, FIELD_SELECTOR};

impl super::CadSession {
    /// Apply one typed `FIELD <category> <name> [FORMAT <fmt>] AT <x> <y> [HEIGHT <h>]` line.
    pub(super) fn field_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(parsed) = parse_field_argument(argument) else {
            return self.refuse_argument(invalid_field_argument_reason(text));
        };
        self.dispatch_typed_argument(
            FIELD_SELECTOR,
            CommandId::Extended(ExtendedCommandId::Field),
            CommandPayload::Field(parsed),
        )
    }
}
