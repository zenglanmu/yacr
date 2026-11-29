//! Session display modes that change the **derived** primitives: `FILL`,
//! `QTEXT` and `VIEWRES`.
//!
//! These are scene/batch-level contracts, not pixel or GPU evidence: every
//! assertion reads the fragments a provider builds (which primitive, how many
//! points, which boundary), so a mode that only stored a token would fail here.

#![allow(unused_imports, unused_macros)]
use super::*;

mod display_context;
mod viewres_caps_chord_tessellation_and_not_the_anal;
pub(crate) use display_context::{
    all_line_points, display_context, fill_off_draws_a_2d_solid_as_its_boundary_edges,
    fill_off_draws_a_hatch_as_its_boundary_loops_only,
    fill_off_draws_a_wide_polyline_as_its_stroke_outline, fill_off_keeps_a_non_solid_mesh_filled,
    mesh_count, osifont_context, primitives, qtext_replaces_glyphs_with_one_placeholder_rectangle,
    qtext_without_shaping_reports_the_missing_extent_and_draws_nothing_new, solid_hatch,
    text_entity,
};
pub(crate) use viewres_caps_chord_tessellation_and_not_the_anal::{
    fill_off_plots_a_hatch_as_an_unfilled_outline,
    viewres_caps_chord_tessellation_and_not_the_analytic_conics,
    viewres_floor_keeps_a_closed_curve_drawable,
};
