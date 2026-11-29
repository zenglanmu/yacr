//! Pure geometry for the two-object CHAMFER/FILLET planners.
//!
//! Declared from [`super`] with an explicit `#[path]` so the shared
//! `app_drawing/mod.rs` (owned by other lanes) needs no edit. Everything here is
//! pure: no database, no session, no history — the command layer resolves the
//! picks, calls one planner and commits the returned plan in one transaction.
//!
//! The contracts (distance order, angle derivation, the parallel auto-radius
//! derivation, trim-off semantics and every refusal code) are documented on the
//! command module [`super`] and repeated next to each construction.

#![allow(unused_imports, unused_macros)]
use super::super::helpers::{self, distance, normalize_signed};
use super::super::*;
use super::corner_curve::{plan_fillet_curve_curve, positive_z_normal, RoundCurve};
use super::corner_ellipse::{plan_fillet_with_ellipse, EllipseCurve};
use super::corner_line_curve::{plan_fillet_line_curve, PlanArgs};
use super::corner_sharp::plan_zero_radius;
use super::corner_spline::{plan_fillet_with_spline, SplineCurve};
use cad_geometry::{cross, infinite_line_intersection, length, normalize, scale, LineIntersection};

/// Re-export the shared straight-line resolver (keeps one refusal string for
/// both corner commands).
pub(super) use super::super::helpers::straight_line;
mod corner_geometry_fillet_curve;
mod corner_geometry_from_edit;
mod corner_geometry_plan_fillet_two_line;
pub(crate) use corner_geometry_fillet_curve::fillet_curve;
pub(crate) use corner_geometry_from_edit::{
    corner_frame, frame_angle, from_edit, helper_input, plan_chamfer_two_line, point_from, pt,
    retarget, unit_xy, ChamferSpec, Curve, Frame, GeometryUpdate, TwoLineCommandKind, TwoLineInput,
    TwoLinePlan,
};
pub(crate) use corner_geometry_plan_fillet_two_line::{
    arc, arc_position, plan_fillet_lines, plan_fillet_two_line, plan_parallel_fillet,
    retarget_pick_side, trim_arc_to,
};
