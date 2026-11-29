#![allow(unused_imports, unused_macros)]
use super::*;

mod leaving_an_exact_top_view_never_flips_the_screen;
mod p;
pub(crate) use leaving_an_exact_top_view_never_flips_the_screen::{
    clamp_stops_at_the_pole_without_crossing_or_snapping,
    free_mode_crosses_the_pole_and_keeps_the_rotation_continuous,
    leaving_an_exact_top_view_never_flips_the_screen, orbit_pole_mode_tokens_round_trip,
    quaternion_basis_round_trips_every_standard_view,
    roll_mode_near_the_pole_rolls_without_changing_the_view_direction,
};
pub(crate) use p::{
    an_orbit_after_a_perspective_zoom_keeps_the_pivot_and_distance, assert_orthonormal,
    camera2d_params_require_orthographic_and_carry_the_scale,
    camera3d_params_reject_a_degenerate_or_pole_locked_camera,
    camera3d_params_require_perspective_and_derive_finite_near_far,
    camera_validate_rejects_coincident_eye_and_target,
    orbit_preserves_distance_and_clamps_pitch_at_poles, orbit_rejects_non_finite_angles,
    orthographic_projection_matrix_maps_extents_to_clip, p, perspective_camera,
    perspective_zoom_at_the_centre_keeps_the_target_and_scales_the_distance,
    perspective_zoom_off_centre_keeps_the_pixel_and_only_pans_the_pivot,
    projection_matrix_rejects_degenerate_viewport_size,
    projection_rejects_degenerate_fov_and_scale, screen_up, standard_view_all_index_round_trips,
    standard_view_bases_are_right_handed_and_orthonormal, top_down_3d,
    work_plane_basis_is_orthonormal_and_right_handed, world_screen_round_trip_orthographic,
    world_screen_round_trip_perspective,
    world_to_screen_rejects_points_behind_a_perspective_camera,
    zoom_rejects_non_positive_or_non_finite_factor, zoom_to_cursor_anchors_in_both_projections,
};
