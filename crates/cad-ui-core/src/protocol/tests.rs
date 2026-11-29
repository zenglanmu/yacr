//! Wire-protocol unit tests (the frozen `probe_input` contract).
//!
//! Split out of `protocol.rs` so that file stays under the 1000-line ceiling;
//! these tests are still the module's own (`super::*` is the protocol module).

#![allow(unused_imports, unused_macros)]
use super::*;
use serde::de::{Deserializer, IntoDeserializer, Visitor};

mod a_caller_that_omits_device_still_decodes_and_mea;
mod input;
pub(crate) use a_caller_that_omits_device_still_decodes_and_mea::{
    a_caller_that_omits_device_still_decodes_and_means_mouse,
    a_pinch_is_continuous_and_leaves_the_press_state_alone,
    device_round_trips_the_three_wire_spellings_and_refuses_anything_else,
    pinch_round_trips_with_midpoint_delta_and_scale,
    pinch_scale_must_be_finite_and_strictly_positive,
};
pub(crate) use input::{
    a_caller_that_omits_button_still_decodes_and_defaults_to_primary,
    a_caller_that_omits_shift_still_decodes_and_defaults_to_not_held,
    button_numbers_round_trip_through_the_input_payload, decode, input,
    non_finite_parameters_are_rejected, out_of_order_sequences_are_rejected_and_never_regress,
    pointer_down_and_move_set_the_marker_from_x_and_width,
    pointer_leave_round_trips_and_is_not_terminal,
    pointer_move_without_a_press_does_not_move_the_marker,
    resize_ignores_zero_and_negative_dimensions,
    shift_booleans_round_trip_and_any_non_boolean_is_refused, terminal_events_report_terminal,
    the_tracker_accepts_a_pointer_leave_without_disturbing_its_state,
    the_tracker_accepts_a_pointer_press_with_any_button_report,
    the_tracker_accepts_a_shift_report_without_disturbing_its_marker,
    wheel_and_animation_stay_in_the_unit_range, Wire, WireDeserializer,
};
