//! `WALLFOUNDATION` and `PILEFOUNDATION` (stub refusals until the Wave-2
//! implementation replaces this file).

use super::*;

impl Application {
    /// `WALLFOUNDATION <x1> <y1> <x2> <y2> <width> <height> [name]`.
    pub(crate) fn build_wall_foundation(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "wallfoundation.not_implemented",
            "WALLFOUNDATION is not implemented yet",
        ))
    }

    /// `PILEFOUNDATION <x> <y> <diameter> <depth> [name]`.
    pub(crate) fn build_pile_foundation(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "pilefoundation.not_implemented",
            "PILEFOUNDATION is not implemented yet",
        ))
    }
}
