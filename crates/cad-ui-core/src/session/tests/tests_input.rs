//! Click-select, gesture classification and selection-block session tests.

#![allow(unused_imports, unused_macros)]
use super::super::input::{
    cancel_target, interaction_request, pointer_button, pointer_kind, CancelTarget,
};
use super::super::*;
use super::test_support::*;
use crate::protocol::ProbeDevice;
use cad_app::interaction::Modifiers;

mod a_synthesized_click_selects_the_picked_entity_an;
mod cad_status_selection_block_is_always_present_and;
mod cancel_target_keeps_the_host_cancel_out_of_an_ac;
pub(crate) use a_synthesized_click_selects_the_picked_entity_an::{
    a_middle_drag_pans_without_selecting, a_primary_drag_is_a_box_selection_and_never_pans,
    a_synthesized_click_selects_the_picked_entity_and_feeds_the_overlay_flags_path,
    a_touch_drag_carries_its_device_kind_to_the_host_on_every_phase,
    a_touch_tap_still_selects_the_picked_entity,
    device_maps_to_the_pointer_kind_and_absent_means_mouse,
    pinch_maps_to_a_typed_pinch_with_pointer_pan_signs,
    pinch_refuses_a_non_positive_scale_a_missing_midpoint_and_a_bad_delta,
};
pub(crate) use cad_status_selection_block_is_always_present_and::{
    a_missing_property_source_never_hides_a_real_selection_behind_a_zero,
    a_session_without_a_document_reports_an_honest_empty_selection_block,
    cad_status_selection_block_does_not_fabricate_rows_for_a_foreign_ref,
    cad_status_selection_block_is_always_present_and_honest,
    multi_selection_wire_rows_carry_group_kind_editable_and_options,
};
pub(crate) use cancel_target_keeps_the_host_cancel_out_of_an_ac::{
    cancel_target_keeps_the_host_cancel_out_of_an_active_capture,
    plan_input_carries_the_pressed_button_through_a_gesture,
    plan_input_carries_the_shift_modifier_and_defaults_to_not_held,
    plan_input_classifies_a_click_and_tags_it_with_the_current_revision,
    plan_input_ends_the_press_on_cancel_and_keeps_it_across_a_wheel,
    plan_input_keeps_a_drag_on_the_navigation_path,
    plan_input_refuses_an_undefined_button_instead_of_treating_it_as_primary,
    plan_input_shift_click_adds_to_the_selection,
};
