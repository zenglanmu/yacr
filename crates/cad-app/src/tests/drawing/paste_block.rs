//! `PASTEBLOCK` contract tests.
//!
//! Pins the declared shape: the clipboard becomes one **auto-named** block
//! definition plus one model-space reference, member geometry stays bit-for-bit,
//! the reference translates by `T(insertion) · T(−clipboard base)`, the whole
//! thing is one transaction / one undo step, and every refusal leaves the
//! drawing, the block table, the history and the clipboard untouched.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{BlockDefinition, DrawingDatabaseBuilder, Layer};
use cad_domain::BlockId;

mod builder;
mod pasteblock_refuses_bad_input_without_writing;
pub(crate) use builder::{
    assert_refused, builder, copybase, copyclip, drawing, entity, finish, line_entity, paste_block,
    pasteblock_creates_one_auto_named_block_and_reference,
    pasteblock_translates_from_the_copybase_base_point, pasteblock_undo_and_redo_are_one_step,
    two_line_fixture, undo_depth,
};
pub(crate) use pasteblock_refuses_bad_input_without_writing::{
    pasteblock_allows_a_nested_insert_entry,
    pasteblock_history_record_is_one_block_patch_plus_entity_patches,
    pasteblock_is_refused_in_viewer_mode, pasteblock_names_are_incremented_and_addressable,
    pasteblock_refuses_bad_input_without_writing,
    pasteblock_restores_member_display_and_reference_draw_order,
};
