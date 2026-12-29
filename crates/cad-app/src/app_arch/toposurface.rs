//! `TOPOSURFACE` (stub refusal until the round-2 implementation replaces this
//! file).

use super::*;

impl Application {
    /// `TOPOSURFACE [name]`.
    pub(crate) fn build_toposurface(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "toposurface.not_implemented",
            "TOPOSURFACE is not implemented yet",
        ))
    }
}
