//! Host-target acceptance tests for the **production `dom-canvas` session**.
//!
//! No GPU, no DOM: the session is the real
//! [`CadSession`](cad_ui_core::session::CadSession) over [`BrowserPlatform`] with a
//! `RenderSessionHandle` that has **no device attached** (a renderer is constructed
//! on `attach_device`, which these tests never call). That is enough for everything
//! this lane claims:
//!
//! * the real session can be built and re-opened (a document replacement, not a
//!   rebuild);
//! * the ADR 0025 budgets refuse **before** anything is parsed or installed, with
//!   the named limits and the structured numbers;
//! * the status projections report the session's own entity count, tool, selection
//!   and command log;
//! * the popup path is the real state machine (`about` acknowledges, `textEdit`
//!   derives from the selection, the modal gate then refuses CAD input);
//! * `probe_input` (and the synthesized pan/zoom) move the document and the camera
//!   through the session's own input seam.
//!
//! What it does **not** prove: pixels. `render`/`present` need the device and the
//! canvas presenter (`crate::page`, wasm-only); that half is evidenced by the
//! browser run in `docs/validation-dom-canvas-flip-2026-10-28.md`.

#![allow(unused_imports, unused_macros)]
use std::cell::Cell;
use std::rc::Rc;

use cad_engine::render::{BackendPreference, RenderSessionHandle};
use cad_host::RequestClock;
use cad_ui_core::protocol::InputKind;
use cad_ui_core::session::CadSession;

use super::*;
use crate::budget;

mod open_popup_answers_a_real_acknowledgement_and_ga;
mod synthetic;
pub(crate) use open_popup_answers_a_real_acknowledgement_and_ga::{
    a_failed_start_reports_the_step_and_the_marker,
    a_persisted_constraint_graph_is_visible_in_the_status_after_open,
    a_zoom_factor_the_wheel_would_clamp_is_refused_not_approximated,
    open_popup_answers_a_real_acknowledgement_and_gates_the_input,
    probe_input_draws_a_line_through_the_real_input_seam,
    probe_input_refuses_a_position_it_cannot_use_instead_of_guessing,
    the_archive_snapshot_installs_the_graph_into_a_controller,
    the_canvas_status_reports_the_session_and_never_the_viewer_fields,
    the_constrained_fixture_archive_contains_the_relation_table,
    the_metrics_are_validated_like_the_viewer_does,
    the_synthesized_pan_is_the_middle_drag_the_chrome_sends,
    the_synthesized_zoom_is_one_wheel_event_about_the_cursor,
    the_text_edit_popup_derives_its_payload_from_the_selection_or_refuses,
};
pub(crate) use synthetic::{
    a_command_reaches_the_real_router_and_moves_the_status,
    a_post_install_measurement_over_the_cap_is_reported_not_ignored,
    a_refused_replacement_leaves_the_open_document_and_its_status_intact, click, facts,
    fixture_session, imageauthoring_commands_are_refused_before_they_touch_the_drawing, live,
    metrics, monotonic_clock, open_bytes_replaces_the_document_in_place_and_keeps_the_session,
    small_heap, the_heap_budget_refuses_before_another_document_is_installed,
    the_input_byte_budget_refuses_before_anything_is_parsed,
    the_production_session_holds_the_fixture_and_reports_its_own_facts,
    the_start_page_session_holds_no_document_and_publishes_no_identity,
    the_vocabulary_the_carrier_advertises_is_what_the_router_executes, CONSTRAINED, SYNTHETIC,
};
