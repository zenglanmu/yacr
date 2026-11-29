#![allow(unused_imports, unused_macros)]
use super::*;

// --- hover (ADR-0012 §10 S2) -------------------------------------------------

mod a_changed_pending_ref_restarts_the_dwell_timer;
mod an_active_capture_keeps_the_tool_cursor_path_and;
mod an_idle_move_resolves_the_hover_through_the_pick;
pub(crate) use a_changed_pending_ref_restarts_the_dwell_timer::{
    a_changed_pending_ref_restarts_the_dwell_timer,
    an_idle_move_feeds_the_renderer_cursor_transient,
    clear_hover_drops_the_pending_dwell_as_well_as_the_applied_tint,
    leaving_geometry_clears_the_applied_tint_immediately,
};
pub(crate) use an_active_capture_keeps_the_tool_cursor_path_and::{
    a_pan_mode_session_suppresses_hover,
    an_active_capture_keeps_the_tool_cursor_path_and_claims_no_hover,
    click_selection_is_unaffected_by_the_hover_preview_switch, demo_line_midpoint_pixel,
    dwell_defers_the_tint_until_the_deadline_then_tick_applies_it,
    dwell_zero_applies_the_highlight_immediately,
    idle_hover_preview_defaults_on_and_disabling_it_stops_picks_and_tint,
    pick_and_hover_use_the_pickbox_value_and_snap_keeps_the_wider_aperture,
    the_hover_preview_command_flips_both_ways_and_clears_a_stationary_tint,
    turning_hover_preview_on_restores_the_pick_and_the_tint,
};
pub(crate) use an_idle_move_resolves_the_hover_through_the_pick::{
    a_cancel_and_a_clear_cursor_clear_the_hover,
    a_drag_leaves_the_hover_cleared_and_restores_a_new_hover_only_after_the_press_ends,
    a_hover_cursor_with_a_stale_metrics_revision_is_refused_explicitly,
    a_hover_move_that_picks_nothing_clears_the_hovered_set,
    a_pointer_leave_clears_the_hover_and_does_not_rebuild_the_full_state,
    a_press_clears_the_hover_and_suppresses_further_hover_queries,
    a_scene_identity_change_re_queries_an_unchanged_position,
    an_entity_on_a_hidden_layer_is_neither_hovered_nor_click_selected,
    an_idle_move_resolves_the_hover_through_the_pick_path_and_reaches_the_overlay_input,
    hover_keeps_its_highlight_until_the_cursor_leaves_the_pickbox_aperture,
};
