//! Pure contracts for the retained pulled-prefix checkpoint + boundary-aware
//! segmentation (no GPU required).

#![allow(unused_imports, unused_macros)]
use super::*;

mod mk_checkpoint;
mod run_free_suffix_skips_the_pulled_rebuild_only_wh;
pub(crate) use mk_checkpoint::{
    boundary_chunk_ranges_isolate_the_base_prefix, boundary_ranges_isolate_the_base_prefix,
    checkpoint_admission_rejects_every_failure_mode,
    checkpoint_admission_requires_segments_only_for_classes_with_resources,
    commit_base_change_discriminator_counts_partial_keeps_as_base_changes, facts,
    incoming_resources_must_be_disjoint_from_the_retained_prefix,
    invalidation_clears_the_checkpoint_and_bumps_the_epoch, mk_checkpoint,
    ownership_proof_rejects_a_suffix_sharing_a_retained_resource,
    plan_is_full_without_a_checkpoint_and_establishes_only_with_a_prefix,
    prefix_identity_count_accepts_only_identity_subsequences,
    prefix_outcome_never_counts_a_failed_reuse,
    reuse_completion_requires_every_owned_class_to_have_completed,
    run_free_suffix_predicate_matches_every_commit_shape,
};
pub(crate) use run_free_suffix_skips_the_pulled_rebuild_only_wh::run_free_suffix_skips_the_pulled_rebuild_only_when_coherent;
