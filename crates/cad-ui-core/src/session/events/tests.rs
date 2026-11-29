//! Tests for the cad-event wire: the revisioned bus, the pure status diff and
//! the command-log derivation.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::session::{unsupported_status, CadOpenSummary, CadVendorSummary};
use std::sync::{Arc, Mutex};

mod event_types_are_kebab_case_and_the_envelope_is_f;
mod recording_sink;
pub(crate) use event_types_are_kebab_case_and_the_envelope_is_f::{
    a_cursor_changed_event_has_the_frozen_field_names_and_tag,
    an_orbit_is_a_volatile_view_change_not_a_semantic_status_change, cad_tool,
    document_ready_is_derived_once_from_the_transition_and_never_by_derive_batch,
    event_types_are_kebab_case_and_the_envelope_is_frozen,
    volatile_fields_do_not_make_a_status_semantically_different,
};
pub(crate) use recording_sink::{
    a_bounded_log_reports_only_the_appended_tail, a_cleared_log_reports_its_current_entries,
    a_document_label_transition_emits_opened_then_closed,
    a_refusal_without_a_selector_or_code_emits_no_rejection_event,
    a_second_error_is_not_attributed_to_the_previous_command,
    a_status_frame_without_a_canvas_omits_the_key,
    an_error_is_not_attributed_to_a_command_from_an_earlier_batch,
    an_unchanged_status_derives_nothing,
    command_entries_become_admitted_and_batch_local_errors_become_rejected, entry, kinds,
    no_event_is_derived_from_the_first_snapshot,
    push_quiet_overflows_and_reports_dropped_events_like_push,
    revisions_increase_by_one_per_emitted_event,
    selection_tool_document_error_and_popup_are_derived,
    semantic_events_are_pushed_before_the_status_frame, status,
    the_ring_is_bounded_and_reports_dropped_events,
    the_status_frame_serializes_exactly_like_cad_status, RecordingSink,
};
