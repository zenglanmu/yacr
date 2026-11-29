#![allow(unused_imports, unused_macros)]
use super::*;

mod instanced_lines_match_legacy_pixels;
mod overlapping_distinct_color_runs_preserve_tie_ord;
pub(crate) use instanced_lines_match_legacy_pixels::{
    camera_move_does_not_reupload_instance_streams,
    instanced_deep_zoom_on_a_large_drawing_stays_within_the_precision_bound,
    instanced_lines_keep_precision_at_large_coordinates, instanced_lines_match_legacy_pixels,
    instanced_upload_charges_exact_stream_bytes, many_line_batches_collapse_and_match_legacy,
    mixed_scene_instanced_and_legacy_matches_legacy_pixels,
    multi_vertex_line_batch_matches_legacy_pixels, odd_line_batch_counts_its_trailing_vertex,
    toggling_instancing_without_reupload_still_renders,
};
pub(crate) use overlapping_distinct_color_runs_preserve_tie_ord::{
    a_batch_beyond_the_stream_cap_splits_without_loss,
    incremental_commit_and_gc_renumber_converted_batches,
    instanced_lines_match_legacy_in_perspective, merged_meshes_match_legacy_pixels,
    non_monotonic_draw_order_does_not_merge_runs_across_the_gap,
    overlapping_distinct_color_runs_preserve_tie_order,
};
