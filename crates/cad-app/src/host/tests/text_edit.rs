//! TEXTEDIT host-path contracts (ADR 0020 amendment options A + B).
//!
//! The interactive path resolves the entity pick **at capture time**, fills the
//! UI prefill with the current string and re-validates the entity at apply time;
//! the panel path resolves the **current single selection** itself (no id on the
//! wire). Both end in the same `TextEdit` command: one `update_entity`, one
//! transaction / one undo step.

#![allow(unused_imports, unused_macros)]
use super::*;

mod single_ref;
mod text_fixture;
pub(crate) use single_ref::{
    both_entry_paths_apply_the_same_newline_policy, mixed_text_fixture,
    selected_text_edit_derives_the_payload_from_the_real_selection, single_ref, stored_string,
};
pub(crate) use text_fixture::{
    entity, fixture_with, leader_geometry, line_ref, mtext_geometry, on_the_line, on_the_text,
    panel_edit_targets_the_current_selection_and_refuses_by_name, stored_line_spacing, stored_text,
    text_fixture, text_ref, textedit_pick_prefills_and_commit_changes_only_the_string,
    textedit_refuses_a_non_text_pick_without_consuming_the_step,
    textedit_refuses_a_target_deleted_between_pick_and_text,
    the_status_selection_block_carries_the_round_trippable_text,
};
