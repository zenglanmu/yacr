//! `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
//! CSINK <diameter> <angle>]`: one simple vertical hole cut with an optional
//! counterbore or countersink.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::super::commands::{parse_hole_argument, HOLE_SELECTOR};

impl super::super::CadSession {
    /// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
    /// CSINK <diameter> <angle>]`: four typed tokens plus one optional
    /// trailing counterbore or countersink. A line outside the grammar is
    /// refused before IPC with its stable `hole.*` code and changes nothing;
    /// the host owns the selection, bounds, cross-value counterbore/countersink
    /// refusals and the `(0, 180)` countersink angle range.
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
