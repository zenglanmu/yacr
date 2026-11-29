#![allow(unused_imports, unused_macros)]
use super::*;

mod frame_png_is_written_and_valid;
mod staged_upload_failure_preserves_active_scene_and;
pub(crate) use frame_png_is_written_and_valid::{
    batches_with_different_colors_render_different_frames, dashed_line_renders_a_visible_gap,
    frame_png_is_written_and_valid, lineweight_is_reported_not_drawn,
    resolved_layer_color_reaches_the_uniform,
};
pub(crate) use staged_upload_failure_preserves_active_scene_and::{
    device_loss_is_classified_after_note, frame_budget_over_budget_is_reported_not_silent,
    frame_byte_budget_is_reported_not_silent, large_coordinate_batch_keeps_precision,
    same_scene_is_deterministic, staged_upload_failure_preserves_active_scene_and_overlay_prefix,
    texture_revision_changes_only_when_attachment_is_replaced,
    transparent_batch_composites_over_opaque, uniform_arena_places_batches_across_shared_buffers,
};
