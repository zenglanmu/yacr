//! `CALLOUT` (stub refusal until the round-2 implementation replaces this
//! file).

use super::*;

impl Application {
    /// `CALLOUT <x1> <y1> <x2> <y2> [name]`.
    pub(crate) fn build_callout(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "callout.not_implemented",
            "CALLOUT is not implemented yet",
        ))
    }
}
