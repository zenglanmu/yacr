//! `DUPLICATEVIEW` (stub refusal until the round-2 implementation replaces
//! this file).

use super::*;

impl Application {
    /// `DUPLICATEVIEW <source> <new>`.
    pub(crate) fn build_duplicate_view(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "duplicateview.not_implemented",
            "DUPLICATEVIEW is not implemented yet",
        ))
    }
}
