//! Typed `LOFT [CLOSED]` command-line form.
//!
//! Bare `LOFT` keeps the zero-point tool (open loft between two or more closed
//! planar profiles, payload `CommandPayload::ProfileRefs`). The typed line accepts
//! exactly one case-insensitive `CLOSED` token and dispatches
//! `CommandPayload::Loft(true)`; the command layer then reads the current
//! selection and refuses fewer than three sections with `loft.closed_sections`.
//! Every other tail (including `OPEN` and multi-token lines) is a `loft.argument`
//! refusal before dispatch.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

const LOFT_ARGUMENT: &str = "loft.argument: LOFT takes CLOSED or no argument";

/// Parse the single optional `CLOSED` token (case-insensitive). Only one token is
/// accepted; no other argument spelling is inside the grammar.
pub(super) fn parse_loft_argument(argument: &str) -> Result<bool, &'static str> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    match parts.as_slice() {
        [token] if token.eq_ignore_ascii_case("CLOSED") => Ok(true),
        _ => Err(LOFT_ARGUMENT),
    }
}

impl super::CadSession {
    /// `LOFT CLOSED`: closed loft from the current selection (no end caps).
    pub(super) fn loft_argument(&self, argument: &str, text: &str) -> Result<(), String> {
        let closed = match parse_loft_argument(argument) {
            Ok(closed) => closed,
            Err(reason) => return self.refuse_argument(format!("{reason}; got {text}")),
        };
        self.dispatch_typed_argument(
            "LOFT",
            CommandId::Extended(ExtendedCommandId::Loft),
            CommandPayload::Loft(closed),
        )
    }
}
