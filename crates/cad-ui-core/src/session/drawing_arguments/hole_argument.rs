//! `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
//! CSINK <diameter> <angle>] [THREAD <nominal|standard>]`, `HOLE POINT ...`
//! and `HOLE FACE ...`: one simple hole cut with an optional counterbore or
//! countersink and an optional cosmetic thread decoration. A standard thread
//! name — an ISO metric coarse or fine name (`M3`..`M20x1.5`, 20 names) or a
//! unified inch UNC/UNF name (`1/4-20`..`5/8-11`, 10 names) — is parsed into
//! `thread_standard` (canonical form) plus its nominal diameter in
//! `thread_nominal`; the host requires the matching tap-drill hole diameter.

use cad_app::{CommandId, CommandPayload, ExtendedCommandId};

use super::super::commands::{parse_hole_argument, HOLE_SELECTOR};

impl super::super::CadSession {
    /// `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
    /// CSINK <diameter> <angle>] [THREAD <nominal|standard>]`, `HOLE POINT
    /// <diameter> <depth|THROUGH> [...] [THREAD <nominal|standard>]` or `HOLE
    /// FACE <diameter> <depth|THROUGH> [...] [THREAD <nominal|standard>]`: the
    /// typed forms; every form takes the same optional counterbore/countersink
    /// pair and optional `THREAD <nominal|standard>`. A line
    /// outside the grammar is
    /// refused before IPC with its stable `hole.*` code and changes nothing;
    /// the host owns the selection, bounds, face/plane/centroid resolution,
    /// cross-value counterbore/countersink, thread-standard tap-drill and
    /// thread-nominal refusals and the `(0, 180)` countersink angle range.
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
