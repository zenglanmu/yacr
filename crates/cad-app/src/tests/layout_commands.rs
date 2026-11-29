//! Contract tests for the 2026-11-07 layout / viewport batch.
//!
//! The read commands (`LAYOUT LIST`, `LAYOUT SET`, `VPMAX`, `VPMIN`) and the
//! promoted **writes** (`LAYOUT NEW|RENAME|DELETE`, `LAYOUTMERGE`, `VPORTS`,
//! `VPCLIP RECT`, `VPSCALE`) are exercised end to end. `LAYOUTWIZARD` (its
//! create, authored page setup and bounded viewport arrangement) lives in the
//! sibling `layout_wizard` module, split out so this file stays inside the
//! 1000-line code gate.
//! Every write is one revision, one `ChangeSet` and one undo step; the round
//! trips assert undo/redo and the status projection. `LAYVPI` freezes real
//! per-viewport layer overrides; the global layer table is never written.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{DrawingDatabaseBuilder, Layer, Layout, PaperViewport, Scale};

mod doc;
mod layout_delete_of_the_active_layout_falls_back_an;
mod vpmax_and_vpmin_round_trip_session_state_only;
pub(crate) use doc::{
    codes, command, drawing, fixture, fixture_with_entities,
    layout_delete_removes_row_and_plot_settings_in_one_undo_step,
    layout_list_reads_the_layout_table_without_writing, layout_names,
    layout_new_creates_one_undo_step_and_round_trips,
    layout_new_refuses_duplicates_and_illegal_names, layout_payload,
    layout_rename_keeps_the_plot_settings_key_and_round_trips,
    layout_rename_refuses_unknown_and_duplicate_names,
    layout_set_switches_space_and_refuses_an_unknown_name, paper_entity, plot_settings, point,
    redo, redo_available, refusal, revision, standard_fixture, switch_to, undo, undo_available,
    viewport, DOC,
};
pub(crate) use layout_delete_of_the_active_layout_falls_back_an::{
    layout_delete_of_the_active_layout_falls_back_and_clears_the_maximized_marker,
    layout_delete_refuses_unknown_and_the_last_layout,
    layoutmerge_moves_entities_and_deletes_the_source_in_one_undo_step,
    layoutmerge_refuses_missing_names_and_the_same_layout,
    vpclip_reclips_the_first_viewport_and_undo_restores_it,
    vpclip_refuses_degenerate_rectangles_and_a_layout_without_viewports,
    vports_creates_the_grid_and_undo_restores_the_previous_viewports,
    vports_refuses_model_space_and_invalid_grids, vpscale_refuses_a_layout_without_viewports,
    vpscale_refuses_invalid_scales_before_writing,
    vpscale_sets_the_stored_diagonal_and_preserves_the_model_anchor,
};
pub(crate) use vpmax_and_vpmin_round_trip_session_state_only::vpmax_and_vpmin_round_trip_session_state_only;
