//! Contract tests for the atomic block-table write core (`drawing::block_edit`).
//!
//! A `BLOCK`-shaped edit is one transaction: create the definition row, move the
//! selected entities into `SpaceId::Block(new)` with their geometry translated
//! by `T(-base)`, and insert one model-space reference carrying `T(base)`.
//! Everything below pins the all-or-nothing contract, the allocator rules and
//! the member-list invariant.

#![allow(unused_imports, unused_macros)]
use std::collections::BTreeSet;

use super::*;

mod a_combined_block_batch_is_still_validated_when_e;
mod block_db;
pub(crate) use a_combined_block_batch_is_still_validated_when_e::{
    a_combined_block_batch_is_still_validated_when_entities_are_staged,
    a_staged_block_is_a_valid_reference_target_only_inside_the_batch, assert_close,
    block_delete_is_refused_while_referenced_and_cleans_up_once_free,
    block_patch_records_the_before_and_after_rows,
    converting_to_a_block_and_back_preserves_bounds_and_membership,
    the_block_allocator_is_monotonic_across_deletes_and_replays,
};
pub(crate) use block_db::{
    a_refused_combined_batch_changes_nothing,
    an_entity_only_batch_inserts_updates_and_deletes_in_one_revision,
    an_invalid_entity_only_batch_rolls_back_without_revision_or_allocator_moves,
    assert_refused_unchanged,
    atomic_create_moves_members_and_inserts_the_reference_in_one_revision, block_db, create,
    moved_into, reference_entity, row,
};
