//! The process-global session state: the one live `Session`, its failure
//! vocabulary and the plumbing that installs/disposes it.
//!
//! `wasm` is single-threaded, so one `thread_local` `RefCell` is the whole
//! registry — no `Mutex`, no atomics, and `const` init keeps the first access
//! allocation-free. The invariants this module owns:
//!
//! * **one presenter**: `start` refuses to build a second session while one is
//!   live, and a replacement drops the previous presenter *before* the new one is
//!   created ([`begin_replace`] is the single disposal point);
//! * **one document**: `open_bytes` never mutates the live session until its
//!   geometry has loaded successfully, so a bad/unsupported/over-budget file
//!   leaves the open document (and its canvas pixels) intact.
//!
//! The registry is per **wasm instance**, and there is exactly one instance in
//! play: the page's when the main-thread carrier is used, the Worker's when the
//! isolated carrier is used (the page then instantiates no module at all, and
//! `start_offscreen` is refused outside a Worker — see [`super::surface`]). So
//! "one presenter per canvas" also means "one CAD document per canvas", which is
//! the invariant ADR 0024 D2 requires.

#![allow(unused_imports, unused_macros)]
use std::cell::{Cell, RefCell};

use cad_domain::Point3;
use cad_render_wgpu::canvas::CanvasPresenter;
use cad_render_wgpu::{Camera2d, RenderTarget, Renderer};
use wasm_bindgen::prelude::*;

use crate::budget::BudgetRefusal;
use crate::view::{fit_camera, DrawingBounds};

thread_local! {
    // `wasm` is single-threaded, so one `RefCell` slot is the whole session
    // registry. `const` init keeps the first access allocation-free.
    pub(super) static STATE: RefCell<State> = const { RefCell::new(State::Idle) };
    /// The last completed import+build+upload duration (`web_time::Instant`), in
    /// milliseconds. Evidence surface only; see `last_import_ms_impl`.
    static LAST_IMPORT_MS: Cell<f64> = const { Cell::new(NO_MEASUREMENT) };
}

mod install_live;
mod step_viewport;
pub(crate) use install_live::{install_live, last_import_ms, record_import, with_live};
pub(crate) use step_viewport::{
    begin_replace, begin_start, document_failure, ensure_not_starting, fail, rejection,
    wasm_heap_bytes, Failure, Metrics, Session, State, NO_MEASUREMENT, SESSION_DATABASE,
    SESSION_DOCUMENT, STEP_BUDGET, STEP_CAMERA, STEP_DEVICE, STEP_EMPTY_SCENE, STEP_IMPORT,
    STEP_INPUT, STEP_ISOLATION, STEP_NAVIGATION, STEP_PRESENT, STEP_RENDER, STEP_SCENE, STEP_STATE,
    STEP_UPLOAD, STEP_VIEWPORT, STEP_WEBGL2, WEBGL2_MARKER,
};
