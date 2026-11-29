//! The AutoCAD **Polyline mode** of FILLET and CHAMFER (`FILLET POLYLINE` /
//! `CHAMFER POLYLINE`) on one selected LWPOLYLINE.
//!
//! ## Why a selector-based command
//!
//! AutoCAD reaches this mode through the `Polyline` sub-option of the FILLET /
//! CHAMFER object prompt. The fixed-step capture machine cannot express "pick the
//! first object **or** the Polyline option", so the mode is a separate
//! selection-based command: the selector is the whole input
//! (`CommandPayload::None`), exactly like `JOIN`/`MATCHPROP`.
//!
//! ## Contract (AutoCAD 2026)
//!
//! * **Every junction where two straight segments meet** is filleted/chamfered.
//! * A **single intervening arc segment** between two straight segments is
//!   removed and replaced by the corner of the two straight segments' lines (the
//!   arc's two vertices disappear). Two or more consecutive arc segments are a
//!   named `Unsupported` (`polyline_arc_chain`).
//! * **Too-short segments are left unmodified**: a corner whose inset does not
//!   fit its segment (or would overlap a neighbour) is skipped, never refused and
//!   never clamped. The greedy order is the polyline's own vertex order.
//! * **Trim on** (the default) rewrites the polyline itself: the chamfer becomes a
//!   polyline segment, the fillet a polyline arc segment (one `bulge`). **Trim
//!   off** leaves the polyline byte-identical and inserts the joining LINE/ARC
//!   entities instead (separate model-space entities in the same transaction).
//! * **FILLET `R = 0`** and **CHAMFER `A = B = 0`** are the intersect-only form:
//!   the straight segments are trimmed/extended to their corner and no joining
//!   segment is created.
//! * **Open polylines are closed**: the start and end segments get the same
//!   corner treatment (their intersection) and the result is `closed = true`. If
//!   that corner does not fit, the polyline stays open and the corner is counted
//!   as skipped (no silent truncation).
//! * **Closed polylines** are supported (every wrap-around junction is treated
//!   exactly like an interior one).
//! * `Multiple` and the in-command `Undo` sub-option need the interactive option
//!   loop this build does not have; one accepted invocation is one transaction /
//!   one undo step and the global `UNDO` reverses it.
//!
//! The construction itself is the two-line one: at a corner with `u_in` the unit
//! direction `corner → previous` and `u_out` the unit direction
//! `corner → next`, `φ = acos(u_in · u_out)` is the interior angle. FILLET uses
//! `d = R / tan(φ/2)` and a tangent arc of radius `R`; CHAMFER uses `A` along the
//! incoming arm and `B` along the outgoing arm (our declared orientation rule,
//! since AutoCAD's polyline prompt order is not reproduced here); with the stored
//! ANGLE method the outgoing distance is derived per vertex as
//! `B = A·sin α / sin(φ + α)`, exactly like the two-line angle method. The arc
//! sweep is derived from the centre angles only and converted with the single
//! `sweep → bulge` authority (`arc_sweep_to_bulge`); a non-representable sweep is
//! a named refusal.
//!
//! ## Refusals (all named, all before any write)
//!
//! | code | meaning |
//! | --- | --- |
//! | `<c>.polyline_invalid_payload` | a payload was supplied (the selection is the input) |
//! | `<c>.polyline_selection` | the selection is not exactly one entity |
//! | `<c>.polyline_not_addressable` | another document, block-instance member or sub-element |
//! | `<c>.polyline_target_missing` | the referenced entity does not exist |
//! | `<c>.polyline_not_polyline` | the pick is not an LWPOLYLINE |
//! | `<c>.polyline_too_few_vertices` | fewer than three vertices |
//! | `<c>.polyline_degenerate` | a non-finite or zero-length vertex pair |
//! | `<c>.polyline_not_planar` | the vertices are not `+Z` coplanar |
//! | `<c>.polyline_arc_chain` | two consecutive arc segments (only one intervening arc is supported) |
//! | `<c>.polyline_radius_negative` | FILLET radius `< 0` |
//! | `<c>.polyline_distance_negative` | CHAMFER distance `< 0` |
//! | `<c>.polyline_angle_out_of_range` | the stored CHAMFER angle is outside `0..180` degrees |
//! | `<c>.polyline_arc_sweep` | a corner produced a non-representable arc sweep |
//! | `<c>.polyline_parameter_missing` | the session typed channel holds no finite number |
//! | `<c>.polyline_nothing_to_modify` | trim on: no corner could be applied |
//! | `<c>.polyline_no_join` | trim off: no joining entity would be created |
//!
//! `<c>` is `fillet` or `chamfer`. Capability gaps (not a polyline, not planar,
//! arc chain) are [`CadError::Unsupported`]; a supported shape whose numbers do
//! not work is [`CadError::InvalidInput`]. Viewer mode is refused by the command
//! layer ([`CommandId::requires_work_mode`]).
//!
//! ## Declared deviations
//!
//! * AutoCAD's radius auto-reduction is replaced by "skip the corner" (the
//!   documented 2026 behaviour for too-short segments).
//! * CHAMFER orientation is our rule (`A` incoming, `B` outgoing), asserted by a
//!   test.
//! * The trim-off joining entities follow the **active layer** (the same declared
//!   rule the two-line commands use).

#![allow(unused_imports, unused_macros)]
use super::helpers::{corner_tolerance, distance, normalize_signed};
use super::*;
use cad_geometry::{arc_sweep_to_bulge, is_xy_parallel};

mod build_candidate;
mod fillet_polyline;
mod polyline_corner_spec;
pub(crate) use build_candidate::{build_candidate, validate_spec};
#[cfg(test)]
pub(crate) use build_candidate::{
    polyline_corner_tolerance, two_line_fillet_plan, TwoLineFilletPlan,
};
pub(crate) use fillet_polyline::{invalid, plan_error, polyline_parameter};
pub(crate) use polyline_corner_spec::{
    assemble, plan_polyline_corners, refusal, Candidate, PolylineCornerSpec, PolylinePlan, Seg,
};
