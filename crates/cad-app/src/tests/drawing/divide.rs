//! `DIVIDE` edit-command contract tests.
//!
//! Pins the equal-arc-length point placement for LINE/ARC/CIRCLE and straight
//! LWPOLYLINE, the source-retained / marks-inserted transaction shape (one
//! transaction / one undo step, on the active layer) and every named refusal
//! (nothing written, no revision bump, no undo entry).

#![allow(unused_imports, unused_macros)]
use super::explode::part;
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer};

// The elliptical-arc (partial ELLIPSE) division contract lives in its own file
// (code-size limit); it is a private helper module of the DIVIDE tests.
mod a_bulged_polyline_is_divided_by_its_exact_arc_le;
mod build_with_block;
#[path = "divide_ellipse.rs"]
mod ellipse;
mod tau;
pub(crate) use a_bulged_polyline_is_divided_by_its_exact_arc_le::{
    a_bulged_polyline_is_divided_by_its_exact_arc_length,
    a_curved_spline_is_accepted_and_places_points_on_the_curve,
    a_degenerate_polyline_is_refused_by_name,
    a_full_ellipse_divides_into_equal_arc_length_quadrants,
    a_linear_spline_is_divided_by_arc_length_not_by_raw_parameter,
    a_missing_target_is_refused_by_name, a_non_planar_bulged_polyline_is_refused_by_name,
    a_sub_element_reference_is_not_addressable,
    an_out_of_range_segment_count_is_refused_defensively,
    divide_is_one_undo_step_and_undo_removes_the_marks, divide_needs_exactly_one_selected_curve,
    the_block_align_option_rotates_each_block_to_the_curve_tangent, viewer_mode_refuses_divide,
};
pub(crate) use build_with_block::{
    build_with_block, the_block_option_inserts_one_independent_insert_per_division_point,
    the_block_option_refuses_an_invalid_or_unknown_name_without_writing,
};
pub(crate) use tau::{
    a_closed_polyline_that_repeats_its_first_vertex_is_not_closed_twice, app_with, arc_geometry,
    assert_invalid, assert_unsupported, build,
    circle_divide_into_four_places_the_start_parameter_and_each_quadrant, circle_geometry,
    curve_entity, divide, divide_places_the_marks_on_the_active_layer, entity, entity_count,
    line_divide_into_three_places_two_interior_points_at_one_and_two_thirds, line_geometry, near,
    near_point, open_arc_divide_places_interior_points_only, point_entities, point_positions,
    polyline_geometry, set_segments,
    straight_polylines_divide_by_cumulative_arc_length_open_and_closed, undo_depth,
    viewer_app_with, TAU,
};
