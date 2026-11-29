#![allow(unused_imports, unused_macros)]
use super::*;
use cad_domain::{EntityId, SelectionRef};
use cad_scene::RenderTopology;

mod camera_key_light_is_the_offset_view_direction;
mod point;
pub(crate) use camera_key_light_is_the_offset_view_direction::{
    camera_key_light_is_the_offset_view_direction, camera_key_light_separates_an_isometric_view,
};
pub(crate) use point::{
    alpha_classification_covers_the_three_buckets, alpha_is_clamped_and_nan_is_opaque, apply,
    cached_partition_matches_fresh_plan_across_cameras,
    consistent_finite_normals_are_kept_and_normalized, degenerate_camera_has_no_projection,
    degenerate_mesh_gets_fallback_normal, entry, equal_draw_order_keeps_upload_order, mesh_batch,
    missing_normals_are_recomputed_to_plus_z, moving_camera_changes_the_transparent_order,
    non_finite_normal_triggers_repair_and_never_leaks_nan,
    opaque_always_precedes_transparent_regardless_of_draw_order,
    opaque_batches_sort_by_draw_order_and_keep_upload_order_on_ties,
    plan_frame_accepts_within_budget, plan_frame_charges_exact_upload_bytes_on_success,
    plan_frame_reports_over_budget_and_skipped_batches, plan_frame_reports_over_byte_budget,
    plan_is_deterministic_for_the_same_input, plan_view_projects_nearer_geometry_to_smaller_depth,
    point, transparent_batches_are_back_to_front_by_camera_distance,
    transparent_distance_ties_fall_back_to_draw_order_then_index,
    winding_flip_follows_the_mirror_flag, without_a_camera_transparent_batches_use_draw_order_only,
    zero_alpha_batches_are_partitioned_out_not_drawn,
};
