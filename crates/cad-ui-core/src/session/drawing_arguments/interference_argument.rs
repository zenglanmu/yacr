//! Typed `INTERFERENCECHECK [IGNOREHIDDEN]` command-line form.
//!
//! Bare `INTERFERENCECHECK` keeps the name-only selector (`CommandPayload::None`)
//! and its original unfiltered check. The typed line accepts exactly one
//! case-insensitive `IGNOREHIDDEN` token and dispatches
//! `CommandPayload::InterferenceCheck { ignore_hidden: true }`; every other tail
//! (including repeated keywords and multi-token lines) is an
//! `interference.argument` refusal before dispatch. The host owns the hidden
//! definition and the filtered 2..=8 arity (`interference.selection`).

use cad_app::{CommandId, CommandPayload};

const INTERFERENCE_ARGUMENT: &str =
    "interference.argument: INTERFERENCECHECK takes an optional IGNOREHIDDEN keyword";

/// Parse the single optional `IGNOREHIDDEN` token (case-insensitive). Only one
/// token is accepted; no other argument spelling is inside the grammar.
pub(crate) fn parse_interference_hidden_argument(argument: &str) -> Result<bool, &'static str> {
    let parts: Vec<&str> = argument.split_whitespace().collect();
    match parts.as_slice() {
        [token] if token.eq_ignore_ascii_case("IGNOREHIDDEN") => Ok(true),
        _ => Err(INTERFERENCE_ARGUMENT),
    }
}

impl super::super::CadSession {
    /// `INTERFERENCECHECK IGNOREHIDDEN`: skip hidden bodies/meshes before the
    /// 2..=8 selection limit.
    pub(crate) fn interferencecheck_argument(
        &self,
        argument: &str,
        text: &str,
    ) -> Result<(), String> {
        let ignore_hidden = match parse_interference_hidden_argument(argument) {
            Ok(ignore_hidden) => ignore_hidden,
            Err(reason) => return self.refuse_argument(format!("{reason}; got {text}")),
        };
        self.dispatch_typed_argument(
            "INTERFERENCECHECK",
            CommandId::InterferenceCheck,
            CommandPayload::InterferenceCheck { ignore_hidden },
        )
    }
}
