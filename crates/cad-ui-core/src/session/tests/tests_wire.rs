//! The shared command-semantics layer (`session::wire`).
//!
//! What is pinned here is the part no host can differ on:
//!
//! * the acknowledgement shape and the vocabulary/alias tables (one source);
//! * the **queue bound**, enforced through [`AdmissionTarget::pending`] — the one
//!   refusal a synchronous sink structurally cannot reach, so it has to be pinned
//!   against the queue sink itself;
//! * the control reads: the explicit `cad_waiting` before any mirror/snapshot
//!   exists, a relayed mirror refusal (never stale rows), and the
//!   `{"document": null}` a snapshot without a document must answer.
//!
//! The cross-host equivalence proof (queue sink vs. direct sink, every command) is
//! `apps/app-web/src/direct/tests.rs`, where a real `CadSession` is constructible.

#![allow(unused_imports, unused_macros)]
use super::super::wire::{self, AdmissionTarget, CadCommandAck, Channel, QueueFamily, QueueReads};
use super::super::{
    CadApiOutcome, CadApiSnapshot, CadApiSubmission, CadLayerWrite, CadLayers, CadSettingKey,
    CadSettingValue, OrbitDelta, OrbitPhase, API_SUBMIT_DUPLICATE, API_SUBMIT_INVALID_REQUEST,
    API_SUBMIT_QUEUE_FULL, CAD_API_SUBMIT_CAP, CAD_LAYER_WRITE_CAP, CAD_ORBIT_CAP,
    CAD_SELECTED_TEXT_CAP, CAD_TOOL_PARAMETER_CAP,
};
use cad_app::{StandardView, ToolValue, ViewPlacement};

mod cad_orbit_is_registered_once_in_the_shared_set;
mod queues;
pub(crate) use cad_orbit_is_registered_once_in_the_shared_set::{
    a_sink_without_a_selection_lane_refuses_with_the_stable_marker,
    an_empty_selection_request_is_refused_and_queues_nothing,
    cad_orbit_is_registered_once_in_the_shared_set,
    select_entities_is_gated_by_the_modal_popup_then_probe_mode,
    select_entities_queues_the_ids_and_answers_the_frozen_ack,
    the_orbit_channel_is_gated_bounded_and_carries_the_delta_verbatim, NoSelectionSink,
};
pub(crate) use queues::{
    a_bad_request_id_is_refused_before_the_submit_queue,
    a_full_queue_is_refused_through_the_sink_occupancy,
    a_host_without_popups_refuses_both_popup_commands,
    a_read_outcome_has_no_request_id_and_a_submit_outcome_has_one, api_submission,
    the_acknowledgement_is_accepted_true, the_application_domain_write_queues_and_shares_the_gates,
    the_control_reads_are_explicit_before_and_after_a_mirror_exists,
    the_gate_order_is_modal_then_probe_mode, the_poll_drains_the_completed_results,
    the_submit_queue_is_bounded_and_refuses_an_open_id,
    the_vocabulary_and_aliases_are_the_shared_tables, Queues,
};
