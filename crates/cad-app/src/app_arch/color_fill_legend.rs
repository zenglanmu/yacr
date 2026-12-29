//! `COLORFILLLEGEND` (stub refusal until the round-2 implementation replaces
//! this file).

use super::*;

impl Application {
    /// `COLORFILLLEGEND <x> <y> [title]`.
    pub(crate) fn build_color_fill_legend(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "colorfilllegend.not_implemented",
            "COLORFILLLEGEND is not implemented yet",
        ))
    }
}
