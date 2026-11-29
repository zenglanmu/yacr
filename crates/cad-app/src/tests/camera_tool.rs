//! `CAMERA` (Position Camera) contracts: a two-point perspective placement,
//! view-only, with named refusals. No GUI or GPU is involved.

#![allow(unused_imports, unused_macros)]
use super::*;

mod revision;
mod two_point_levels_a_pitched_perspective_camera_wi;
pub(crate) use revision::{
    look, look_around_refuses_bad_inputs_and_plan_views, look_around_turns_the_fixed_eye,
    perspective, place, position_camera_is_legal_in_viewer_mode,
    position_camera_refuses_bad_points_by_name,
    position_camera_sets_a_perspective_view_and_records_zoom_previous, revision, two_point,
    undo_depth, walk, walk_and_look_around_are_legal_in_viewer_mode,
    walk_moves_the_eye_horizontally_and_keeps_its_height,
    walk_refuses_plan_views_and_degenerate_steps,
};
pub(crate) use two_point_levels_a_pitched_perspective_camera_wi::{
    two_point_levels_a_pitched_perspective_camera_without_writing_the_document,
    two_point_on_an_already_level_camera_is_a_reported_no_op,
    two_point_refuses_an_orthographic_view_and_a_vertical_look,
};
