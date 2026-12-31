//! DOM input planning: pointer/wheel classification and typed request mapping.
//!
//! Pure decision code: it maps the wire protocol onto the typed engine
//! interaction requests and owns the click/gesture classification, so the
//! session only applies the outcome. A click inside a draw/measurement capture
//! is a point capture; `Enter` confirms and `Esc` cancels through the command
//! funnel.

#![allow(unused_imports, unused_macros)]
use cad_app::input::DRAG_THRESHOLD_LOGICAL_PX;
use cad_app::interaction::{
    InteractionRequest, Modifiers, PinchPhase, PointInput, PointerButton, PointerId, PointerKind,
    PointerPhase, SelectionMode,
};

use super::diagnostics::cad_error_text;
#[allow(unused_imports)]
use super::CadSession;
use crate::protocol::{
    InputKind, ProbeDevice, ProbeInput, BUTTON_MIDDLE, BUTTON_PRIMARY, BUTTON_SECONDARY,
    PINCH_UNKNOWN_PHASE,
};

mod interaction_request;
mod pointer_id;
pub(crate) use interaction_request::{canvas_point, interaction_request, scroll_delta};
pub(crate) use pointer_id::{
    cancel_target, logical_distance, modifiers, pinch_request, plan_input, pointer_button,
    pointer_kind, pointer_logical, pointer_request, CancelTarget, ClickIntent, PointerPress,
    POINTER_ID,
};
pub use pointer_id::{
    native_pinch_input, NativePinch, PinchViewport, NATIVE_PINCH_INVALID_RATIO,
    NATIVE_PINCH_INVALID_SCALE, NATIVE_PINCH_NOT_FINITE,
};
