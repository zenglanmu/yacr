//! The layer-panel read projection and the three layer mutations.
//!
//! These contracts exercise the **real** session funnel (`CadSession::layers` /
//! `set_layer_visibility` / `restore_layers` / `set_active_layer` →
//! `ToggleLayer` / `RestoreLayers` / `SetActiveLayer`) against the demo drawing,
//! so the projected rows are evidence that the panel reads the drawing's own
//! layer table plus the session override set — never a second visibility state
//! machine and never a database write.

#![allow(unused_imports, unused_macros)]
use super::super::*;
use super::test_support::*;

mod fresh_session;
mod layer_origin_flags;
mod layerp_restores_the_previous_layer_state_in_a_vi;
pub(crate) use fresh_session::{
    a_case_insensitive_name_resolves_to_the_drawing_layer,
    a_drained_layer_write_is_applied_through_the_session,
    a_layer_attribute_write_reads_back_through_the_projection,
    a_layer_property_key_is_checked_statically_before_the_queue,
    a_refused_layer_attribute_write_changes_no_row_and_no_revision,
    an_unknown_layer_name_is_refused_without_any_state_change,
    every_row_carries_the_stored_attributes_in_the_write_grammar, fresh_session,
    hiding_a_layer_by_name_is_a_temporary_override_only,
    layers_project_the_drawing_rows_with_exactly_one_current,
    no_document_projects_an_empty_answer_and_refuses_the_mutations,
    off_and_frozen_hide_the_layer_through_the_projection, restore_layers_drops_every_override, row,
    set_active_layer_moves_current, the_layer_write_admission_applies_gates_before_the_queue,
};
pub(crate) use layerp_restores_the_previous_layer_state_in_a_vi::{
    can_undo, create_layer_adds_a_row_in_one_revision_bump_and_one_undo_entry,
    create_layer_refuses_a_duplicate_and_an_illegal_name,
    delete_layer_in_use_is_refused_without_changing_the_projection,
    delete_of_the_default_layer_is_refused, deleting_the_active_layer_makes_zero_current_again,
    layerp_and_restore_layers_are_different_commands,
    layerp_restores_the_previous_layer_state_in_a_viewer_session,
    rename_layer_resolves_under_the_new_name_and_not_the_old_one, revision,
    the_structural_layer_writes_apply_through_the_same_queue,
    the_structural_layer_writes_are_refused_without_a_document, undo_depth,
};
