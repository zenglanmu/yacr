//! The exact rational-Bezier weld behind `JOIN MULTIPLE`'s mixed-type result.
//!
//! `JOIN MULTIPLE` on a selection that mixes a SPLINE with LINEs, ARCs and open
//! POLYLINEs converts **every** participant into an exact NURBS piece and welds
//! them into one clamped `AcDbSpline`:
//!
//! | source | exact representation |
//! | --- | --- |
//! | LINE | degree-1 clamped Bezier (the chord) |
//! | ARC | rational quadratic Bezier spans (`w = cos(Δ/2)`), split into ≤ 90° spans |
//! | ELLIPSE (elliptical arc) | the affine image of the ARC construction (same `w = cos(Δ/2)`, midpoint scaled by the major/minor axes) |
//! | POLYLINE | one degree-1 span per straight segment, one rational quadratic span per bulged segment |
//! | SPLINE | its own clamped B-spline, decomposed into Bezier spans by exact knot insertion |
//!
//! Every span is then elevated (homogeneous rational Bezier elevation, exact) to
//! the selection's common degree — the largest source degree — and the whole
//! chain is assembled as one clamped B-spline whose interior knots have
//! multiplicity `degree + 1` (an exact C0 weld of the spans). The result keeps
//! the arcs' rational weights, so a welded arc is still the same circle to the
//! last bit of the representation.
//!
//! ## Scope
//!
//! * Every source kind JOIN supports (`LINE`, `ARC`, `ELLIPSE` elliptical arc,
//!   `POLYLINE`, `SPLINE`) converts exactly; an ellipse is the affine image of
//!   the circular rational-quadratic construction, so no sampling or refit is
//!   involved.
//! * `JOIN CLOSE` welds the contiguous chain and marks the result closed (the
//!   domain model now carries the SPLINE closed flag, DXF group 70 bit 1). The
//!   two chain ends must already meet: a gap is refused as `join.not_closed`,
//!   never bridged with an invented segment.
//! * Pieces must touch end-to-end (within [`super::join_tolerance`]); JOIN never
//!   bridges a gap. As in the pure-SPLINE mode the result may be 3D — only the
//!   POLYLINE result keeps the `join.noncoplanar` scope boundary.
//!
//! Nothing here writes: the plan is resolved before the single transaction in
//! [`super::Application::join_entities`].

#![allow(unused_imports, unused_macros)]
use super::super::*;
use super::plan::Joined;
use super::{angle_tolerance, invalid, join_tolerance, unsupported};
use cad_geometry::{
    add, arbitrary_axis, bulge_arc_geometry, clamped_uniform_knots, cross, is_xy_parallel, length,
    normalize, scale,
};

mod join_nurbs_span;
mod join_nurbs_spline_spans;
pub(crate) use join_nurbs_span::{
    arc_spans, dehomogenize, elevate_once, ellipse_spans, homogeneous, line_span, polyline_spans,
    Span,
};
pub(crate) use join_nurbs_spline_spans::{
    assemble, chain_spans, insert_knot, plan_mixed_weld, reversed_chain, spline_spans,
};
