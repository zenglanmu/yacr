//! Grip model contract tests (`crate::grips`).
//!
//! These pin the whole implemented surface: which handles exist, in which order,
//! how a handle is hit-tested (including the tie-break), and what a single-handle
//! drag writes or refuses. There is no command, transaction or renderer involved
//! — the model is pure, so the assertions are exact `f64` bit comparisons instead
//! of tolerances wherever "nothing else moved" is the claim.

#![allow(unused_imports, unused_macros)]
use super::*;

use crate::grips::{
    apply_grip, grip_hit, grip_hit_planar, grips_for_entity, Grip, GripId, GripKind,
    REASON_NON_FINITE_TARGET, REASON_STALE_HANDLE, REASON_UNSUPPORTED_KIND,
    REASON_ZERO_DISPLACEMENT,
};
use cad_db::{DbEntity, DbObject};

mod grip_hit_planar_tie_goes_to_the_first_candidate;
mod p3;
pub(crate) use grip_hit_planar_tie_goes_to_the_first_candidate::{
    a_midpoint_drag_keeps_a_diagonal_line_parallel_and_the_same_length,
    apply_grip_moves_only_the_dragged_line_endpoint, apply_grip_moves_the_point_position,
    apply_grip_refuses_a_kind_with_no_grip_model, apply_grip_refuses_a_non_finite_target,
    apply_grip_refuses_a_point_grip_on_a_line,
    apply_grip_refuses_an_endpoint_grip_on_a_point_entity,
    apply_grip_refuses_an_out_of_range_index, apply_grip_refuses_zero_displacement,
    apply_grip_translates_the_whole_line_from_its_midpoint,
    grip_hit_planar_tie_goes_to_the_first_candidate_in_input_order,
    grip_positions_match_the_geometry_without_rounding_drift,
};
pub(crate) use p3::{
    assert_bits_eq, assert_reason, ellipse_exposes_a_centre_and_axis_grips, ent,
    grip_hit_picks_the_nearest_handle_within_tolerance,
    grip_hit_planar_ignores_z_where_the_3d_rule_misses,
    grip_hit_planar_picks_the_nearest_handle_within_tolerance,
    grip_hit_planar_returns_none_outside_tolerance_and_for_degenerate_inputs,
    grip_hit_planar_skips_entities_that_expose_no_grips,
    grip_hit_returns_none_outside_tolerance_and_for_degenerate_inputs,
    grip_hit_skips_entities_that_expose_no_grips,
    grip_hit_tie_goes_to_the_first_candidate_in_input_order, grip_id, len3, line,
    line_exposes_two_endpoint_grips_then_the_midpoint, midpoint_of, multi_leader,
    multi_leader_exposes_no_grips, p3, point_exposes_one_point_grip, reason, sub3,
};
