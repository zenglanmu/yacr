//! `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
//! CSINK <diameter> <angle>] [THREAD <nominal>]`, `HOLE POINT ...` and
//! `HOLE FACE ...`: one simple hole cut with an optional counterbore or
//! countersink and an optional cosmetic thread decoration.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::super::commands::{parse_hole_argument, HOLE_SELECTOR};

impl super::super::CadSession {
    /// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
    /// CSINK <diameter> <angle>] [THREAD <nominal>]`, `HOLE POINT <diameter>
    /// <depth|THROUGH> [...] [THREAD <nominal>]` or `HOLE FACE <diameter>
    /// <depth|THROUGH> [...] [THREAD <nominal>]`: the typed forms; every form
    /// takes the same optional counterbore/countersink pair and optional
    /// `THREAD <nominal>`. A line
    /// outside the grammar is
    /// refused before IPC with its stable `hole.*` code and changes nothing;
    /// the host owns the selection, bounds, face/plane/centroid resolution,
    /// cross-value counterbore/countersink and thread-nominal refusals and the
    /// `(0, 180)` countersink angle range.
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
