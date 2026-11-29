//! `DIVIDE`: place POINT marks (or block references) at equal **arc-length**
//! divisions of one curve.
//!
//! The capture is the zero-point pre-selection shape
//! ([`crate::draw_tool::DrawToolKind::Divide`]): the one selected curve is the
//! whole input and the segment count is the session typed channel
//! ([`crate::draw_tool::ToolParameter::DivideSegments`], an integer in `2..=1024`,
//! default `2`). Nothing is picked inside the command.
//!
//! ## Point placement (equal arc length, never raw parameter)
//!
//! | target | marks |
//! | --- | --- |
//! | `LINE`, `ARC` (open) | `N − 1` interior POINTs at arc length `k/N`, `k = 1..N−1` |
//! | `CIRCLE`, a full-turn `ARC`, a full `ELLIPSE` (periodic) | `N` POINTs at `k/N`, `k = 0..N−1` |
//! | `SPLINE` | `N − 1` POINTs at equal arc length of the sampled curve |
//! | open `LWPOLYLINE` (straight **or bulged**) | `N − 1` POINTs at arc length `k/N · total` |
//! | closed `LWPOLYLINE` (straight **or bulged**) | `N` POINTs at arc length `k/N · total` |
//! | elliptical arc (open) | `N − 1` POINTs at equal ellipse arc length |
//!
//! A LINE/ARC/CIRCLE uses the shared [`TargetCurve`] model TRIM/EXTEND/BREAK use,
//! whose `point_at` is already arc-length proportional for those kinds. SPLINE
//! and ELLIPSE instead use a local adaptive chord table and invert it to equal
//! arc length; a spline's raw knot parameter is never used directly. A LWPOLYLINE
//! is walked by an exact per-segment table: straight chords and circular bulges
//! (`radius · |sweep|`), so a bulged segment is divided exactly, not approximated.
//!
//! ## ARRAYPATH fraction rule
//!
//! [`path_distribution`] (ARRAYPATH) uses `i / (count - 1)` on an open path but
//! `i / count` on a **periodic** one (CIRCLE, a full-turn ARC or ELLIPSE, a
//! closed LWPOLYLINE), because `point_at(1.0) == point_at(0.0)` there. Without
//! this the final copy duplicated the seam — and `count == 2` on a circle put
//! both copies on one point. Its tangent is analytic for a LWPOLYLINE (chord or
//! bulge-arc tangent, outgoing segment at a vertex) and `None` when the path has
//! no in-plane direction.
//!
//! Every mark is a new `POINT` on the **active layer** in **model space**, in one
//! transaction / one undo step, through the shared create funnel; the source curve
//! is **retained**.
//!
//! ## Block option
//!
//! AutoCAD's `DIVIDE … B` inserts a named block at each division point instead of
//! a POINT. That option is accepted through the existing typed
//! `InsertBlock { name, .. }` payload: `name` is the existing block to place, the
//! `insertion` field is a finite placeholder (the division points are the real
//! insertions), and the curve selection comes from the session. The interactive
//! capture selects this shape when the session `divideUseBlock` flag is set: the
//! terminal text step supplies the block name. Each mark becomes an independent
//! `INSERT` on the active layer, with the importer's own
//! `T(insertion) · T(−base_point)` transform and uniform scale `1`.
//!
//! AutoCAD 2026 then asks "Align block with object? [Yes/No]"
//! ([`crate::draw_tool::ToolParameter::DivideAlignBlock`], default No). With
//! Yes, each block is rotated to the object's **local tangent direction at its
//! division point** (the transform becomes
//! `T(insertion) · R(tangent) · T(−base_point)`); with No every block keeps
//! rotation `0`. Uniform scale stays `1` either way.
//!
//! ## Refusals (all before any write)
//!
//! | code | meaning |
//! | --- | --- |
//! | `divide.needs_one` | `refs` does not hold exactly one selected entity |
//! | `divide.not_addressable` | block-instance member, sub-element, or non-model-space target |
//! | `divide.target_missing` | the ref does not resolve (or belongs to another document) |
//! | `divide.invalid_segments` | the session count is not an integer in `2..=1024` |
//! | `divide.degenerate` | non-finite/degenerate geometry, fewer than two vertices, non-positive total length |
//! | `divide.invalid_name` / `divide.unknown_block` / `divide.block_metadata_missing` | the block option's name or definition |
//! | `divide.bulged_segment` | a non-planar polyline carries a bulge (no circular arc exists) |
//!
//! Every other geometry kind is the explicit [`CadError::Unsupported`]. Work-only
//! through [`crate::CommandId::Divide`].

#![allow(unused_imports, unused_macros)]
use super::arc_length::ArcLengthTable;
use super::polyline_curve::PolylineCurve;
use super::trim_curves::{cut_tolerance, TargetCurve};
use super::*;
use crate::draw_tool::rotation_transform;

mod division_points;
mod refusal;
mod sampled_marks;
pub(crate) use division_points::{
    division_points, ellipse_division_points, ellipse_path_point_at, path_degenerate,
    path_distribution, path_is_periodic, sampled_path_positions, ARRAY_PATH_KINDS,
};
pub(crate) use refusal::{
    divide_segments, error_detail, kind_name, refusal, resolve_divide_block, DivideMarks,
};
pub(crate) use sampled_marks::{curve_tangent_angle, direction_angle, sampled_marks};
