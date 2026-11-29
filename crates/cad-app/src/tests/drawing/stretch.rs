//! STRETCH edit-command contract tests (ADR 0016 decision E).
//!
//! Pins the crossing-window enclosure classification, the per-vertex stretch
//! (including the UNVERIFIED bulge-preservation rule), the move-only kinds, the
//! whole-command TEXT refusal, the explicit refusal set, and the
//! one-transaction/one-undo-step shape.

#![allow(unused_imports, unused_macros)]
use super::*;

mod build;
mod stretch_circle_moves_only_when_its_centre_is_enc;
pub(crate) use build::{
    arc_of, build, circle_of, ent_in, entity_count, geometry_of, has_code, insert_transform, line,
    line_of, near, polyline_of, stretch,
    stretch_bulge_polyline_conservative_bounds_rule_pins_partial_and_full,
    stretch_fully_enclosed_line_equals_move_result,
    stretch_moves_a_bulge_polyline_vertex_and_preserves_the_bulge_value,
    stretch_moves_exactly_the_polyline_vertices_inside_the_window,
    stretch_moves_only_the_line_endpoint_inside_the_window,
    stretch_window_crossing_a_segment_with_no_endpoint_inside_changes_nothing_with_diagnostic,
    undo_depth, window,
};
pub(crate) use stretch_circle_moves_only_when_its_centre_is_enc::{
    insert_app, linear_dimension_geometry, stretch_circle_moves_only_when_its_centre_is_enclosed,
    stretch_fully_enclosed_arc_is_moved_whole, stretch_fully_enclosed_insert_is_moved_whole,
    stretch_is_one_transaction_one_undo_step_and_undo_restores_exactly,
    stretch_moves_only_the_dimension_definition_points_inside_the_window,
    stretch_refuses_non_finite_degenerate_and_zero_displacement_inputs_without_change,
    stretch_text_moves_only_when_its_insertion_point_is_enclosed,
};
