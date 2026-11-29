#![allow(unused_imports, unused_macros)]
use super::*;

mod fit_in_three_d_keeps_the_direction_and_only_refr;
mod screen_center_maps_to_camera_target_and_corners;
mod switch_2d3d_without_a_usable_extent_keeps_a_fini;
pub(crate) use fit_in_three_d_keeps_the_direction_and_only_refr::{
    a_planar_conic_does_not_make_a_flat_drawing_three_dimensional, conic,
    document_is_3d_detects_bodies_and_depth_but_not_a_flat_xy_drawing,
    fit_in_three_d_keeps_the_direction_and_only_reframes,
    fit_in_two_d_still_returns_the_plan_camera, flat_wire_body,
};
pub(crate) use screen_center_maps_to_camera_target_and_corners::{
    fov_of, orbit_outside_3d_is_rejected_without_changing_the_camera,
    orbit_without_payload_is_rejected,
    screen_center_maps_to_camera_target_and_corners_are_symmetric,
    screen_to_world_rejects_degenerate_input, set_document_extent,
    standard_view_is_a_real_projection_and_plan_returns_to_2d,
    switch_2d3d_and_orbit_are_real_transitions,
    switch_2d3d_frames_the_document_beyond_the_near_plane,
    switch_projection_frames_the_document_on_the_way_into_3d,
    work_plane_is_right_handed_and_orthonormal, zoom_at_anchors_the_cursor_in_2d,
};
pub(crate) use switch_2d3d_without_a_usable_extent_keeps_a_fini::{
    hull_len, incremental_orbit_accumulates_the_pitch,
    orbit_from_plan_tilts_the_eye_by_the_pitch_angle, set_document_entities,
    switch_2d3d_without_a_usable_extent_keeps_a_finite_positive_distance,
};
