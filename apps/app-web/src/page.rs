//! The **page carrier** of the production `dom-canvas` session (wasm only).
//!
//! One process-global session slot (wasm is single-threaded, so a `thread_local`
//! `RefCell` is the registry), one `CanvasPresenter`, and the exports that drive
//! them:
//!
//! ```text
//! start(canvas_id, css_w, css_h, dpr)                    -> JSON status (async, smoke fixture)
//! start_empty(canvas_id, css_w, css_h, dpr)              -> JSON status (async, start page)
//! open_bytes(canvas_id, label, css_w, css_h, dpr, bytes) -> JSON status (async)
//! frame()                                                -> JSON frame line
//! resize(css_w, css_h, dpr)                              -> JSON status
//! pan(dx, dy) / zoom_at(factor, x, y)                    -> JSON status
//! fit_view()                                             -> JSON status
//! status() / document()                                  -> JSON objects
//! probe_input(args_json)                                 -> JSON pointer ack
//! invoke(name, args_json)                                -> {"ok":...} envelope
//! apply_font_package()                                   -> JSON status (lazy fonts)
//! shell_status() / shell_commands() / shell_aliases() / shell_command(name)
//! ```
//!
//! # What this module adds to [`crate::live`]
//!
//! [`crate::live`] owns the session state and every rule; this module owns the two
//! things that need a browser or a GPU:
//!
//! 1. **The device and the surface.** `start`/`open_bytes` create the WebGL2
//!    presenter from the page's `<canvas>` (the real capability check: instance →
//!    surface → adapter → device → configure, never a feature sniff) and attach its
//!    device/queue to the session's `RenderSessionHandle`.
//! 2. **The frame.** [`present_once`] is the desktop host's present bridge in three
//!    calls: `CadSession::tick` (host pass, metrics, view sync, scene preparation)
//!    → `RenderSessionHandle::apply_ready_updates` (publish a prepared scene
//!    revision to the GPU) → `render` → `CanvasPresenter::present_texture` (the
//!    existing blit, not a second one). A `render` that reports no frame is a real
//!    wait and is counted as one; it is never a presented frame.
//!
//! # One session, one canvas — enforced here
//!
//! [`State`] has the same shape the viewer session uses: `Idle` → `Starting` →
//! `Live`, with `Failed` for a start that never produced a session. [`begin_start`]
//! claims the slot before the (async) presenter exists, so two concurrent `start`
//! calls cannot build two presenters for one canvas, and `open_bytes` **replaces the
//! document in the live session** instead of building a second one.
//!
//! # The frame loop is the host's
//!
//! Nothing here starts a timer: `frame()` is one explicit step, meant to be called
//! from the page's `requestAnimationFrame` loop (that is the whole loop). The
//! navigation exports (`resize`/`pan`/`zoom_at`/`fit_view`) each present one frame
//! after their step, so the current chrome — which predates `frame()` — keeps
//! repainting until the front-end switch lands.
//!
//! # This module is not the worker carrier
//!
//! The isolated carrier (`start_offscreen`/`open_bytes_offscreen`) still runs the
//! **viewer** session ([`crate::session`]) in the Worker, untouched by this flip:
//! it keeps its own status shape, its own `open` and its own camera-only
//! navigation, and it has **no** `invoke`/`probe_input`/`shell_*` surface (those
//! refuse with the explicit "no live CAD session" message there). Moving the worker
//! onto this session is the remaining half of ADR 0024 stage ⑧ and is recorded as
//! not done in `docs/handoff-archive/`.

#![allow(unused_imports, unused_macros)]
use std::cell::RefCell;

use cad_engine::render::{BackendPreference, RenderSessionHandle};
use cad_render_wgpu::canvas::CanvasPresenter;
use cad_ui_core::protocol::ProbeInput;
use cad_ui_core::session::{unsupported_status, CadStatus};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use crate::direct::{self, DirectReads, DirectSink};
use crate::live::{
    self, Failure, Live, LivePopups, Metrics, PresenterFacts, STEP_CANVAS, STEP_DEVICE,
    STEP_RENDER, STEP_STATE, STEP_UPLOAD, STEP_VIEWPORT, STEP_WEBGL2, SYNTHETIC_DWG,
    SYNTHETIC_LABEL,
};
use crate::shell;

thread_local! {
    /// The one page session (wasm is single-threaded).
    static STATE: RefCell<State> = const { RefCell::new(State::Idle) };
    /// The monotonic epoch of the request clock: `web_time::Instant` is
    /// `performance.now()` in the browser (`std::time` panics on this target).
    static CLOCK_EPOCH: web_time::Instant = web_time::Instant::now();
}

mod first_frame_attempts;
mod presenter_for;
pub(crate) use first_frame_attempts::{
    apply_vendor_representations, apply_vendor_semantics, begin_start, browser_clock,
    canvas_element, facts, fail_start, frame_step, heap_gauge, install_live, is_engaged,
    no_session, open_bytes_impl, present_once, reject, replace_document, set_document_ready,
    settle_first_frame, start_empty_impl, start_empty_session, start_impl, start_session,
    with_live, FrameStep, PageSession, State, FIRST_FRAME_ATTEMPTS,
};
pub(crate) use presenter_for::{
    apply_font_package_impl, document_failure, document_impl, empty_document, event_snapshot,
    event_snapshot_or_empty, fit_view_impl, frame_impl, invoke_impl, last_import_ms_impl,
    page_with_status, pan_impl, presenter_for, probe_input_impl, resize_impl, shell_aliases_impl,
    shell_command_impl, shell_commands_impl, shell_status_impl, status_impl, zoom_at_impl,
    STEP_FONTS,
};
