//! `BREAK`: remove the span between two projected picks and keep the
//! complementary piece(s).
//!
//! AutoCAD's two-point `BREAK` takes an entity pick (which is also the first
//! break point) and a second break point. This build supports **LINE**, **ARC**,
//! **CIRCLE**, **ELLIPSE** (full ellipse and elliptical arc), **SPLINE** and
//! **LWPOLYLINE** targets.
//! The **second** point may be off the object: it is projected to the nearest
//! point of the target curve before splitting (the first point is the entity
//! pick and must still project inside an open target's own span).
//!
//! The `F` first-point override is supported at the command layer: the payload
//! carries the resolved `target` ref separately from `first`, so `first` may be
//! any point on the target, not necessarily the entity-pick point. (The
//! interactive capture switches to that three-click form when the session
//! `breakFirstPoint` flag is set: entity pick, first break point, second break
//! point.)
//!
//! The picks are projected onto the target's own parameter space with the same
//! [`TargetCurve`] abstraction TRIM/EXTEND use, so there is one parameter model
//! and one tolerance helper ([`cut_tolerance`]) rather than a second break-only
//! rule:
//!
//! * an open analytic target (LINE/ARC/SPLINE) uses `u ∈ [0, 1]`; the first pick
//!   (the entity pick) must project inside that span, while the **second** pick
//!   may be off the object and is projected/clamped to the nearest point. The
//!   pieces `[0, u1]` and `[u2, 1]` are kept, each only when it is longer than
//!   the parameter tolerance;
//! * a periodic target (a full CIRCLE or a full ELLIPSE) normalises both
//!   parameters into `[0, 1)` and keeps the **one** complement starting at `u2`
//!   and wrapping through the seam. The stored entity therefore becomes an ARC
//!   or an elliptical arc;
//! * a **partial ELLIPSE** (an elliptical arc) is an open target with its own
//!   `u ∈ [0, 1]` along `start → start + sweep`; the two complementary
//!   elliptical arcs `[0, u1]` and `[u2, 1]` are kept. The **first** pick must
//!   project inside the arc's own sweep (`break.pick_outside_span`), the second
//!   is projected/clamped, exactly like an ARC;
//! * a LWPOLYLINE uses its own segment parameter `u ∈ [0, segments]` (each
//!   segment spans one unit). An **open** polyline keeps `[0, u1]` and
//!   `[u2, segments]`, preserving the bulge of every split segment. A **closed**
//!   polyline removes the forward span from the first pick to the second and
//!   becomes **one open polyline starting at the second break point** and
//!   wrapping through the seam back to the first pick; its bulges are preserved
//!   (and split) along that kept span.
//!
//! ## Refusals (all before the transaction)
//!
//! | code | meaning |
//! | --- | --- |
//! | `break.invalid_point` | `first`/`second` has a NaN/infinite coordinate |
//! | `break.not_addressable` | block-instance member, sub-element, or non-model-space target |
//! | `break.target_missing` | the target ref does not resolve (or is another document's) |
//! | `break.projection_failed` | a pick has no projection at all (degenerate target, pick on the ARC/CIRCLE axis) |
//! | `break.pick_outside_span` | the **first** pick projects outside `[0, 1]` on an open analytic target (the second is projected/clamped) |
//! | `break.zero_span` | the two parameters are the same (nothing to remove) |
//! | `break.whole_curve` | the span covers the whole curve (the object would vanish) |
//! | `break.degenerate_piece` | `with_span` cannot keep a well-formed piece (e.g. too few SPLINE control points) |
//! | `break.bulged_segment` | a non-planar polyline carries a bulge (no circular arc exists) |
//!
//! A refusal writes nothing: no revision bump, no `ChangeSet`, no undo entry.
//!
//! ## Transaction shape
//!
//! Everything is computed before the transaction is opened. On success the source
//! entity is **retained as the first piece** (same id, layer, space, draw order
//! and display sidecar; only its geometry and `type_key` change). When a second
//! piece exists it is inserted with a fresh id on the source's layer/space/draw
//! order and the source's display attributes. One transaction / one undo step;
//! undo restores the original geometry and removes the inserted piece.

#![allow(unused_imports, unused_macros)]
use super::polyline_curve::PolylineCurve;
use super::trim_curves::{cut_tolerance, norm_tau, TargetCurve};
use super::*;
use cad_db::DbObject;

// The `BREAKATPOINT` single-point split lives in its own file (code-size limit);
// it is a private helper module of this file, not a second command surface.
#[path = "break_at_point.rs"]
mod at_point;
mod open_polyline_pieces;
mod tau;
pub(crate) use open_polyline_pieces::{
    closed_polyline_pieces, ellipse_axes, ellipse_pick_param, ellipse_pieces, open_polyline_pieces,
};
pub(crate) use tau::{open_pieces, periodic_pieces, refusal, TAU};
