//! **The production `dom-canvas` session**: the real desktop `CadSession` behind
//! the canvas exports (ADR 0024 stage ⑧, the production flip).
//!
//! Until this module existed the `dom-canvas` carriers ran a *viewer* session
//! (`crate::session`): import → scene → its own `Renderer`, then camera-only
//! navigation, a released database and no command router. This module replaces
//! that on the **page** carrier with the session the native hosts drive —
//! `cad_ui_core::session::CadSession` over [`BrowserPlatform`] — so one document
//! authority (`cad-db`), one command router and one wire vocabulary serve every
//! carrier.
//!
//! Everything here is **target-independent on purpose** (no `web-sys`, no wgpu, no
//! `CanvasPresenter`): the platform contracts, the budgets, the document
//! replacement, the input synthesis, the popup gate and both status projections
//! are plain Rust over `cad-host`/`cad-ui-core`, so the acceptance for this flip is
//! asserted by `cargo test -p app-web` on the host. What a host test cannot reach is
//! the pixel half — the device, `render` and the canvas blit — which lives in
//! [`crate::page`] (wasm-only) and is evidenced by the browser run
//! (`docs/validation-dom-canvas-flip-2026-10-28.md`).
//!
//! # What changed for the caller (same exports, different session)
//!
//! | export | before (viewer) | now (real session) |
//! |---|---|---|
//! | `start` / `open_bytes` | import + build + upload + present in one call | build/replace the real session, apply the ADR 0025 budgets, one bounded first-frame attempt |
//! | `resize` | presenter + camera | presenter **and** `set_canvas_metrics` (the session's own metric revision) |
//! | `pan` / `zoom_at` | camera only | synthesized `ProbeInput`s through `CadSession::handle_input`, then one frame |
//! | `status` / `document` | viewer facts | `CadSession::snapshot` + the documented canvas facts |
//! | `shell_status`/`shell_commands`/`shell_aliases`/`shell_command` | three selectors | the full router vocabulary (`admissible_names()`), executed by the session |
//! | `invoke` | spike, feature-gated | production, all 20 wire commands |
//!
//! # The two things a real session changes about an open
//!
//! 1. **The database is retained.** The viewer released it after the display build
//!    ([`crate::budget::DB_RETAINED`] is `false`, and stays `false` for the worker
//!    carrier). The real session *is* the document authority, so
//!    [`DB_RETAINED`] is `true` here and the status says so. That is the whole
//!    point (commands, selection, layers, entity counts) and it is also the reason
//!    the wasm heap stays higher than the viewer's.
//! 2. **An open is a document replacement, not a rebuild**
//!    ([`CadSession::open_bytes`](cad_ui_core::session::CadSession::open_bytes) →
//!    `HostCore::deliver_external_open`). The device, the presenter, the platform
//!    adapters and the import counter survive, which is what the desktop hosts do
//!    and what makes `importCount` grow on a second open.
//!
//! # Where the budgets apply, and why the heap check moved
//!
//! ADR 0025's two budgets are applied **before** the bytes are parsed or
//! installed, with the viewer's own limits and refusal shape
//! ([`crate::budget`]):
//!
//! * [`budget::check_input_bytes`] before the copy/parse (64 MiB);
//! * [`budget::check_heap_after_build`] on the **heap this module already holds**
//!   before another document is installed (3 GiB), because the carrier cannot undo
//!   an install: `deliver_external_open` is the host's atomic document
//!   replacement, so a refusal *after* it would leave an over-budget document open
//!   while reporting a refusal. That is the honest difference from the viewer,
//!   which owned the build and could drop its freshly built scene inside the
//!   refusal.
//!
//! The heap is measured once more **after** the install and published
//! (`heap_after_open`) together with an explicit `over_budget` block when the
//! retained session ended up above the cap. Nothing is raised silently: the limit
//! and the measurement are both in the status.
//!
//! # Honest limits of this module
//!
//! * **One session, one canvas** is enforced by [`crate::page`]'s registry, not
//!   here; [`Live`] is just the owned state.
//! * **No pixels.** `render`/`present` are the caller's
//!   ([`crate::page::present_once`]).
//! * **No filesystem for reading and no durable config**: the browser contracts,
//!   see [`crate::platform`]. The committed font package is real when the page
//!   staged it ([`crate::fonts`]); save/plot are the other exception: the session
//!   performs both exports and [`crate::download`] turns them into real browser
//!   downloads.

#![allow(unused_imports, unused_macros)]
use std::cell::RefCell;
use std::rc::Rc;

use cad_engine::render::RenderSessionHandle;
use cad_host::{HostOptions, RequestClock, StartDocument};
use cad_ui_core::popup::{self as popup_state, PopupAck, PopupGate, PopupOps, TextEditPayload};
use cad_ui_core::session::wire::PopupTarget;
use cad_ui_core::session::{BytesDocument, CadPopup, CadSession, CadStatus, CadTool};
use cad_ui_core::shell::projected_popup;
/// Input synthesis for `pan`/`zoom_at` (see the module docs).
pub mod input;

/// The shared refusal of the modal gate (ADR-0021 D2), re-exported so both
/// carriers use one word.
pub use cad_ui_core::shell::POPUP_MODAL_OPEN;
use serde_json::{json, Value};

use crate::budget::{self, BudgetRefusal};
use crate::platform::{BrowserPlatform, BROWSER_CAPABILITIES};

mod db_retained;
mod install;
mod options;
#[cfg(test)]
pub(crate) mod tests;
#[cfg(target_arch = "wasm32")]
pub(crate) use db_retained::install_mesh_modeler;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use db_retained::install_mesh_modeler;
pub use db_retained::{
    budget_json, Failure, Live, Metrics, DB_RETAINED, STEP_BUDGET, STEP_CANVAS, STEP_DEVICE,
    STEP_IMPORT, STEP_INPUT, STEP_NAVIGATION, STEP_PRESENT, STEP_RENDER, STEP_STATE, STEP_UPLOAD,
    STEP_VIEWPORT, STEP_WEBGL2, SYNTHETIC_DWG, SYNTHETIC_LABEL, WEBGL2_MARKER,
};
pub(crate) use install::{over_budget, tool_key};
pub use options::{failure_status_json, LivePopups, PopupSlot, PresenterFacts};
pub(crate) use options::{options, SessionPopupOps};
