//! Unit tests.

#![allow(unused_imports, unused_macros)]
use super::*;

mod closed_spline_tessellates_to_a_closed_loop;
mod p;
pub(crate) use closed_spline_tessellates_to_a_closed_loop::{
    body_transform_keeps_the_exact_brep_tolerance_in_model_units, circle_with_radius,
    closed_spline_tessellates_to_a_closed_loop,
    closed_spline_with_coincident_ends_gains_no_duplicate_vertex, dense_bulge_polyline,
    fallback_bounds_a_dense_bulge_polyline_to_the_segment_budget,
    fallback_chord_never_drops_below_the_computation_tolerance,
    fallback_extent_follows_a_hatch_like_the_compound_it_replaced,
    fallback_params_are_scale_relative_and_budgeted,
    text_transform_is_a_similarity_and_refuses_stretch_and_mirror,
};
pub(crate) use p::{
    arc_sweep_to_bulge_refuses_a_full_turn_and_non_finite_sweeps,
    arc_sweep_to_bulge_round_trips_through_bulge_arc_geometry,
    arc_sweep_to_bulge_stays_finite_just_under_a_full_turn,
    arc_sweep_to_bulge_treats_zero_as_a_straight_segment,
    bulge_arc_geometry_recovers_a_semicircle_and_has_no_zero_bulge_arc,
    bulge_semicircle_hits_lower_apex_for_ccw, circle_tessellation_respects_tolerance,
    image_and_mask_are_finite_with_finite_placement,
    infinite_line_intersection_distinguishes_point_parallel_and_collinear, line_bounds_are_exact,
    local_intersection_finds_crossing_lines, mask_tessellates_to_a_closed_boundary, p,
    ray_hits_work_plane, sample_image, transform_moves_image_origin_but_not_pixels,
    transform_round_trips_translation,
};
