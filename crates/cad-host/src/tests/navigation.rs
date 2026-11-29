#![allow(unused_imports, unused_macros)]
use super::*;

// --- navigation contracts ---------------------------------------------------

mod host_wheel_zoom_with_a_live_cursor_keeps_the_def;
mod navigation_changes_only_camera_and_invalid_pan_s;
pub(crate) use host_wheel_zoom_with_a_live_cursor_keeps_the_def::{
    a_pinch_cancels_an_active_tool_and_a_bad_scale_refuses_before_cancelling,
    a_pinch_pans_by_the_midpoint_delta_and_zooms_about_the_midpoint,
    a_sub_threshold_touch_tap_does_not_navigate_and_still_allows_selection,
    a_touch_primary_drag_pans_and_never_starts_a_box,
    host_wheel_zoom_with_a_live_cursor_keeps_the_deferred_camera_refresh_pending, pinch_request,
    touch_primary, viewport_numbers,
};
pub(crate) use navigation_changes_only_camera_and_invalid_pan_s::{
    host_tick_preserves_the_deferred_camera_grid_refresh_across_a_pan_gesture,
    navigation_changes_only_camera_and_invalid_pan_stays_an_error,
    off_center_scroll_zoom_keeps_the_anchor_and_uses_the_wheel_factor,
    pointer_navigation_pans_and_multi_touch_never_commits,
};
