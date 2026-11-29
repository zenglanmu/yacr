//! JOIN edit-command contract tests.
//!
//! Pins the source-object modes (LINEs with gaps, concentric ARCs with gaps and
//! `Close` → CIRCLE, same-frame ELLIPSE arcs, contiguous LINE/ARC/POLYLINE →
//! POLYLINE, contiguous SPLINEs → SPLINE), the `JOIN MULTIPLE` classification
//! (including the MULTIPLE-only LINE + ARC mix), the fresh-id/one-transaction/
//! one-undo-step shape (an UNDO restores every source), the explicit refusal set
//! (nothing written, no revision bump, no undo entry) and the locked-layer
//! chokepoint.

#![allow(unused_imports, unused_macros)]
use super::explode::part;
use super::*;
use crate::command_payload::{JoinMode, JoinOptions};
use cad_db::{DrawingDatabaseBuilder, Layer, LayerAttributes};
use cad_geometry::clamped_uniform_knots;

#[path = "join_extended.rs"]
mod extended;

// The `JOIN CLOSE` closed-spline contracts live in their own file (code-size
// limit); a private helper module of these tests.
mod a_single_entity_is_refused_by_name;
#[path = "join_close.rs"]
mod close;
mod line_geometry;
pub(crate) use a_single_entity_is_refused_by_name::{
    a_gap_between_collinear_lines_is_allowed_and_the_span_is_the_union,
    a_kind_outside_the_join_source_model_is_unsupported, a_layer_mismatch_is_refused,
    a_locked_layer_is_refused_by_the_database_chokepoint,
    a_parallel_but_offset_line_is_not_collinear, a_payload_is_refused_rather_than_ignored,
    a_single_entity_is_refused_by_name, a_space_mismatch_is_refused,
    a_summed_sweep_beyond_one_turn_is_refused_not_wrapped, an_empty_selection_is_refused_by_name,
    arcs_with_a_different_radius_are_not_contiguous, mixed_line_and_arc_picks_are_refused,
    viewer_mode_refuses_join,
};
pub(crate) use line_geometry::{
    app_with, app_with_locked_layer, app_with_paper_layout, arc_entity, arc_geometry,
    assert_refusal_changes_nothing, build, clockwise_arcs_merge_with_a_negative_summed_sweep,
    collinear_lines_at_a_non_zero_elevation_keep_their_elevation, ellipse_geometry, entity_count,
    join, join_with, line_entity, line_geometry, model_geometry, near, one_geometry,
    overlapping_and_reversed_lines_still_merge_into_one_span, polyline_geometry, select,
    spline_geometry, three_collinear_lines, three_collinear_lines_merge_into_one_with_a_fresh_id,
    two_contiguous_arcs_merge_with_the_summed_sweep, undo_depth,
    undo_restores_every_source_and_removes_the_weld,
};
