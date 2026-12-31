//! BLOCKS + INSERT emission and the `XCLIP` clip chain.
//!
//! The v1 exporter exploded every block reference into its members, so a SAVE
//! lost the block's identity, name and base point and could not carry an XCLIP
//! at all. These tests pin the replacement contract: real `BLOCK_RECORD`s, real
//! `INSERT` records naming them, the clip object chain, and a declared reason for
//! every reference that genuinely cannot be one record.
//!
//! Writer + our own reader agreement is **internal consistency**, not a
//! third-party compatibility claim.

#![allow(unused_imports, unused_macros)]
use acadrust::entities::Insert as DxfInsert;

use super::*;

// ---------------------------------------------------------------------------
// helpers
// ---------------------------------------------------------------------------

mod a_mirrored_reference_still_explodes_with_its_dec;
mod a_non_uniform_reference_is_written_as_one_insert;
mod entity;
pub(crate) use a_mirrored_reference_still_explodes_with_its_dec::{
    a_clip_on_an_exploded_reference_is_reported_with_the_explosion_reason,
    a_definition_without_a_table_name_still_explodes_with_its_reason,
    a_mirrored_reference_still_explodes_with_its_declared_reason,
    a_real_fixture_keeps_its_block_instances_across_a_save,
    a_rotated_clipped_reference_round_trips_its_block_local_boundary,
    an_inverted_clip_round_trips_through_a_binary_dwg,
    an_inverted_polygon_clip_round_trips_through_a_binary_dwg,
    an_inverted_clip_round_trips_through_the_roundtrip_record, clipped_database,
    clipped_database_with_scale, fixture_bytes, model_clip,
};
pub(crate) use a_non_uniform_reference_is_written_as_one_insert::{
    a_named_block_that_contains_itself_does_not_write_a_recursive_definition,
    a_named_dynamic_block_writes_only_the_active_state_and_declares_it,
    a_non_uniform_reference_is_written_as_one_insert_not_exploded,
};
pub(crate) use entity::{
    a_named_block_with_two_references_exports_blocks_and_inserts,
    a_nested_block_reference_round_trips_as_a_nested_insert, assert_transform_close,
    assert_vertices_close, base_builder, block_entities, block_record_count, count_records, entity,
    mirror_at, model_insert_geometries, model_inserts, placement, read_document,
};
