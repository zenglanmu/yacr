//! Cached/memoized model-space bounds versus the reference algorithm.

#![allow(unused_imports, unused_macros)]
use super::*;

// ---------------------------------------------------------------------------
// Cached / memoized model-space bounds
//
// The optimized `bounds()` is compared against
// `bounds_reference_for_test()`, which re-implements the original
// `model_space` + `block_entities` algorithm, so any semantic drift fails.
// ---------------------------------------------------------------------------

mod insert_at;
mod insert_attribute_values_fold_under_the_insert_tr;
mod model_bounds_match_reference_for_translated_and;
pub(crate) use insert_at::{
    assert_bounds_match_reference, block_chain_db,
    block_entities_are_not_model_space_and_inserts_expand_in_bounds, block_with_late_member_db,
    cyclic_block_reference_does_not_loop_bounds, insert_at,
    model_bounds_are_cached_and_repeated_calls_are_identical,
    model_bounds_cache_invalidates_on_display_state_restore,
    model_bounds_cache_tracks_insert_update_and_delete,
    model_bounds_cache_tracks_visibility_switches, rotate_degrees, visibility_bounds_db,
};
pub(crate) use insert_attribute_values_fold_under_the_insert_tr::{
    an_attdef_member_is_bounded_like_text, insert_attribute_values_fold_under_the_insert_transform,
};
pub(crate) use model_bounds_match_reference_for_translated_and::{
    attribute_text, delete_only_batch_leaves_bounds_memo_invalid,
    insert_does_not_repair_an_already_stale_bounds_memo,
    insert_only_batch_extends_bounds_memo_without_recomputing,
    insert_outside_current_bounds_extends_the_memo, model_bounds_match_reference_for_cyclic_blocks,
    model_bounds_match_reference_for_deep_block_chains,
    model_bounds_match_reference_for_every_visibility_state,
    model_bounds_match_reference_for_translated_and_rotated_blocks,
    paper_space_insert_does_not_touch_bounds_memo,
    scene_identity_does_not_consult_or_repair_the_bounds_memo,
    update_only_batch_leaves_bounds_memo_invalid,
};
