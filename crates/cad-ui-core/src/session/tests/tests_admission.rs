//! Typed-admission contracts, moved here with the code from the Linux host.
//!
//! These pin the shared discipline of the dedicated CAD IPC channels: the wire
//! forms parse into typed values with named refusals, the static content rules
//! and gates run before the queue, and the queue bounds are real.

#![allow(unused_imports, unused_macros)]
use std::collections::VecDeque;

use super::super::*;
use crate::shell::POPUP_MODAL_OPEN;

mod property_admission_is_gated_bounded_and_carries;
mod set_view_admission_is_bounded_and_refuses_probe;
mod tool_parameter_admission_is_typed_bounded_and_re;
pub(crate) use property_admission_is_gated_bounded_and_carries::{
    drained_orbits_apply_in_order_and_collect_refusals,
    orbit_admission_is_bounded_and_refuses_probe_mode_and_the_modal_gate,
    orbit_phase_is_optional_and_an_unknown_token_refuses, orbit_wire_angles_must_be_finite,
    property_admission_is_gated_bounded_and_carries_the_pair_verbatim,
    set_view_wire_parses_one_preset_or_one_validated_camera,
    settings_admission_is_typed_bounded_and_has_no_modal_gate,
};
pub(crate) use set_view_admission_is_bounded_and_refuses_probe::{
    set_view_admission_is_bounded_and_refuses_probe_mode_and_the_modal_gate,
    setview_names_the_missing_payload_on_the_text_funnel,
};
pub(crate) use tool_parameter_admission_is_typed_bounded_and_re::{
    a_plain_unsupported_key_is_still_refused,
    drained_standard_views_apply_in_order_and_empty_the_queue,
    parse_property_write_admits_a_bim_pset_key, parse_property_write_refuses_a_malformed_bim_key,
    selected_text_admission_is_bounded_and_refuses_probe_mode_and_static_content,
    standard_view_admission_is_bounded_and_refuses_probe_mode_and_the_modal_gate,
    standard_view_wire_names_parse_case_insensitively_and_refuse_unknown_or_empty,
    the_property_wire_parses_the_five_supported_keys_and_refuses_everything_else,
    tool_parameter_admission_is_typed_bounded_and_refuses_probe_mode,
    tool_parameter_wire_shape_parses_the_key_and_exactly_one_value,
    tool_text_admission_is_bounded_and_refuses_probe_mode_and_static_content,
};
