//! TRIM/EXTEND contract tests for the widened (curved) geometry subset.
//!
//! The supported targets are LINE, ARC and CIRCLE; the supported boundaries are
//! LINE, ARC, CIRCLE, ELLIPSE, LWPOLYLINE (straight or bulged) and SPLINE, in any
//! mix. The SPLINE boundary cases (sampled cuts, their approximation notes and the
//! refused closed-spline containment) live in `trim_spline_boundary.rs`.
//! INSERT/Opaque targets and boundaries stay explicit refusals that change
//! nothing, and every success is one transaction / one undo step.

#![allow(unused_imports, unused_macros)]
use std::f64::consts::PI;

use super::*;

mod tau;
mod trim_accepts_a_mixed_line_arc_and_bulged_polylin;
mod trim_delete_rule_respects_the_boundary_plane;
pub(crate) use tau::{
    angle_near, app_of, arc, circle, expect_arc, expect_line, extend, geometry_of, line, near,
    snapshot, trim, trim_arc_by_a_line_reports_the_angular_remainder_for_both_sweep_signs,
    trim_arc_refuses_a_pick_that_projects_outside_the_sweep,
    trim_circle_by_two_lines_leaves_the_picked_piece_as_an_arc,
    trim_circle_with_fewer_than_two_cuts_is_refused_without_change,
    trim_line_by_a_circle_keeps_the_picked_half_in_one_undo_step,
    trim_line_by_an_arc_honours_only_the_cut_on_the_arc_sweep,
    trim_refuses_a_pick_on_the_circle_axis, undo_depth, TAU,
};
pub(crate) use trim_accepts_a_mixed_line_arc_and_bulged_polylin::{
    at, extend_accepts_a_bulged_polyline_boundary,
    extend_arc_grows_past_half_a_turn_to_the_nearest_crossing,
    extend_arc_keeps_the_sweep_sign_when_extending_the_start,
    extend_arc_negative_sweep_grows_the_start_clockwise,
    extend_arc_refuses_when_nothing_lies_ahead_of_the_picked_end,
    extend_arc_to_a_line_ahead_keeps_the_sweep_sign,
    extend_line_refuses_when_nothing_lies_ahead_of_the_picked_end,
    extend_line_to_a_circle_ahead_stops_at_the_near_crossing,
    extend_line_uses_the_pick_projection_to_choose_the_end,
    trim_accepts_a_mixed_line_arc_and_bulged_polyline_boundary_set,
    trim_delete_rule_covers_a_closed_bulged_polyline,
    trim_delete_rule_covers_circle_ellipse_and_full_arc_boundaries,
    trim_deletes_a_circle_wholly_inside_a_closed_boundary, trim_line_by_a_closed_ellipse_boundary,
    trim_refuses_an_arc_target_whose_sweep_exceeds_a_full_turn,
    trim_reports_no_approximation_note_when_every_cut_is_analytic,
};
pub(crate) use trim_delete_rule_respects_the_boundary_plane::{
    trim_arc_uses_the_pick_radial_projection_at_a_wrong_radius,
    trim_delete_rule_respects_the_boundary_plane,
    trim_line_uses_the_pick_projection_well_beyond_the_world_tolerance,
    trim_reports_the_sampled_approximation_for_a_non_analytic_pair,
};
