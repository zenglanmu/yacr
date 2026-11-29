//! The **arc-segment (bulge)** arm of the LWPOLYLINE `OFFSET`.
//!
//! [`super::offset_polyline::offset_polyline`] handles polylines whose every
//! segment is straight; this module handles the rest. A segment with a real bulge
//! (`|bulge| > STRAIGHT_BULGE`) is a circular arc, and it is offset **exactly**:
//! the result is a concentric arc, never a sampled or polyline-approximated one.
//!
//! ## The frame
//!
//! Everything is computed in the polyline's own plane, whose normal `n` comes from
//! [`cad_geometry::polyline_plane_normal`] — the single authority the tessellator
//! and EXPLODE already use. For 2D (XY-parallel) data that is `+Z` even when the
//! vertex winding is clockwise, so a clockwise ring's bulges are read in the DXF
//! sign convention and are never silently mirrored. A polyline whose **chords** are
//! all collinear has no plane of its own; if it still carries a bulge the plane is
//! genuinely ambiguous, so it is refused (`offset.ambiguous_plane`) instead of
//! assuming `+Z` — a bulge read in the wrong plane is a different arc.
//!
//! ## One pick, one side, one distance
//!
//! As in the straight arm, the pick decides **one** signed distance `s` for the
//! whole polyline: the pick's displacement along `m = cross(n, u)` at the nearest
//! point of the nearest segment, where `u` is that segment's unit tangent.
//!
//! * **line**: `s = (pick − start)·m` (the LINE arm's rule, shared through
//!   [`super::offset_polyline::line_pick`]);
//! * **arc** of radius `R` and signed sweep `σ` about `n`: with
//!   `u = sign(σ)·(−sin φ, cos φ)` and `r̂ = (cos φ, sin φ)`,
//!   `m = cross(n, u) = −sign(σ)·r̂`. The pick's distance to the arc's own circle
//!   is the radial difference `|pick − c| − R`, so
//!   `s = (|pick − c| − R)·(−sign σ)`. This is the same quantity the line rule
//!   computes (the pick's displacement along `m`), just measured radially.
//!
//! ## Offsetting a segment
//!
//! A line moves by the vector `s·m` (unchanged from the straight arm). An arc is
//! **concentric**, because its every point moves by
//! `s·m = −s·sign(σ)·r̂`, i.e. along the radius:
//!
//! ```text
//! R' = R − s·sweep.signum()        (centre unchanged)
//! ```
//!
//! `s` already carries the side and `sweep.signum()` is `+1` counter-clockwise
//! about `n`; with `R' = |pick − c|` whenever the picked segment is that arc, the
//! two rules agree by construction. `R' <= tol` is refused as
//! `offset.arc_collapsed` — the segment is neither deleted nor blended into its
//! neighbours (that is AutoCAD's behaviour, not this command's).
//!
//! ## Joins
//!
//! Every interior vertex joins its two offset segments at the intersection
//! **nearest the source vertex**: the analytic miter for line/line (the straight
//! arm's formula, shared through
//! [`super::offset_polyline::miter_vertex`]), and
//! [`cad_geometry::GeometryEngine::intersect_local`]'s analytic conic
//! intersection for line/circle and circle/circle. The circle is fed as a
//! `Circle` and never as an `Arc`: the `Arc` arm filters hits by the source
//! segment's span, and a miter point legitimately lies outside it. The line probe
//! is extended past the corner exactly as FILLET extends its own lines.
//!
//! * zero candidates ⇒ `offset.join_failed`;
//! * two candidates equidistant from the source vertex (within the world
//!   tolerance) ⇒ `offset.join_failed`: nothing picks one over the other;
//! * one candidate is taken as it is — a tangent join is one point, not an
//!   ambiguity;
//! * a candidate outside the source segment's own span is a legitimate **trim**,
//!   not a refusal.
//!
//! A **tangency** is resolved in closed form rather than by the engine: at a
//! tangent pair the engine's analytic solve returns the double root of a quadratic
//! whose discriminant is ~0, where a relative error of `eps` becomes `sqrt(eps)`.
//! Measured on this machine, that drifts the root by ~3e-10 and can flip the
//! discriminant negative, i.e. turn the most common bulged-polyline join (every
//! join of a FILLET-rounded outline) into a spurious `join_failed`. The tangent
//! case has an exact closed form (the perpendicular foot for a line/circle pair,
//! the centre-line touch point for a circle/circle pair), and it is classified
//! with the same distance/radius comparison `cad-geometry`'s own circle solve
//! uses, so the two never disagree about what "tangent" means.
//!
//! ## Re-deriving a trimmed arc
//!
//! An interior arc is trimmed to its two join points. `start`/`sweep` are
//! re-derived from the **centre angles** of those points in the traversal
//! direction, so the sweep's sign is preserved by construction and the result is
//! the forward piece of the offset circle. The sweep is converted with
//! [`cad_geometry::arc_sweep_to_bulge`] and the emitted bulge is fed back through
//! [`cad_geometry::bulge_arc_geometry`]: the recovered centre, radius and sweep
//! must equal the planned ones (`offset.arc_mismatch` otherwise), so a wrong sign
//! can never reach the database.
//!
//! A trimmed arc may **grow**: an outward miter extends *both* of its neighbours,
//! and for an arc "longer" means a larger sweep, exactly as a straight segment
//! gets longer at the same corner. The one thing it may not do is wrap to the far
//! side of its own circle, so growth is capped at half a turn
//! (`|new| <= |old| + π`) — the same bound EXTEND puts on one extension step.
//!
//! ## Refusals (explicit, nothing written)
//!
//! | code | meaning |
//! | --- | --- |
//! | `offset.bulge_segment` | a non-finite bulge, a bulge that is not a constructible arc (a full turn or more, or a degenerate chord) |
//! | `offset.arc_collapsed` | `R' <= tol`: the concentric radius vanishes |
//! | `offset.join_failed` | no intersection between two offset segments, or two equally near ones |
//! | `offset.ambiguous_plane` | every chord is collinear yet a bulge is present (no plane) |
//! | `offset.non_planar` | a vertex off the polyline's own plane |
//! | `offset.arc_mismatch` | the trimmed arc does not survive the bulge round-trip, or wrapped to the far side |
//! | `offset.collapsed` | a trimmed arc or an offset line segment that folds back or shrinks away |
//!
//! A non-finite vertex, a zero-length segment, a pick on the polyline and fewer
//! than two vertices stay `InvalidInput`.
//!
//! ## Declared limitations / deviations
//!
//! * **No global self-intersection trimming.** An offset whose *distant* pieces
//!   cross each other is not detected — the same known gap the straight arm
//!   declares.
//! * **No segment deletion or neighbour blending.** AutoCAD erases an arc whose
//!   offset radius vanishes and re-cases the neighbours; here it is a named
//!   refusal (`offset.arc_collapsed`). Nothing is re-centred, mirrored or flipped
//!   to the other side of its circle ("CYLINDER-style" recasing does not happen).
//! * **Tangent joins are one point.** A tangency is resolved by its closed form
//!   (see above) and accepted, not refused as "ambiguous"; two *distinct*
//!   candidates equally near the vertex are refused.
//! * **Arc growth is allowed** (see above): a strict `|new| <= |old|` rule would
//!   refuse every outward offset at a convex corner.
//! * **`OFFSETGAPTYPE` 1/2** replace the miter with the fill geometry from
//!   [`super::offset_gap`] at every **diverging** joint; a crossing keeps the
//!   miter trim, so the sharp path is unchanged.

#![allow(unused_imports, unused_macros)]
use super::helpers::offset_tolerance;
use super::offset_polyline::{
    line_pick, miter_vertex, turn_sine_tolerance, unit_segment_directions, STRAIGHT_BULGE,
};
use super::*;
use crate::command_payload::OffsetGapType;
use cad_geometry::{
    add, arbitrary_axis, arc_sweep_to_bulge, bulge_arc_geometry, cross, dot, length,
    polyline_plane_normal, scale, sub, DefaultGeometryEngine, GeometryEngine,
};

mod full_turn;
mod tangency_point;
pub(crate) use full_turn::{
    arc_pick, arc_plane_normal, join_vertex, offset_polyline_with_arcs, offset_segment,
    open_vertex, pick_signed_distance, source_arcs, OffsetSegment, SourceArc, FULL_TURN,
    MAX_SWEEP_GROWTH,
};
pub(crate) use tangency_point::{
    angle_on_arc, arc_segment_bulge, circle_probe, join_candidates, line_probe, nearest_candidate,
    norm_tau, rederive_bulges, require_no_line_collapse, require_recovered_arc, tangency_point,
};
