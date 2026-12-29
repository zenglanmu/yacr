//! `REBAR` and `REBARSET` (stub refusals until the Wave-2 implementation
//! replaces this file).

use super::*;

impl Application {
    /// `REBAR <x1> <y1> <z1> <x2> <y2> <z2> <diameter> [name]`.
    pub(crate) fn build_rebar(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "rebar.not_implemented",
            "REBAR is not implemented yet",
        ))
    }

    /// `REBARSET <x1> <y1> <x2> <y2> <bar_length> <diameter> <spacing> [name]`.
    pub(crate) fn build_rebar_set(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "rebarset.not_implemented",
            "REBARSET is not implemented yet",
        ))
    }
}
