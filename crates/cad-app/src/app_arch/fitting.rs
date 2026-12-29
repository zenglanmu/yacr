//! `DUCTFITTING` and `PIPEFITTING` (stub refusals until the Wave-2
//! implementation replaces this file).

use super::*;

impl Application {
    /// `DUCTFITTING <x> <y> <z> <width> <arm> <height> [name]`.
    pub(crate) fn build_duct_fitting(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "ductfitting.not_implemented",
            "DUCTFITTING is not implemented yet",
        ))
    }

    /// `PIPEFITTING <x> <y> <z> <diameter> <arm> [name]`.
    pub(crate) fn build_pipe_fitting(
        &mut self,
        _session: &mut SessionState,
        _command: &Command,
    ) -> CadResult<CommandOutcome> {
        Err(invalid(
            "pipefitting.not_implemented",
            "PIPEFITTING is not implemented yet",
        ))
    }
}
