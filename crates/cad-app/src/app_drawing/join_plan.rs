//! The JOIN planning predicates (source-object and MULTIPLE modes).

#![allow(unused_imports, unused_macros)]
use super::super::helpers::normalize_signed;
use super::super::*;
use super::{
    angle_tolerance, chain_pieces, invalid, join_tolerance, piece_from_geometry, unsupported,
};
use crate::command_payload::{JoinMode, JoinOptions};
use cad_geometry::{add, dot, length, scale, sub};

// The SPLINE source chain lives in its own file (code-size limit); it is a
// private helper module of this planner.
#[path = "join_spline.rs"]
mod spline_chain;
use spline_chain::{plan_splines, SplineCurve};

mod join_plan_plan_lines;
mod join_plan_tau;
pub(crate) use join_plan_plan_lines::{
    covering_span, normalize_positive, plan_arcs, plan_ellipses, plan_lines, plan_polyline_sources,
};
pub(crate) use join_plan_tau::{
    arc_list, arcs_share_circle, collinear, ellipse_list, ensure_all, line_list, longest_line,
    plan_join, plan_multiple, plan_source_object, refuse_unjointable, ArcEntry, EllipseEntry,
    Joined, Span, TAU,
};
