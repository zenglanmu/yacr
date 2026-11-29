#![allow(unused_imports, unused_macros)]
use super::*;

mod byte_category_wins_when_bytes_and_vertices_cross;
mod hidden_text_glyphs_charge_no_work_and_do_not_sto;
mod rng;
pub(crate) use byte_category_wins_when_bytes_and_vertices_cross::{
    accepted_with_work_sequence_and_pacing_trajectory_are_identical,
    both_planners_share_the_failing_batch_bytes_usage_contract,
    byte_category_wins_when_bytes_and_vertices_cross_together, encode_reference_emits,
    encode_skip_is_superset_safe_and_preserves_counters,
    fully_culled_batch_with_legacy_quads_is_still_processed, glyph_batch,
    skipped_uniform_slots_leave_surviving_bytes_bit_identical,
};
pub(crate) use hidden_text_glyphs_charge_no_work_and_do_not_sto::{
    encode_mask_excludes_hidden_glyphs_without_any_chunk_cull,
    hidden_text_glyphs_charge_no_work_and_do_not_stop_a_page,
    segmented_planner_matches_the_reference_with_hidden_text_glyphs,
};
pub(crate) use rng::{
    arc_run, assert_same_plan, expected_unified_bytes, fallback_path_matches_the_reference,
    fully_culled_batches_are_accepted_and_line_quad_batches_stay_active, gpu_batch, instance_run,
    mesh_run, progressive_cursor_advances_monotonically_to_completion, random_batch,
    segmented_page_planner_matches_the_linear_reference, Rng,
};
