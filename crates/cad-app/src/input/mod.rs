//! Shared input, DPI, IME and status policy (audit U05–U08).
//!
//! Platform hosts differ wildly in how they deliver pointers, keys and surface
//! metrics, but the *decisions* they must make are
//! identical: does this pointer start a draw or a pan, is a multi-touch gesture
//! allowed to commit, does Esc cancel a tool or leave the app, and where does a
//! physical pixel land in world space. Keeping that policy here — pure, host
//! agnostic and unit-tested — is what stops each host from inventing its own
//! slightly-wrong answer (audit U05/U06/U07).
//!
//! Three rules are hard and are enforced by construction, not by convention:
//!
//! 1. A multi-touch gesture **never** commits a measurement. The
//!    moment a second contact appears the in-progress tool is cancelled
//!    ([`InputPolicy::handle`]).
//! 2. While a text field has focus or an IME is composing, canvas shortcuts are
//!    suppressed and composing text is never read as a command.
//! 3. Drawing and picking share one metrics mapping ([`ViewMetrics::surface_to_world`]),
//!    so a click and a render of the same pixel agree.

#![allow(unused_imports, unused_macros)]
use cad_diagnostics::{DiagnosticsModel, DiagnosticsSummary};

use crate::{SessionState, ToolState, Viewport};
use cad_domain::{CadResult, Point3, WorkPlane};

pub(crate) mod new;
mod pointer_update;
#[cfg(test)]
mod tests;
pub use new::{
    apply_canvas_metrics, inset_canvas_metrics, space_switch_payload, DiagnosticsDrawer,
    LoadingState, StatusModel, ToolStatus,
};
pub use pointer_update::{
    classify_key, escape_action, CancelReason, CanvasMetrics, EscapeAction, InputOutcome,
    InputPolicy, KeyAction, PointerPhase, PointerUpdate, ViewMetrics, DRAG_THRESHOLD_LOGICAL_PX,
};
pub(crate) use pointer_update::{distance, finite2};
