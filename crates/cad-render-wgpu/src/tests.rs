//! Unit tests.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::renderer_impl::light_with_background_flag;

mod a_four_vertex_convex_clip_keeps_the_fan_bytes;
mod flushing_upload_writes_without_a_device_is_a_noo;
mod sdf_conic_field_is_unit_gradient_and_triangle_in;
pub(crate) use a_four_vertex_convex_clip_keeps_the_fan_bytes::{
    a_four_vertex_convex_clip_keeps_the_fan_bytes,
    background_lightness_rejects_non_finite_channels,
    background_lightness_rule_is_linear_luminance_strictly_above_half,
    cad_clear_color_is_pure_black_opaque, slot_location_picks_page_and_offset_across_buffers,
    the_frame_input_carries_the_clear_colour_the_renderer_uses,
    the_id_target_probe_prefers_r32uint_when_the_spec_guarantees_it_renderable,
    the_light_uniform_gets_the_background_flag_without_moving_rgb,
    the_uniform_struct_carries_the_light_without_moving_the_slot_stride,
    uniform_page_stays_within_the_default_binding_limit,
    uniform_slot_size_follows_the_offset_alignment,
};
pub(crate) use flushing_upload_writes_without_a_device_is_a_noo::{
    a_three_vertex_clip_piece_draws_exactly_one_interpolated_triangle, backend_names_are_stable,
    commit_timing_is_absent_before_any_commit_and_defaults_to_zero,
    device_lost_diagnostic_has_stable_code, draw_passes_remap_accepted_positions_to_global_indices,
    draw_passes_report_invisible_batches, flushing_upload_writes_without_a_device_is_a_noop,
    image_quad_maps_the_unit_square_through_the_transform,
    image_quad_uses_the_clip_polygon_instead_of_the_unit_square,
    mesh_pipeline_declares_position_and_normal_attributes,
    noted_device_loss_is_explicit_and_clears_batches,
    over_budget_diagnostic_carries_structured_parameters,
    preference_and_active_backend_are_distinct_concepts, render_before_init_is_not_a_device_loss,
    render_errors_distinguish_device_loss_from_a_bad_frame,
    uninitialized_renderer_reports_no_active_backend, upload_time_is_absent_before_any_upload,
};
pub(crate) use sdf_conic_field_is_unit_gradient_and_triangle_in::{
    sdf_conic_field_is_unit_gradient_and_triangle_ink_is_one_pixel,
    the_fog_words_ride_after_the_pbr_payload_and_sanitise_bad_values,
};
