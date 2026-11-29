//! The LWPOLYLINE arm of `OFFSET`: a constant-distance, **miter-joined** offset.
//!
//! ## What is supported
//!
//! Open and closed polylines in any plane. A segment whose bulge is within
//! [`STRAIGHT_BULGE`] is straight and is offset here; a segment with a real bulge
//! is a circular arc and is offset by the sibling arm
//! [`super::offset_polyline_bulge`] (concentric, exact, arc-aware joins — see that
//! module for the construction and its refusals). Both arms keep the vertex count
//! and order (`n` in → `n` out), the closed flag, and carry one bulge per vertex.
//!
//! The pick point (`side_point`) decides **one** side and **one** distance for the
//! whole polyline, exactly like the LINE arm: the distance is the pick's in-plane
//! distance to the picked (nearest) segment, and every segment is moved that far to
//! the pick's side. Straight vertices are joined with **miter** joins.
//!
//! ## `OFFSETGAPTYPE`
//!
//! [`OffsetGapType::Sharp`] (0) is this module's analytic miter. `Fillet` (1) and
//! `Chamfer` (2) fill each real gap at a joint through [`super::offset_gap`]: the
//! tangent arc of radius equal to the offset distance (centred on the source
//! vertex) or the straight segment between the two offset segment ends. Where the
//! offset segments cross (a concave corner) the miter trims and no gap is filled;
//! the sharp path is byte-identical to the pre-gap-type implementation.
//!
//! ## Declared construction (straight segments)
//!
//! With `n` the polyline's plane unit normal, `u_i` the unit direction of segment
//! `i` and `m_i = cross(n, u_i)` its in-plane `+90°` direction, the offset of
//! segment `i` is `p + s·d·m_i` (`d` the distance, `s` the pick's side sign) and
//! the vertex between segments `a` and `b` moves by
//!
//! ```text
//! s·d·(m_a + m_b) / (1 + m_a·m_b)
//! ```
//!
//! which is the analytic miter point (the intersection of the two offset lines).
//! The end vertices of an **open** polyline are not mitred: they move with their
//! own single segment (`p + s·d·m_i`), so no end cap is invented.
//!
//! The plane is derived from the polyline itself (the first pair of non-parallel
//! adjacent segment directions); a non-planar polyline is refused. A polyline
//! whose segments are **all collinear** (a "straight" polyline) has no plane of
//! its own, so — like the LINE arm — its plane is the one the line spans with the
//! pick point. (With a bulge present that is no longer sound: an arc read in an
//! assumed plane is a different arc, so the arc arm refuses it as
//! `offset.ambiguous_plane`.) The pick's out-of-plane component is ignored: it
//! decides only the side and the distance *within* the polyline's plane.
//!
//! ## Refusals (explicit, nothing written)
//!
//! * a bulge that is not a constructible arc (non-finite, or a full turn or more)
//!   ⇒ `Unsupported` naming `offset.bulge_segment`; an arc segment that cannot be
//!   offset ⇒ the arc arm's own named refusals (`offset.arc_collapsed`,
//!   `offset.join_failed`, `offset.ambiguous_plane`, `offset.arc_mismatch`);
//! * a degenerate (zero-length) segment, fewer than two vertices, a non-finite
//!   vertex, a zero-area closed polyline or a pick on the polyline itself
//!   (distance 0) ⇒ `InvalidInput`;
//! * a non-planar polyline ⇒ `Unsupported` naming `offset.non_planar` (there is no
//!   single offset side for a skew vertex);
//! * a result that **collapses at a vertex** — a near-180° reversal (the miter
//!   denominator vanishes), or an offset segment that folds back or shrinks to
//!   nothing — ⇒ `Unsupported` naming `offset.collapsed`, instead of emitting
//!   bow-tie geometry.
//!
//! ## Honest limitation
//!
//! Only **vertex-local** collapse is detected by the miter/join checks. A
//! **closed** offset ring is additionally sampled and refused by name
//! (`offset.self_intersection`) if it crosses itself away from a vertex; an
//! **open** offset polyline is not self-intersection-checked (Autodesk does not
//! document a trimming rule for either case, and this build does not invent
//! one).

#![allow(unused_imports, unused_macros)]
use super::helpers::offset_tolerance;
use super::*;
use crate::command_payload::OffsetGapType;
use cad_geometry::{
    add, arbitrary_axis, clamped_uniform_knots, cross, dot, length, normalize, scale, sub,
    tessellate_geometry, NurbsCurve, TessellationParams,
};

#[cfg(test)]
mod self_intersection_tests {
    use super::*;

    /// Closed self-intersection is not documented by Autodesk, so the ring check
    /// must report the named refusal (never trim/fill). A bow-tie ring is the
    /// smallest shape that crosses itself away from any vertex.
    #[test]
    fn a_closed_ring_that_crosses_itself_is_refused_by_name() {
        let geometry = SemanticGeometry::Polyline {
            points: vec![
                Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 10.0,
                    y: 10.0,
                    z: 0.0,
                },
                Point3 {
                    x: 10.0,
                    y: 0.0,
                    z: 0.0,
                },
                Point3 {
                    x: 0.0,
                    y: 10.0,
                    z: 0.0,
                },
            ],
            bulges: Vec::new(),
            closed: true,
            width: 0.0,
        };
        let error = require_no_closed_self_intersection(
            &geometry,
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            1e-6,
        )
        .expect_err("a bow-tie ring crosses itself");
        match error {
            CadError::Unsupported(reason) => {
                assert!(reason.contains("offset.self_intersection"), "{reason}");
            }
            other => panic!("expected Unsupported, got {other:?}"),
        }
    }
}
mod offset_ellipse_as_spline;
mod straight_bulge;
pub(crate) use offset_ellipse_as_spline::{
    offset_ellipse_as_spline, offset_spline_as_spline, pick_side_and_distance,
    require_no_closed_self_intersection, segments_properly_cross, spline_tangent,
};
pub(crate) use straight_bulge::{
    line_pick, miter_reversal_tolerance, miter_vertex, offset_polyline,
    offset_polyline_with_distance, pick_signed_distance, polyline_normal,
    require_no_vertex_collapse, sample_steps, sample_tolerance, spline_through_points,
    turn_sine_tolerance, unit_segment_directions, STRAIGHT_BULGE,
};
