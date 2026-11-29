//! The `OFFSETGAPTYPE` fill geometry (fillet / chamfer) for polyline offsets.
//!
//! Split out of the two offset arms so all three files stay inside the code-size
//! limit. Every joint is first resolved as the sharp analytic miter (the arms'
//! own `join_vertex` / `miter_vertex`); a gap exists only when that miter requires
//! **both** offset segments to be extended (the miter lies past the previous
//! segment's end and behind the next segment's start). Where the segments already
//! cross (a concave corner) there is no gap to fill and the miter is kept.
//!
//! * `OFFSETGAPTYPE` 2 (`Chamfer`): a straight segment joins the two untrimmed
//!   offset segment ends.
//! * `OFFSETGAPTYPE` 1 (`Fillet`): a tangent arc of radius equal to the offset
//!   distance, centred on the **source vertex**. Both offset segment ends lie at
//!   exactly the offset distance from that vertex (`p = vertex + s·m` for a line,
//!   `|R′ − R| = |s|` for a concentric arc), so the circle centred there passes
//!   through both ends and is tangent to both carriers — the exact fillet AutoCAD
//!   draws. The emitted bulge is verified through the single `bulge → arc`
//!   authority before it is accepted.
//!
//! Straight silence is never invented: a real gap under `Sharp` is the ordinary
//! miter, and the pre-existing collapse/ambiguity refusals are unchanged.

#![allow(unused_imports, unused_macros)]
use super::helpers::offset_tolerance;
use super::offset_polyline::{miter_vertex, require_no_closed_self_intersection};
use super::offset_polyline_bulge::{
    arc_segment_bulge, join_vertex, open_vertex, OffsetSegment, SourceArc,
};
use super::*;
use cad_geometry::{add, bulge_arc_geometry, cross, dot, length, scale, sub};

mod arc_joint;
mod joint_vertices;
pub(crate) use arc_joint::{
    arc_joint, arc_tangent, require_no_line_collapse_gapped, segment_end_direction,
    segment_end_point, segment_start_direction, segment_start_point, unit_or_zero,
};
pub(crate) use joint_vertices::{
    fillet_bulge, finish_gapped, gapped_arc_ring, offset_straight_with_gap, push_joint,
    require_no_gapped_line_collapse, straight_joint, JointVertices,
};
