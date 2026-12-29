//! `MASSINSITU` (stub refusal until the round-2 implementation replaces this
//! file).

use super::*;

impl Application {
    /// `MASSINSITU <height> [name]`.
    pub(crate) fn build_mass(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "mass.not_implemented",
            "MASSINSITU is not implemented yet",
        ))
    }
}
