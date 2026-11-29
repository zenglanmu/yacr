#![allow(unused_imports, unused_macros)]
use super::*;

// ---------------------------------------------------------------------------
// 1. Real buffer identity across admitted suffix commits
// ---------------------------------------------------------------------------

mod device_reinit_rejects_a_stale_upload_and_rebuild;
mod retained_base_geometry_is_the_same_wgpu_buffers;
mod run_free_suffix_commits_skip_gc_and_the_pulled_r;
pub(crate) use device_reinit_rejects_a_stale_upload_and_rebuild::device_reinit_rejects_a_stale_upload_and_rebuilds_on_the_new_generation;
pub(crate) use retained_base_geometry_is_the_same_wgpu_buffers::{
    clear_batches_forces_the_next_commit_to_be_a_full_warmup,
    retained_base_geometry_is_the_same_wgpu_buffers_across_repeated_suffix_commits,
};
pub(crate) use run_free_suffix_commits_skip_gc_and_the_pulled_r::run_free_suffix_commits_skip_gc_and_the_pulled_rebuild;
