//! `LIST`, `STATUS` and `FS` contract tests (read-only inquiry commands).
//!
//! Pinned here: LIST's per-entity report (including space and display
//! properties), STATUS's fixture counts and honest `not tracked` lines, FS's
//! direct-touch union, the Viewer-mode admission of all three, and the fact that
//! none of them writes the database, bumps a revision or records undo.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::selection::model_ref;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, LayerAttributes, Layout,
    LineType, LinetypePattern, Style,
};

mod entity;
mod list_reports_paper_and_block_space_with_every_mo;
mod status_reports_fixture_counts_and_honest_not_tra;
pub(crate) use entity::{
    app_from_builder, command, diagnostic, entity, line, list_fixture,
    list_includes_canonical_non_bylayer_display_properties,
    list_reports_every_selected_object_with_space_and_revision, point,
};
pub(crate) use list_reports_paper_and_block_space_with_every_mo::{
    list_is_allowed_in_viewer_mode, list_refuses_an_empty_selection,
    list_reports_paper_and_block_space_with_every_modelled_display_property, status_fixture,
};
pub(crate) use status_reports_fixture_counts_and_honest_not_tra::{
    fs_adds_only_directly_touching_visible_entities, fs_fixture,
    fs_is_a_union_that_retains_the_seed, fs_is_allowed_in_viewer_mode,
    fs_refuses_empty_and_multi_object_selections,
    fs_with_nothing_touching_reports_fs_none_and_leaves_the_selection_unchanged,
    status_is_allowed_in_viewer_mode, status_reports_empty_bounds_for_an_empty_drawing,
    status_reports_fixture_counts_and_honest_not_tracked_lines,
    status_reports_the_current_space_tracked_modes_and_session_counts,
    status_resolves_a_paper_space_current_space_through_the_layout_table,
};
