//! `MATERIALTAG` (stub refusal until the round-2 implementation replaces this
//! file).

use super::*;

impl Application {
    /// `MATERIALTAG [<x> <y>]`.
    pub(crate) fn build_material_tag(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "materialtag.not_implemented",
            "MATERIALTAG is not implemented yet",
        ))
    }
}
