//! Typed `UCS`, `UCSMAN`, `PLAN` and `UCSICON` command lines.
//!
//! Each selector keeps its bare name-only dispatch; these argument forms parse
//! the documented option (see `commands::ucs_arguments`) and dispatch the
//! existing `cad_app` payload through [`CadSession::dispatch_typed_argument`].
//! A malformed argument is refused by name before any dispatch and changes
//! nothing.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::commands::{
    invalid_plan_argument_reason, invalid_ucs_argument_reason, invalid_ucsicon_argument_reason,
    invalid_ucsman_argument_reason, parse_plan_argument, parse_ucs_argument,
    parse_ucsicon_argument, parse_ucsman_argument, PLAN_SELECTOR, UCSICON_SELECTOR,
    UCSMAN_SELECTOR, UCS_SELECTOR,
};

impl super::CadSession {
    /// Apply one typed `UCS <option>` line.
    pub(super) fn ucs_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(parsed) = parse_ucs_argument(argument) else {
            return self.refuse_argument(invalid_ucs_argument_reason(text));
        };
        self.dispatch_typed_argument(
            UCS_SELECTOR,
            CommandId::Extended(ExtendedCommandId::Ucs),
            CommandPayload::Ucs(parsed),
        )
    }

    /// Apply one typed `UCSMAN <option>` line.
    pub(super) fn ucsman_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(parsed) = parse_ucsman_argument(argument) else {
            return self.refuse_argument(invalid_ucsman_argument_reason(text));
        };
        self.dispatch_typed_argument(
            UCSMAN_SELECTOR,
            CommandId::Extended(ExtendedCommandId::UcsMan),
            CommandPayload::Ucs(parsed),
        )
    }

    /// Apply one typed `PLAN <option>` line.
    pub(super) fn plan_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(parsed) = parse_plan_argument(argument) else {
            return self.refuse_argument(invalid_plan_argument_reason(text));
        };
        self.dispatch_typed_argument(
            PLAN_SELECTOR,
            CommandId::PlanView,
            CommandPayload::Plan(parsed),
        )
    }

    /// Apply one typed `UCSICON <option>` line.
    pub(super) fn ucsicon_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let Some(parsed) = parse_ucsicon_argument(argument) else {
            return self.refuse_argument(invalid_ucsicon_argument_reason(text));
        };
        self.dispatch_typed_argument(
            UCSICON_SELECTOR,
            CommandId::Extended(ExtendedCommandId::UcsIcon),
            CommandPayload::UcsIcon(parsed),
        )
    }
}
