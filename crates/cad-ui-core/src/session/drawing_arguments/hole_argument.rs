//! `HOLE <x> <y> <diameter> <depth|THROUGH> [CBORE <diameter> <depth> |
//! CSINK <diameter> <angle>] [THREAD <nominal|standard>]`, `HOLE POINT ...`
//! and `HOLE FACE ...`: one simple hole cut with an optional counterbore or
//! countersink and an optional cosmetic thread decoration. A standard metric
//! coarse or fine thread name (`M3`, `M3x0.35`, `M4`, `M4x0.5`, `M5`,
//! `M5x0.5`, `M6`, `M6x0.75`, `M8`, `M8x1`, `M10`, `M10x1.25`, `M12`,
//! `M12x1.25`, `M14x1.5`, `M16`, `M16x1.5`, `M18x1.5`, `M20`, `M20x1.5`) is
//! parsed into `thread_standard` (canonical form) plus its nominal diameter in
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
