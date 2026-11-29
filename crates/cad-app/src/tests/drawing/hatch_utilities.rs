//! `HATCHGENERATEBOUNDARY` and `HATCHTOBACK` contract tests (AutoCAD 2026).
//!
//! Pins the two hatch utilities end to end:
//!
//! * one closed, non-associative polyline per hatch loop, mapped through the
//!   hatch plane, on the hatch's own layer and space, with bulges preserved, in
//!   one transaction / one undo step; the source hatch is retained;
//! * every refusal (empty selection, non-hatch, non-addressable, Viewer mode)
//!   writes nothing, bumps no revision and records no undo entry;
//! * HATCHTOBACK's contiguous backward draw-order block with relative order
//!   preserved, its exact undo restoration, its no-op cases and the checked
//!   `i64` underflow refusal.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod hatch_generate_boundary_refusals_write_nothing;
mod hatch_to_back_reorders_a_mixed_selection_in_one;
mod p3;
pub(crate) use hatch_generate_boundary_refusals_write_nothing::{
    hatch, hatch_generate_boundary_is_refused_in_viewer_mode,
    hatch_generate_boundary_refusals_write_nothing,
    hatch_to_back_is_a_no_op_without_hatches_or_when_every_hatch_is_already_behind,
    hatch_to_back_reorders_a_block_definition_behind_its_own_members,
    hatch_to_back_reorders_each_space_within_its_own_draw_order_sequence,
    hatch_to_back_stages_every_hatch_below_the_lowest_non_hatch_in_relative_order, line,
};
pub(crate) use hatch_to_back_reorders_a_mixed_selection_in_one::{
    hatch_to_back_is_refused_in_viewer_mode,
    hatch_to_back_refuses_an_i64_underflow_without_writing,
    hatch_to_back_reorders_a_mixed_selection_in_one_undo_step,
};
pub(crate) use p3::{
    build, build_with_blocks, circle_ring, drawing_entity, entity, entity_count, hatch_fixture,
    hatch_generate_boundary_accepts_a_paper_layout_hatch,
    hatch_generate_boundary_drops_a_repeated_last_point_and_its_closing_bulge,
    hatch_generate_boundary_keeps_a_block_definition_hatch_refused,
    hatch_generate_boundary_writes_one_closed_polyline_per_loop_on_the_hatch_layer, hatch_geometry,
    p3, polyline, revision, ring, select, straight_ring, undo_depth,
};
