//! `SPLINEDIT`: the typed NURBS edit payload, split out of `payload_extra.rs` to
//! keep every code file inside the code-size gate.
//!
//! The current selection is the input: exactly one directly addressable
//! model-space `SPLINE`. The typed option travels here; `cad-app::app_splinedit`
//! owns every semantic refusal and the one-transaction write.
//!
//! The typed forms are:
//!
//! * `MOVE <index> <x> <y> [<z>]` — move control point `<index>`;
//! * `ADD <index>` — insert a control point by exact knot insertion (the curve
//!   is unchanged); `ADD <index> <x> <y> [<z>]` additionally places the inserted
//!   control point at the typed coordinates (an explicit shape change);
//! * `DELETE <index>` — remove control point `<index>` (and one knot);
//! * `CLOSE` / `OPEN` — close an open spline / open a closed one;
//! * `REVERSE` — reverse the control frame and knot vector (same curve, opposite
//!   direction);
//! * `WEIGHT <index> <w>` — set one control-point weight (rational splines);
//! * `ELEVATE` / `FIT` — admitted only to answer with the stable
//!   `splinedit.unsupported` reason; degree elevation and fit-data editing are
//!   not implemented.
//!
//! Every option edits the control frame only; the entity id, layer, space and
//! draw order are kept. A bare `SPLINEDIT` (payload `None`) is refused with
//! `splinedit.argument` by the handler: this build has no in-command prompt.

use cad_domain::Point3;

/// One typed `SPLINEDIT` option.
#[derive(Debug, Clone, PartialEq)]
pub enum SplineEditCommand {
    /// `MOVE <index> <x> <y> [<z>]`: move one control point.
    Move { index: usize, point: Point3 },
    /// `ADD <index>` (exact knot insertion, curve preserved) or
    /// `ADD <index> <x> <y> [<z>]` (the inserted control point is then placed at
    /// the typed coordinates, changing the curve).
    Add { index: usize, point: Option<Point3> },
    /// `DELETE <index>`: remove one control point and its paired knot.
    Delete { index: usize },
    /// `CLOSE`: close an open spline.
    Close,
    /// `OPEN`: open a closed spline.
    Open,
    /// `REVERSE`: reverse the control frame and knot vector.
    Reverse,
    /// `WEIGHT <index> <w>`: set one control-point weight.
    Weight { index: usize, weight: f64 },
    /// A recognised but unimplemented official option (`ELEVATE`, `FIT`): the
    /// handler answers `splinedit.unsupported: ...` without writing.
    Unsupported { option: &'static str },
}
