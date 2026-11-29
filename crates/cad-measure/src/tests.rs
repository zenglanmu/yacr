//! Unit tests.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::MeasurementAlgorithm;
use cad_domain::*;

mod angle_is_scale_invariant_for_large_finite_arms;
mod engine;
pub(crate) use angle_is_scale_invariant_for_large_finite_arms::{
    angle_accepts_finite_arms_whose_lengths_exceed_f64_range,
    angle_is_scale_invariant_for_large_finite_arms, angle_rejects_non_finite_arm_subtraction,
    angle_rejects_non_finite_points_in_every_position, angle_rejects_zero_and_below_tolerance_arms,
    hatch_boundary_vertices_remain_snap_points,
    paper_and_viewport_measurements_are_distinguishable, paper_area_is_planar_on_the_sheet,
    paper_distance_is_measured_directly_on_the_sheet,
    planar_angle_projects_large_finite_arms_before_normalization,
    polygon_area_rejects_self_intersection,
    unknown_units_display_drawing_units_and_record_the_source,
    viewport_model_angle_is_defined_in_model_space,
    viewport_model_area_rejects_a_non_coplanar_ring,
    viewport_model_distance_uses_the_verified_inverse,
    viewport_model_without_a_valid_inverse_is_disabled,
};
pub(crate) use engine::{
    angle_in_paper_space_is_refused, angle_three_points_is_degrees,
    area_on_tilted_work_plane_is_projected, area_rejects_degenerate_work_plane,
    area_rejects_extreme_finite_coordinates_without_overflowing,
    area_rejects_non_finite_work_plane, area_rejects_ring_off_the_measurement_plane,
    area_rejects_skewed_work_plane, candidate, consistent_model_points_are_accepted,
    distance_2d_in_plane_matches_planar_projection, distance_2d_requires_an_explicit_plane,
    distance_3d_in_paper_space_is_refused, distance_3d_is_euclidean, engine,
    mixing_spaces_in_one_measurement_is_refused, model_space_cannot_consume_paper_points,
    non_finite_points_are_rejected, object_area_is_refused_by_the_point_engine, p,
    planar_area_requires_an_explicit_plane, plane_request,
    polyline_length_requires_an_explicit_plane, request, selection, snap_filters_by_space,
    snap_ignores_candidates_behind_the_ray_origin, snap_rejects_non_positive_world_per_px,
    snap_rejects_non_unit_ray_direction, snap_returns_original_logical_distance_and_kind, z_plane,
};
