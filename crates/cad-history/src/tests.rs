//! Unit tests.

#![allow(unused_imports, unused_macros)]
use super::*;

mod approx_bytes_counts_block_rows_members_and_metad;
mod entity;
mod recorded_bim_patch_round_trips_through_the_histo;
pub(crate) use approx_bytes_counts_block_rows_members_and_metad::{
    a_linetype_only_step_is_one_undo_step, an_empty_record_needs_a_linetype_row_to_be_a_step,
    approx_bytes_counts_block_rows_members_and_metadata, bim_element, bim_only_record, bim_patch,
    duplicate_layer_ids_are_rejected, duplicate_layout_ids_are_rejected,
    layer_only_record_is_accepted_and_round_trips,
    layer_patch_without_a_before_or_after_state_is_rejected, layer_row,
    layout_only_record_is_accepted_and_round_trips,
    layout_patch_without_a_before_or_after_state_is_rejected, layout_table_row, linetype_row,
    malformed_linetype_steps_are_refused,
    merge_key_with_layer_patches_is_refused_without_touching_history,
    merge_key_with_layout_patches_is_refused_without_touching_history,
};
pub(crate) use entity::{
    accounting_survives_undo_redo_and_cancel, block_only_record_is_accepted_and_round_trips,
    block_patch, block_patch_without_a_before_or_after_state_is_rejected, block_row,
    budget_evicts_oldest, cancelled_undo_restores_the_step, clear_discards_everything,
    coalesced_creation_and_deletion_remove_the_entry,
    create_then_undo_moves_to_redo_and_redo_restores, drawing_record,
    duplicate_block_ids_are_rejected, empty_record_is_rejected, entity,
    malformed_drawing_records_are_rejected_atomically, merge_key_coalesces_records,
    merge_key_with_block_patches_is_refused_without_touching_history,
    merged_record_enforces_budget, pending_drawing_rejects_reentrant_history_mutations,
    record_size_is_independent_of_identifier_value,
};
pub(crate) use recorded_bim_patch_round_trips_through_the_histo::{
    a_large_bim_patch_counts_towards_the_history_budget,
    a_step_with_bim_patches_and_other_batches_is_refused,
    recorded_bim_patch_round_trips_through_the_history_step,
};
