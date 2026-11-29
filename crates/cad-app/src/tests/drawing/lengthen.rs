//! `LENGTHEN` edit-command contract tests.
//!
//! Pins the three modes (Delta / Percent / Total), the declared v1 rule that the
//! **end** endpoint always moves, the in-place update of the **same** entity
//! (identity / draw order / layer / type key preserved, one transaction / one
//! undo step) and every named refusal (nothing written, no revision bump, no undo
//! entry).

#![allow(unused_imports, unused_macros)]
use super::explode::part;
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer};

// The open-SPLINE extension policy, its exact shrink and its refusals live in
// their own file (code-size limit): a private child module of these tests.
mod arc_total_mode_reads_the_amount_as_an_included_a;
mod closed_objects_are_refused_and_open_curves_are_s;
#[path = "lengthen_spline.rs"]
mod spline;
mod tau;
pub(crate) use arc_total_mode_reads_the_amount_as_an_included_a::{
    a_mode_that_leaves_the_curve_at_the_same_length_is_unchanged,
    arc_total_mode_reads_the_amount_as_an_included_angle_in_degrees,
    dynamic_mode_can_move_the_start_when_the_new_point_is_near_it,
    dynamic_mode_moves_the_end_nearest_the_new_point,
    dynamic_mode_on_an_arc_projects_the_new_end_radially,
    dynamic_mode_unchanged_and_projection_failures_are_named,
    percent_mode_on_an_arc_scales_the_sweep,
};
pub(crate) use closed_objects_are_refused_and_open_curves_are_s::{
    a_missing_target_is_refused_by_name, a_static_pick_moves_the_endpoint_nearest_it,
    a_static_polyline_pick_trims_the_near_end_and_keeps_the_far_length,
    a_sub_element_reference_is_not_addressable,
    an_elliptical_arc_static_pick_moves_the_nearest_end,
    an_invalid_mode_or_amount_is_refused_defensively,
    closed_objects_are_refused_and_open_curves_are_supported, lengthen_dynamic,
    lengthen_is_one_undo_step_and_undo_restores_the_original_geometry,
    lengthen_needs_exactly_one_selected_curve, lengthen_static_pick, select_one,
    spline_trim_keeps_an_exact_sub_curve,
    total_on_an_arc_measured_from_the_nearest_pick_keeps_the_far_end, viewer_mode_refuses_lengthen,
};
pub(crate) use tau::{
    a_negative_delta_shortens_toward_the_kept_end, a_non_positive_new_length_is_refused_by_name,
    an_arc_beyond_one_full_turn_overflows_by_name, an_arc_sweep_of_exactly_one_turn_stays_an_arc,
    app_with, arc_delta_grows_the_sweep_and_keeps_centre_radius_and_start, arc_geometry,
    assert_invalid, build, curve_entity, degenerate_line_and_arc_targets_are_refused,
    delta_mode_moves_the_end_endpoint_and_preserves_the_entity, entity, entity_count,
    geometry_length, lengthen, line_geometry, line_source, near,
    percent_mode_uses_a_percentage_of_the_old_length, set_mode_value,
    total_mode_sets_the_absolute_length, undo_depth, viewer_app_with, DELTA, PERCENT, TAU, TOTAL,
};
