//! **The shared command-semantics layer**: one function per wire command, the
//! acknowledgement shape, and the sink seam a host implements.
//!
//! # Why this exists
//!
//! The desktop hosts (`apps/app-linux`, `apps/app-windows`) reach CAD through
//! Tauri IPC; the `dom-canvas` hosts (`apps/app-web`, the Linux X11 path) call
//! the same session **directly** from wasm. Their command *semantics* — wire
//! argument parsing, the modal/probe-mode gates, the queue bounds, every refusal
//! string and the `{accepted:true}` acknowledgement — are one authority, and they
//! live here. A host supplies only the **transport**:
//!
//! | host | wire args | [`AdmissionTarget`] | reads ([`ControlReads`]) |
//! |---|---|---|---|
//! | desktop | `#[tauri::command]` signature | [`QueueSink`] over `Shared`'s bounded queues | the owner-tick mirror (`Shared::cad_settings`/`cad_layers`) |
//! | `dom-canvas` | JSON args → the same typed values | `DirectSink` over the live `CadSession` | the session itself (`CadSession::settings`/`layers`) |
//!
//! Every `wire::*` function parses, applies the **shared** gate (the `check_*`
//! functions in [`super::admission`] and [`crate::shell::check_command`]), then
//! hands the already-admitted value to the sink. The sink **stores** (desktop) or
//! **applies** (`dom-canvas`); it never re-invents a rule.
//!
//! # Queued vs applied — the one documented asymmetry
//!
//! `CadSession` is `!Send` and owned by the desktop's main thread, so the desktop
//! cannot apply a command on the IPC thread: it queues it and the owner tick
//! applies it. `{accepted:true}` therefore means **queued** there, and a refusal
//! the session makes (an unknown layer name, a selection that is not text, …)
//! surfaces through the next `cad_status.error`. A synchronous sink applies the
//! request inside the same call, so its `Ok` means **applied** and the session's
//! refusal is returned immediately — while still being recorded in the session's
//! own error state exactly as the queued path records it on drain.
//!
//! The **admission verdict is identical on both paths**: the same gate, the same
//! order, the same string. Only *when* the session's own verdict is observable
//! differs, which is a property of the transport, not of the semantics. Hosts
//! that need the desktop's deferred shape keep the queued path — that is exactly
//! what the sink seam is for.
//!
//! # Bounded queues are a transport property
//!
//! The caps stay in the shared layer (`CAD_COMMAND_CAP` and its siblings in
//! [`super::admission`] / [`crate::shell`]) and are enforced through
//! [`AdmissionTarget::pending`]: a queue
//! sink reports what it still holds, a synchronous sink reports `0` because it
//! holds nothing between calls. The *refusal strings* for a full queue are shared
//! and byte-identical; a synchronous sink simply never reaches them.

#![allow(unused_imports, unused_macros)]
use std::collections::VecDeque;

use cad_app::{StandardView, ToolParameter, ToolValue, ViewPlacement};
use cad_domain::EntityId;

use crate::popup::PopupAck;
use crate::shell::check_command_with_aliases;

use super::admission::{
    check_layer_write, check_orbit, check_selected_property, check_selected_text, check_setting,
    check_standard_view, check_tool_input, check_tool_parameter, check_tool_text,
    parse_layer_property_write, parse_orbit, parse_orbit_phase, parse_property_write,
    parse_standard_view, parse_tool_parameter,
};
use super::api::CadApiStatus;
use super::api_call::{
    dispatch_api_call, validate_request_id, CadApiOutcome, CadApiResults, CadApiSnapshot,
    CadApiSubmission, API_SUBMIT_DUPLICATE, API_SUBMIT_QUEUE_FULL, CAD_API_SUBMIT_CAP,
};
use super::commands::{admissible_names, alias_pairs};
use super::fonts::CadFonts;
use super::layers::{CadLayerWrite, CadLayers};
use super::settings::{CadSettingKey, CadSettingValue, CadSettings};

pub use super::admission::APPLICATION_DOMAIN_UNAVAILABLE;

pub use super::admission::Channel;
pub use super::wire_types::{
    CadCommandAck, CadCommandAlias, OrbitDelta, OrbitPhase, ToolInputRequest,
    ORBIT_ANGLES_NOT_FINITE, ORBIT_UNKNOWN_PHASE,
};
// The `cad_set_view` wire shape and seam live in a sibling module (size gate);
// re-exported so the registry and both transports keep naming `wire::…`.
pub use super::set_view::{set_view, SetViewCameraArgs, SetViewProjectionArgs};

pub use super::application_domain::set_application_domain;

mod cad_waiting;
pub(crate) mod new;
mod parse_setting_request;
pub use cad_waiting::{
    AdmissionTarget, ControlReads, NoPopups, PopupTarget, QueueFamily, QueueReads, QueueSink,
    API_SUBMIT_UNAVAILABLE, CAD_WAITING, POPUP_HOST_UNAVAILABLE, SELECT_UNAVAILABLE,
    TOOL_INPUT_UNAVAILABLE,
};
pub(crate) use new::layer_write;
pub use new::{
    aliases, api_call, api_poll, api_status, api_submit, close_popup, command, commands,
    create_layer, delete_layer, fonts, layers, open_popup, orbit, rename_layer, restore_layers,
    select_entities, set_active_layer, set_layer_property, set_layer_visible,
    set_selected_property, set_selected_text, set_setting, set_tool_parameter, set_tool_text,
    settings, standard_view, tool_option, tool_point, tool_value,
};
pub use parse_setting_request::parse_setting_request;
