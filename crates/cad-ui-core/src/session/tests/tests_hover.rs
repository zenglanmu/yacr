//! Hover, cursor-overlay and pointer-leave session tests.

#![allow(unused_imports, unused_macros)]
use super::super::*;
use super::test_support::*;
mod hover_preview_defaults_on_and_disabling_it_stops;
mod plan_input_emits_a_hover_cursor_request_tagged_w;
pub(crate) use hover_preview_defaults_on_and_disabling_it_stops::{
    a_3d_view_keeps_the_system_cursor, a_3d_view_reports_no_world_cursor,
    a_stale_hover_cursor_is_refused_and_never_tints, an_unsupported_status_reports_no_world_cursor,
    fresh_session, hover_preview_defaults_on_and_disabling_it_stops_picks_and_tint,
    the_crosshair_flag_follows_the_drawn_crosshair,
    the_hover_preview_command_toggles_both_ways_and_clears_a_stationary_tint,
    the_world_cursor_is_exactly_the_overlay_cursor,
};
pub(crate) use plan_input_emits_a_hover_cursor_request_tagged_w::{
    a_blur_clears_the_hovered_input, a_pointer_leave_clears_the_hover_overlay_only,
    a_pointer_leave_never_ends_or_wedges_an_in_flight_press,
    a_press_clears_the_hover_and_the_release_claims_no_new_hover,
    a_primary_drag_leaves_the_hover_cleared_until_the_next_move,
    a_repeated_idle_move_at_the_same_position_is_skipped,
    an_idle_move_over_an_entity_reaches_the_overlay_hovered_input,
    an_idle_move_that_picks_nothing_clears_the_hovered_input,
    plan_input_emits_a_hover_cursor_request_tagged_with_the_current_revision,
    plan_input_maps_pointer_leave_to_clear_cursor_without_touching_the_press,
    plan_input_suppresses_hover_while_a_press_is_active,
};
