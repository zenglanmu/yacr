//! HATCHPOINT (internal-point boundary discovery) contract tests.
//!
//! Pins the declared behaviour: one picked internal point selects the **smallest
//! visible closed boundary** containing it — a whole closed entity or a stitched
//! `LINE`/`ARC` edge face — nested boundaries become islands, hidden / off-plane /
//! different-elevation / other kinds are skipped (never refused), and every
//! ambiguous or empty pick is an explicit refusal with no transaction. The current
//! selection is deliberately not used.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch::{circle, entity_count, filled_area, square, the_hatch, undo_depth};
use cad_connector_acadrust::export::{
    export, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportRequest, ExportSpace,
};

// ---------------------------------------------------------------------------
// Fixtures
// ---------------------------------------------------------------------------

mod line_geometry;
mod point_app;
pub(crate) use line_geometry::{
    a_dangling_line_on_the_boundary_is_ignored,
    a_semicircle_closed_by_its_chord_is_an_exact_lens_not_sampled_chords,
    a_semicircle_edge_keeps_the_exact_tan_pi_over_four_bulge,
    a_t_junction_branch_walks_the_face_that_holds_the_seed, arc_geometry,
    edge_face_pick_refusals_and_ignores_match_the_entity_rules,
    four_lines_around_the_seed_become_one_exact_hatch_loop, line_geometry, line_rectangle,
    nested_line_rectangles_keep_the_outer_and_its_island, t_junction_rectangle,
};
pub(crate) use point_app::{
    a_candidate_at_a_different_elevation_is_ignored, a_candidate_on_a_non_upward_plane_is_ignored,
    a_full_circle_containing_the_seed_becomes_four_quarter_arcs,
    a_full_ellipse_containing_the_seed_is_one_sampled_loop, a_hidden_layer_candidate_is_ignored,
    a_non_finite_seed_is_refused_before_any_lookup, a_seed_on_a_boundary_edge_is_refused,
    assert_point_refused, full_ellipse,
    hatchpoint_captures_one_point_and_does_not_require_a_selection,
    hatchpoint_is_one_transaction_and_one_undo_step,
    hatchpoint_is_work_only_and_refused_in_viewer_mode,
    nested_closed_polylines_choose_the_smallest_boundary_and_keep_islands,
    open_polylines_and_ellipse_arcs_are_ignored_not_refused, point_app, run_point,
    the_hatch_records_the_projected_seed_and_exports_group_98,
    two_equal_area_containing_boundaries_are_refused_as_ambiguous,
};
