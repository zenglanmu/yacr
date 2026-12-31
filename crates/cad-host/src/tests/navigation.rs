#![allow(unused_imports, unused_macros)]
use super::*;

// --- navigation contracts ---------------------------------------------------

mod gesture_history_boundaries;
mod host_wheel_zoom_with_a_live_cursor_keeps_the_def;
mod navigation_changes_only_camera_and_invalid_pan_s;
pub(crate) use gesture_history_boundaries::{
    a_bracketed_pinch_records_one_history_step_and_end_closes_it,
    a_legacy_pinch_without_phase_and_an_empty_gesture_record_nothing,
    a_pure_zoom_pinch_records_its_pre_gesture_view_and_cancel_keeps_it,
    a_wheel_notch_closes_a_dangling_pinch_bracket_and_still_records_nothing,
    two_middle_drags_are_two_steps_after_pointer_up_closes_the_run,
};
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
