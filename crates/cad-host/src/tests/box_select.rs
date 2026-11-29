//! Gesture arbitration and box-selection contracts (ADR 0014 decision B).
//!
//! The single winner per single-contact gesture is pinned here: a 2D primary
//! drag boxes, a middle drag pans in 2D and 3D, a 3D primary drag orbits, a
//! draw/measure capture owns the pointer, and a sub-threshold press+release is
//! still a click. The rubber band is a transient render overlay input and the
//! selection itself is computed by the real `SelectInBox` command.
#![allow(unused_imports, unused_macros)]
use super::*;

mod a_window_drag_survives_a_canvas_resize_reported;
mod box_fixture;
mod primary_press_release_below_the_threshold_still;
pub(crate) use a_window_drag_survives_a_canvas_resize_reported::{
    a_pen_primary_drag_boxes_like_a_mouse,
    a_window_drag_survives_a_canvas_resize_reported_with_the_press, kinded_press,
    the_left_drag_pans_preference_turns_a_mouse_primary_drag_into_a_pan,
};
pub(crate) use box_fixture::{
    box_fixture, corner, drawing_revision, modifiers, pointer_request, press, selected_refs,
    set_three_d, three_d_middle_drag_pans_and_dispatches_no_box,
    three_d_primary_drag_orbits_and_never_boxes, two_d_middle_drag_pans_and_dispatches_no_box,
    two_d_primary_drag_left_to_right_is_a_window_selection,
    two_d_primary_drag_right_to_left_is_a_crossing_selection, BoxFixture, BOX_MAX, BOX_MIN,
    CROSSING_LINE, INSIDE_LINE,
};
pub(crate) use primary_press_release_below_the_threshold_still::{
    a_box_gesture_suppresses_hover_and_tint, a_draw_capture_owns_the_gesture_and_boxes_nothing,
    plan_camera, pointer_cancel_clears_the_box_and_dispatches_nothing,
    primary_press_release_below_the_threshold_still_picks_a_point, resize_core,
    shift_merges_the_box_selection_while_a_plain_drag_replaces, MutableSurface, NEW_CANVAS,
    OLD_CANVAS,
};
