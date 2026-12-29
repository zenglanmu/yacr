//! `TAG` and `SYMBOL` (stub refusals until the Wave-2 implementation replaces
//! this file).

use super::*;

impl Application {
    /// `TAG [<x> <y>]`.
    pub(crate) fn build_tag(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "tag.not_implemented",
            "TAG is not implemented yet",
        ))
    }

    /// `SYMBOL <x> <y> [label]`.
    pub(crate) fn build_symbol(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "symbol.not_implemented",
            "SYMBOL is not implemented yet",
        ))
    }
}
