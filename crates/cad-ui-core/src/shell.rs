//! Generic host shell state and CAD admission (UI-framework-free).
//!
//! A native UI host shares a single GPU-free state object between its main
//! thread and any IPC workers: status, the input tracker, the bounded CAD
//! command/input queues and the host-side error model. This module owns that
//! state and the admission helpers so every host applies the **same** bounded
//! queue semantics and the **same** error projection.
//!
//! It carries no windowing toolkit and no GPU: the concrete host wraps
//! [`ShellState`] and adds its own toolkit-specific fields (windows, redraw
//! pumps, telemetry). A host that keeps its probe/Tauri fields in the same
//! struct can deref to [`ShellState`] so its existing field accesses resolve
//! here.

#![allow(unused_imports, unused_macros)]
// `std::time::Instant::now()` panics on wasm32-unknown-unknown ("time not
// implemented on this platform"); `web-time` re-exports std elsewhere, so this
// is a no-op off wasm.
use std::time::Duration;

use web_time::Instant;

use crate::protocol::{InputTracker, ProbeInput, ProbeStatus};
use crate::session::{
    canonical_command_name, shell_setting_argument, typed_command_argument,
    unsupported_command_reason, unsupported_status, CadPopup, CadStatus, ARGUMENT_SELECTORS,
    SHELL_SETTING_SELECTORS,
};

mod cad_command_cap;
#[cfg(test)]
mod tests;
pub(crate) use cad_command_cap::runtime_alias_line;
pub use cad_command_cap::{
    admit_command, bind_allowed, check_command, check_command_with_aliases, clear_host_error,
    frame_interval, input_active, modal_gate_open, note_host_error, projected_popup,
    projected_status, queue_cad_input, HostError, HostErrorKind, ShellState, CAD_COMMAND_CAP,
    CAD_INPUT_CAP, FRAME_INTERVAL, FRAME_INTERVAL_ACTIVE, INPUT_ACTIVE_WINDOW, POPUP_MODAL_OPEN,
};
