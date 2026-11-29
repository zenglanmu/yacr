//! The 2026-11-07 extras batch contract tests: `SKETCH`, `TRACE`, `MOCORO`,
//! `MSTRETCH`, `-PAN`, `VIEWRES`, `VSCURRENT`, `REGEN3` and `LINETYPE`.
//!
//! All are contract-level: they pin the one-transaction/one-undo discipline,
//! the declared geometry shape (LWPOLYLINE, never SKETCH/TRACE entity types),
//! the view-only discipline, and every named refusal.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::{DbEntity, DbObject, LinetypePattern};

mod execute;
mod linetype_delete_refuses_an_in_use_row_and_undo_r;
mod viewres_is_a_session_percentage_with_named_range;
pub(crate) use execute::{
    app_with, drawing, ent, entity_count, execute, mocoro_modes_apply_the_existing_transform_paths,
    mstretch_applies_the_planner_across_multiple_windows_in_one_undo_step,
    mstretch_refuses_a_degenerate_window_and_a_zero_displacement_without_writing, one_geometry,
    reference, sketch_commits_one_open_polyline_and_one_undo_step,
    trace_commits_a_closed_four_vertex_band_and_one_undo_step, typed_pan_is_view_only,
};
pub(crate) use linetype_delete_refuses_an_in_use_row_and_undo_r::{
    linetype_delete_refuses_an_in_use_row_and_undo_restores_a_freed_one,
    linetype_table_writes_are_refused_in_viewer_mode_and_leave_no_history,
};
pub(crate) use viewres_is_a_session_percentage_with_named_range::{
    linetype_create_refuses_a_bad_pattern_and_the_default_name,
    linetype_create_refuses_a_description_the_row_cannot_store,
    linetype_create_refuses_a_duplicate_name_and_writes_nothing,
    linetype_create_writes_the_typed_pattern_in_one_undo_step,
    linetype_lists_and_sets_the_selection_then_refuses_unknown_names, linetype_rows,
    linetype_set_re_authorizes_work_mode_even_though_list_is_viewer_legal, revision, undo_depth,
    viewres_is_a_session_percentage_with_named_range_refusals,
    wipeoutframe_command_writes_the_same_session_token_as_the_frames_option,
    wipeoutframe_is_viewer_legal, wipeoutframe_reads_the_same_token_through_setvar,
};
