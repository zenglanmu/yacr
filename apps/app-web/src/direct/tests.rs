//! The **equivalence matrix**: the desktop queue sink and the `dom-canvas` direct
//! sink must answer the same request identically.
//!
//! # What is compared, and why it is the acceptance for this round
//!
//! The desktop and the `dom-canvas` hosts now share one command-semantics layer
//! (`cad_ui_core::session::wire`). The only thing that differs is the transport:
//! the desktop **queues** onto the owner thread, wasm **applies** inline. So the
//! proof has to show that the two sinks, driven through the *same* dispatcher with
//! the *same* argument objects, produce:
//!
//! * the same **admission verdict** — either the shared gate refused (and with the
//!   identical string) or the request reached the sink;
//! * the same **acknowledgement** (`{accepted:true}`) whenever the request was
//!   admitted and applied;
//! * the same **session verdict** — the string the session produces when it
//!   refuses a request the gate admitted. The desktop sees it when the owner tick
//!   drains the queue (exactly what [`Queues::drain`] does here, through the same
//!   `CadSession` funnel), the direct sink sees it in the same call.
//!
//! Each command is driven with a **valid** request, a **malformed** one and — where
//! the session has an opinion — a request the session refuses by name, plus the
//! shared gate refusals (probe mode, the modal popup gate) via the sink's declared
//! gate inputs.
//!
//! The two vocabulary answers are compared too: both hosts serve
//! `admissible_names()`/`alias_pairs()` through `wire::commands`/`wire::aliases`,
//! so the chrome sees one command set everywhere.
//!
//! # Honest limits of this matrix
//!
//! * It runs on the **host** target (no browser, no GPU): a `CadSession` built from
//!   the compiled-in synthetic fixture's bytes with a `RenderSessionHandle` that has
//!   no device attached. That is the same session the browser builds; what it does
//!   not prove is anything about pixels.
//! * A **full queue** is a desktop-only state (the direct sink holds nothing between
//!   calls), so the "queue is full" strings are pinned in `cad-ui-core`'s admission
//!   tests, not here.
//! * The desktop's refusal is *deferred*: `{accepted:true}` means queued, and the
//!   session's verdict arrives on the next tick. [`Queues::drain`] reproduces that
//!   tick with the same `CadSession` methods, which is what makes the strings
//!   comparable at all.

#![allow(unused_imports, unused_macros)]
use std::cell::Cell;
use std::collections::VecDeque;
use std::rc::Rc;

use cad_app::{StandardView, ToolParameter, ToolValue, ViewPlacement};
use cad_engine::render::{BackendPreference, RenderSessionHandle};
use cad_host::{HostOptions, RequestClock, StartDocument};
use cad_ui_core::session::wire::{self, CadCommandAck};
use cad_ui_core::session::{
    CadApiOutcome, CadApiSubmission, CadLayerWrite, CadLayers, CadSession, CadSettingKey,
    CadSettingValue, NoPopups, OrbitDelta, QueueFamily, QueueReads, QueueSink,
};
use cad_ui_core::shell::ShellState;
use serde_json::Value;

use super::*;

/// The per-command matrix lives in its own module so this file stays readable.
mod bim;
mod matrix;
mod matrix_set_view;
mod selection;
mod settings_fonts;

// ---------------------------------------------------------------------------
// The `invoke` envelope and the name set
// ---------------------------------------------------------------------------

mod synthetic;
mod the_plugin_api_descriptor_is_served_with_and_wit;
pub(crate) use synthetic::{
    compare, monotonic_clock, session, the_crate_version_is_served_with_and_without_a_live_session,
    the_envelope_is_one_shape_for_success_and_refusal,
    the_native_entry_refuses_a_session_command_and_answers_the_vocabulary, via_direct, via_queue,
    Admission, Queues, Run, SYNTHETIC, SYNTHETIC_LABEL,
};
pub(crate) use the_plugin_api_descriptor_is_served_with_and_wit::{
    cad_status_is_not_a_wire_command, every_argument_struct_maps_to_the_tauri_signature_values,
    the_acknowledgement_is_the_frozen_wire_object,
    the_host_seam_commands_refuse_with_their_own_markers,
    the_orbit_lane_applies_in_3d_and_refuses_outside_it,
    the_plugin_api_descriptor_is_served_with_and_without_a_live_session,
    the_web_carrier_refuses_the_directory_picker_by_name,
    the_wire_command_set_is_the_registrys_shared_set,
};
