//! STRETCH edit command (ADR 0016 decision E).
//!
//! The **rectangle** interaction is four points: the two opposite corners of a
//! **crossing window**, then a base point and a displacement point. The
//! **polygon/lasso** interaction is the free-form boundary vertices, then the
//! same base and displacement points. Both are CROSSING windows and the
//! enclosure classification is recomputed from the window and the geometry, never
//! stored in the selection. A lasso is the same containment test over a
//! free-form polygon, so there is exactly one polygon rule (`stretch_window`).
//!
//! Behaviour (Autodesk's two-way rule):
//!
//! * **fully enclosed ⇒ move** the whole entity (`transform_geometry`, exactly
//!   what MOVE does);
//! * **partially enclosed ⇒ stretch** only the vertices/endpoints inside the
//!   window. Per-vertex kinds: `LINE` (start/end), `POLYLINE`/`LWPOLYLINE` (every
//!   stored vertex; bulges kept; no width/tangent/curve-fit field is touched),
//!   `SPLINE` (stored control points; a control point is not on the curve, so
//!   this reshapes the whole curve) and `ARC`
//!   (the two stored endpoints move on their own circle; our declared endpoint
//!   rule is the arc grip's rule);
//! * `CIRCLE` cannot be stretched and moves **only when its centre** is enclosed;
//! * `TEXT`/`MTEXT` move **only when their insertion point** is enclosed (the
//!   documented MTEXT rule, declared for TEXT too);
//! * `INSERT` moves rigidly only when its insertion point is enclosed; block
//!   members are never stretched individually;
//! * `DIMENSION` definition points inside the window move and the display is
//!   re-synthesized (Autodesk documents dimensions as stretchable);
//! * `ELLIPSE`, `IMAGE`, `MASK` and `TABLE` are move-only: a partial enclosure
//!   leaves them unchanged with a named diagnostic (an image/mask/table has no
//!   per-vertex model in this build; an ellipse's axes cannot be re-derived from
//!   one in-window point);
//! * `HATCH` is partially stretchable (declared rule): boundary loop vertices
//!   inside the crossing window move by the displacement (LINE/LWPOLYLINE
//!   vertices; bulges kept), a full-circle loop moves only when its centre is in
//!   the window, and the derived display (boundary loops, fill, pattern) is
//!   rebuilt through the domain constructor. An analytic source-edge boundary
//!   other than LINE (arc/ellipse/spline) is refused by name
//!   (`drawing.stretch.hatch_unsupported`), a loop set that no longer validates
//!   is refused (`drawing.stretch.hatch_rebuild_failed`), and an associative
//!   hatch whose source boundary also changed in the same STRETCH follows the
//!   R56 source rebuild instead of being moved twice; an associative hatch with
//!   no changed source is left intact with `drawing.stretch.hatch_associated`;
//! * `POINT`/`SHAPE` are whole-entity kinds in practice: this build's pick box
//!   for each is the anchor point itself, so the enclosure classifier can only
//!   return `Full` (the anchor is inside one window ⇒ the entity moves) or
//!   `Outside`; neither ever reaches a partial branch, and no per-vertex rule is
//!   invented for them.
//!
//! `MESH`, `OPAQUE`, `COMPOUND` and `MULTILEADER` still fail the whole command: a
//! 3D face has no modeled 2D vertex rule, proxy geometry has no semantic form at
//! all, a compound has no single owner-level edit, and MULTILEADER's
//! whole-command refusal is the contract this build pins in
//! `tests/drawing/multileader.rs` (its per-point definition *is* modeled, so the
//! per-vertex rule is a feasible follow-up, not a missing model). An in-window
//! entity that cannot be handled fails the whole command and writes nothing; one
//! transaction / one undo step.
//!
//! **UNVERIFIED**: Autodesk documents only that STRETCH does not modify
//! width/tangency/curve-fit information and does not document a bulge when a
//! bulge-segment endpoint is dragged; our declared rule keeps the stored bulge
//! value unchanged (the tests pin it numerically).

#![allow(unused_imports, unused_macros)]
use super::*;

use super::stretch_vertices::{moved_geometry, stretched_geometry};
use super::stretch_window::{classify_enclosure, Enclosure, StretchWindow};

use crate::select_box::Rect;

mod stretch_action;
mod stretch_unchanged_diagnostic;
mod stretch_windows;
pub(crate) use stretch_action::StretchAction;
pub(crate) use stretch_unchanged_diagnostic::{
    polygon_window, stretch_tolerance, stretch_tree_refusal, stretch_unchanged_diagnostic,
};
pub(crate) use stretch_windows::insertion_point;
