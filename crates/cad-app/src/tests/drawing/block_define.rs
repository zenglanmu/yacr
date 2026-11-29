//! `BLOCK` define-command contract tests.
//!
//! Pins the block-space convention (members keep their geometry bit-for-bit and
//! only change `space`), the reference's identity `T(base) · T(−base)`
//! composition, the one-transaction / one-undo shape (definition + member
//! changes + reference), the undo/redo round trip, and every named refusal.

#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::{BlockDefinition, DrawingDatabaseBuilder, Layer, LayerAttributes, Layout};

mod block_define_allows_a_nested_insert_member_untou;
mod builder;
pub(crate) use block_define_allows_a_nested_insert_member_untou::{
    block_define_allows_a_nested_insert_member_untouched, block_define_is_work_only,
    block_define_refuses_an_exact_or_case_insensitive_duplicate_name,
    block_define_refuses_invalid_input_without_writing,
    block_define_refuses_locked_member_and_locked_active_layers,
    block_define_refuses_paper_space_and_block_members,
};
pub(crate) use builder::{
    assert_refused, block_define_history_record_is_one_block_patch_plus_entity_patches,
    block_define_keeps_member_geometry_and_stores_the_picked_base,
    block_define_undo_and_redo_apply_all_patches_atomically, builder, define, drawing, entity,
    finish, line_entity, two_line_fixture, undo_depth,
};
