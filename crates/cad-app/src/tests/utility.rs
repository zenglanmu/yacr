//! The 2026-11-07 utility/named-object batch contracts: `PURGE`, `RENAME`,
//! `SETVAR` (report half), `TIME`, `DBLIST`, `TREESTAT`, `MREDO`, `MULTIPLE`.
//!
//! The write half of `SETVAR` is a typed command-line path and is pinned in
//! `cad-ui-core`; here the report path and the closed-set refusal are checked.
//! Every read-only command is also checked to leave the revision and undo history
//! untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer};

mod dyn_input_sysvar;
mod entity;
mod hpassoc_sysvar;
mod hpgap_tol_sysvar;
mod layer_settings_sysvar;
mod mredo_applies_each_requested_step_and_refuses_an;
mod pickadd_sysvar;
mod purge_more;
mod rename_of_an_unknown_name_is_a_named_refusal;
mod selection_cycling_sysvar;
mod vplayer_overrides_sysvar;
mod zoomwheel_sysvar;
pub(crate) use entity::{
    app_with_purge_fixture, codes, entity, entity_count, execute, layer_names,
    named_purge_block_removes_unused_refuses_used_and_undoes_in_one_step,
    named_purge_does_not_clear_or_add_layer_undo_history,
    named_purge_layer_refuses_unknown_in_use_and_default_layers,
    named_purge_layer_removes_only_the_named_unused_layer,
    named_purge_style_and_linetype_refuse_in_use_defaults_and_unknowns,
    named_purge_with_no_names_is_an_invalid_payload, purge_layer_narrows_to_the_layer_kind,
    purge_of_a_named_kind_touches_only_that_table,
    purge_removes_only_unused_layers_and_refuses_referenced_ones,
    purge_removes_unused_block_style_and_linetype_rows_in_one_undo_step, purge_table_fixture,
    rename_layer_succeeds_and_refuses_duplicate_unknown_and_illegal_names, revision, undo_depth,
};
pub(crate) use mredo_applies_each_requested_step_and_refuses_an::{
    mredo_applies_each_requested_step_and_refuses_an_empty_stack,
    multiple_arms_the_session_flag_and_names_the_repeat_loop,
    multiple_refuses_a_non_capture_command_without_arming,
    multiple_repeat_guard_is_bounded_and_clears_the_arm,
};
pub(crate) use purge_more::{
    bare_purge_cleans_all_new_categories_and_material_has_its_own_undo_step,
    named_purge_removes_only_the_named_unused_material_with_undo,
    named_purge_removes_unused_dim_and_mleader_styles_with_one_undo_step,
    purge_refuses_the_current_dimension_and_multileader_styles,
};
pub(crate) use rename_of_an_unknown_name_is_a_named_refusal::{
    dblist_lists_block_definition_members_as_their_own_rows,
    dblist_lists_top_level_entities_without_writing, rename_of_an_unknown_name_is_a_named_refusal,
    setvar_names_the_modelled_variables_a_fresh_drawing_cannot_value,
    setvar_reports_cvport_only_inside_a_paper_layout_with_a_viewport,
    setvar_reports_the_closed_set_and_refuses_unknown_or_missing_names,
    setvar_reports_the_header_values_base_and_limits_stored,
    time_reports_the_document_and_clock_without_writing,
    treestat_reports_not_tracked_without_a_fake_count,
};
