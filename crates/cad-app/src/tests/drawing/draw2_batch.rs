//! The 2026-11-07 draw/modify batch contract tests.
//!
//! One section per command; every write is one transaction / one undo step and
//! every refusal is checked to leave the revision and the undo stack untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod draworder_above_refuses_a_mover_in_another_scope;
mod mline_refuses_a_degenerate_baseline_and_bad_spac;
mod p3;
pub(crate) use draworder_above_refuses_a_mover_in_another_scope::draworder_above_refuses_a_mover_in_another_scope;
pub(crate) use mline_refuses_a_degenerate_baseline_and_bad_spac::{
    cross_fixture, draworder_above_and_below_use_the_first_selected_as_reference,
    draworder_above_needs_a_reference_object,
    draworder_front_and_back_move_the_selection_as_a_block,
    draworder_front_moves_block_and_paper_rows_inside_their_own_scope, line_geometry,
    mline_refuses_a_degenerate_baseline_and_bad_spacing,
    mlstyle_lists_and_sets_bounded_session_styles,
    mpedit_closes_every_selected_polyline_and_skips_the_line, order, order_fixture,
    trex_refuses_a_single_object, trex_trims_the_selection_against_itself_in_one_undo,
};
pub(crate) use p3::{
    assert_refused_unchanged, build, ent, entity, exec,
    helix_builds_a_flat_spiral_with_the_requested_turns,
    helix_refuses_degenerate_inputs_and_the_3d_spring,
    mline_creates_two_parallel_lines_at_the_spacing, mline_miters_a_multi_segment_baseline,
    mline_reads_the_current_mlstyle_spacing_and_applies_the_offset, p3, ref_of, revision, select,
    solid_creates_a_filled_triangle_and_a_quad,
    solid_refuses_point_count_crossing_planarity_and_area, square, undo, undo_depth,
};
