//! `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]`: one
//! simple vertical hole cut with an optional counterbore.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::super::commands::{parse_hole_argument, HOLE_SELECTOR};

impl super::super::CadSession {
    /// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth>]`:
    /// four typed tokens plus the optional trailing counterbore. A line outside
    /// the grammar is refused before IPC with its stable `hole.*` code and
    /// changes nothing; the host owns the selection, bounds and cross-value
    /// counterbore refusals.
    pub(crate) fn hole_argument(&self, argument: &str, _text: &str) -> Result<(), String> {
        let input = match parse_hole_argument(argument) {
            Ok(input) => input,
            Err(reason) => return self.refuse_argument(reason),
        };
        self.dispatch_typed_argument(
            HOLE_SELECTOR,
            CommandId::Extended(ExtendedCommandId::Hole),
            CommandPayload::Hole(input),
        )
    }
}
