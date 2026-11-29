//! `REDRAW` / `REGEN` / `VIEW` / `VIEWGO` / `VIEWBACK` / `VIEWFORWARD` /
//! `VPOINT`: the 2026-11-07 view batch plus persisted named views (2026-11-24).
//!
//! `REDRAW`/`REGEN` stay session stamps; `VIEW`/`VIEWGO` now write
//! `tables/views.json` (one revision/undo step) and restore camera + mode + work
//! plane + active space; `VIEWBACK`/`VIEWFORWARD` remain per-viewport navigation
//! history (pan/wheel/orbit are not recorded, and forward is a separate stack).
//! Unknown names are explicit refusals, back/forward order is stack-exact, an
//! empty stack is a named no-op, and a zero/non-finite `VPOINT` is refused before
//! any camera change.

#![allow(unused_imports, unused_macros)]
use super::*;

mod viewport;
mod vpoint_words_and_vectors_set_a_direction_without;
pub(crate) use viewport::{
    app_with_extent_and_second_viewport, assert_view_only, codes,
    named_view_save_and_delete_are_one_undo_step_each,
    named_view_save_restore_round_trips_camera_mode_plane_and_space,
    named_view_store_is_bounded_to_32_and_refuses_the_33rd_without_eviction,
    named_view_unknown_name_and_delete_are_explicit,
    redraw_and_regen_advance_their_stamps_but_never_the_drawing,
    redrawall_and_regenall_cover_every_viewport_of_the_document, revision, run, run_view, view_go,
    viewback_and_viewforward_walk_the_stack_in_exact_order, viewport, zoom_by,
    zoom_previous_records_a_forward_step_that_viewforward_can_apply,
};
pub(crate) use vpoint_words_and_vectors_set_a_direction_without::{
    newview_window_refuses_3d_and_degenerate_rectangles_without_writing,
    newview_window_stores_a_framed_view_without_moving_the_camera,
    view_commands_refuse_a_caller_payload_where_none_is_allowed,
    view_save_and_delete_are_work_only_while_restore_and_list_stay_viewer_legal,
    vpoint_words_and_vectors_set_a_direction_without_touching_the_model,
};
