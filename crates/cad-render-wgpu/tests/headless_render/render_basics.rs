#![allow(unused_imports, unused_macros)]
use super::*;

mod msaa_four_samples_renders_and_presents_a_single;
mod paced_pages_keep_images_in_the_settled_frame;
mod translucent_batch_composites_differently_from_op;
pub(crate) use msaa_four_samples_renders_and_presents_a_single::{
    msaa_four_samples_renders_and_presents_a_single_sample_frame,
    paced_budget_is_adjustable_per_frame_without_skipping_or_duplicating,
    pick_is_invariant_under_a_tiny_active_page_budget,
    progress_floor_keeps_the_cursor_monotone_for_ceiling_fitting_batches,
    progressive_oversized_batch_is_an_explicit_error_not_empty_completion,
    progressive_pages_match_full_scene_without_raising_per_frame_budget,
};
pub(crate) use paced_pages_keep_images_in_the_settled_frame::{
    disabled_pacing_uses_the_static_default_budget, gradient_direction_changes_the_frame,
    gradient_mesh_renders_a_visible_ramp, headless_adapter_is_reported_as_software_vulkan,
    lines_render_onto_target, mesh_render_uses_triangle_pipeline,
    non_progressive_frames_report_the_un_paced_ceiling,
    paced_pages_keep_images_in_the_settled_frame, positive_world_y_renders_above_center_after_pan,
    scene_mutation_resets_pacing_knowledge,
};
pub(crate) use translucent_batch_composites_differently_from_op::{
    png_round_trips_dimensions_and_signature, readback_before_render_is_not_initialized,
    render_3d_is_not_blank, translucent_batch_composites_differently_from_opaque,
    uploaded_image_renders_its_texture_colour,
};
