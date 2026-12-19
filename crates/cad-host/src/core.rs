//! Shared host core types: options, platform contracts and the state handles
//! owned by [`HostCore`].
#![allow(unused_imports, unused_macros)]
use super::*;
use cad_platform::DocumentArchive;
// Same monotonic clock alias as the crate root: std off wasm, `web-time` on wasm.
use crate::Instant;
use cad_app::grips::GripId;

mod host_core;
mod start_document;
pub use host_core::HostCore;
pub(crate) use host_core::{initial_controller, ActiveGuard, VendorViewStores};
pub(crate) use start_document::{
    BoxGesture, FileAbort, GripDrag, HoverOverlap, HoverState, LassoGesture, NavInner,
    PendingHover, PendingSave, RecoveryState, RequestWaker, SelectionCycleState,
    SelectionCycleStep, LASSO_MAX_SAMPLES,
};
pub use start_document::{HostOptions, HostPlatform, RequestClock, StartDocument};
