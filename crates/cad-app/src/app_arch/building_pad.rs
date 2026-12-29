//! `BUILDINGPAD` (stub refusal until the round-2 implementation replaces this
//! file).

use super::*;

impl Application {
    /// `BUILDINGPAD <x1> <y1> <x2> <y2> <thickness> [name]`.
    pub(crate) fn build_building_pad(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "buildingpad.not_implemented",
            "BUILDINGPAD is not implemented yet",
        ))
    }
}
