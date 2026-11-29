#![allow(unused_imports, unused_macros)]
use super::*;

// ---------------------------------------------------------------------------
// Camera-settle deferral (PURE-STATE, no GPU): a camera-only navigation gesture
// (pan/zoom/rotate) defers the reference-grid re-prepare and commits **once** when
// it settles. Non-camera inputs (selection/visibility/undo/geometry/document
// switch/resize) keep today's immediate path and clear the pending refresh.
// ---------------------------------------------------------------------------

mod box_selection_is_a_visual_overlay_change_not_bou;
mod camera_gesture_defers_the_grid_refresh_and_commi;
pub(crate) use box_selection_is_a_visual_overlay_change_not_bou::{
    a_same_base_flags_only_publication_records_the_current_input_identity,
    bounds_preserving_view_change_covers_a_pending_camera_refresh,
    box_selection_is_a_visual_overlay_change_not_bounds_or_flags_only,
    document_switch_and_geometry_edits_are_immediate_and_clear_pending,
    grid_refresh_diagnostics_are_honest_and_never_fake_a_commit,
    hover_after_submission_is_not_regressed_by_the_published_scene,
    settle_during_an_inflight_prepare_publishes_exactly_once_at_final_bounds,
    settled_camera_refresh_publishes_the_final_viewport_bounds,
};
pub(crate) use camera_gesture_defers_the_grid_refresh_and_commi::{
    camera_gesture_defers_the_grid_refresh_and_commits_once_on_settle,
    flags_only_selection_hover_and_hidden_never_defer_or_invalidate, flags_ref,
    navigation_pause_settles_after_the_timeout_and_zero_disables_it,
    navigation_pause_survives_the_zoom_view_scale_update,
    non_camera_inputs_clear_the_navigation_pause_immediately,
    resize_takes_the_immediate_path_and_clears_the_pending_refresh,
    single_camera_change_still_commits_within_the_settle_timeout,
    standalone_bounds_only_overlay_change_keeps_the_immediate_path,
    zero_settle_timeout_is_the_kill_switch_for_the_immediate_path,
    zoom_view_scale_overlay_update_keeps_the_deferred_camera_refresh_pending,
};
