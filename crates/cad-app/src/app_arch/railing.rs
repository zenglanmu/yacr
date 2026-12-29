//! `RAILING` and `TRUSS` (stub refusals until the Wave-2 implementation
//! replaces this file).

use super::*;

impl Application {
    /// `RAILING <x1> <y1> <x2> <y2> <height> <spacing> [name]`.
    pub(crate) fn build_railing(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "railing.not_implemented",
            "RAILING is not implemented yet",
        ))
    }

    /// `TRUSS <x1> <y1> <x2> <y2> <height> <panels> [name]`.
    pub(crate) fn build_truss(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "truss.not_implemented",
            "TRUSS is not implemented yet",
        ))
    }
}
