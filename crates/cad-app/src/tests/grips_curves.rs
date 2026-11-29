//! Grip model contract tests for the curved geometries (`CIRCLE`, `ARC`).
//!
//! Split from `tests::grips` (LINE/POINT, hit-testing and the refusal list) so
//! both files stay small; the shared fixtures (`p3`, `ent`, `grip_id`,
//! `assert_reason`, `assert_bits_eq`) are imported from there.
//!
//! The model is pure, so "nothing else moved" is a **bit** comparison and the
//! only tolerance appears where a distance is recomputed independently.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::grips::{assert_bits_eq, assert_reason, ent, grip_id, multi_leader, p3, reason};
use crate::grips::{
    apply_grip, grip_hit, grip_hit_planar, grips_for_entity, Grip, GripKind, REASON_DEGENERATE_ARC,
    REASON_DEGENERATE_RADIUS, REASON_STALE_HANDLE, REASON_UNSUPPORTED_KIND,
    REASON_ZERO_DISPLACEMENT,
};
use cad_db::DbEntity;

mod circle;
mod dragging_the_arc_start_endpoint_moves_only_its_a;
pub(crate) use circle::{
    a_quadrant_drag_measures_the_radius_in_the_circle_plane_not_in_3d,
    a_quadrant_drag_that_would_not_change_the_radius_writes_nothing,
    a_quadrant_drag_that_would_zero_the_radius_is_refused_by_name, arc,
    arc_endpoint_grips_lie_in_the_arcs_own_plane_frame,
    arc_exposes_the_centre_then_both_endpoint_grips, assert_close, circle,
    circle_exposes_a_centre_then_four_quadrants,
    circle_quadrant_grips_lie_in_the_circles_own_plane_frame, dot3,
    dragging_the_arc_centre_moves_it_rigidly,
    dragging_the_circle_centre_moves_it_and_keeps_radius_and_normal,
    each_quadrant_drag_sets_the_in_plane_radius, len3, sub3,
};
pub(crate) use dragging_the_arc_start_endpoint_moves_only_its_a::{
    a_circle_with_a_non_finite_handle_is_skipped_by_both_hit_rules,
    a_curve_id_is_stale_even_when_the_target_is_the_handle,
    a_geometry_with_no_grip_model_still_names_its_class,
    a_non_finite_target_is_refused_before_the_radius_rule,
    a_quadrant_is_hit_in_the_plan_view_at_another_elevation,
    an_arc_endpoint_drag_keeps_the_stored_sweep_direction,
    an_arc_endpoint_drag_that_collapses_the_arc_is_refused_by_name,
    an_arc_endpoint_drag_with_no_geometric_effect_writes_nothing,
    an_exact_tie_between_the_centre_and_a_quadrant_goes_to_the_centre,
    arc_refuses_a_kind_or_index_it_has_no_handle_for,
    circle_refuses_a_kind_or_index_it_has_no_handle_for,
    dragging_the_arc_end_endpoint_keeps_the_start_angle,
    dragging_the_arc_start_endpoint_moves_only_its_angle,
    grip_hit_finds_the_circle_centre_and_quadrant,
};
