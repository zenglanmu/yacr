//! Browser host: the **real CAD session + WebGL2 canvas** of the `dom-canvas`
//! runtime path (ADR 0024, `surfaceMode: dom-canvas`).
//!
//! This crate owns one CAD session **inside wasm**: `cad_ui_core::session::CadSession`
//! — the same owner-thread session the native hosts drive, with the real `cad-db`
//! authority and the real command router — presenting through
//! [`cad_render_wgpu::canvas::CanvasPresenter`]. It is not a second rendering
//! mechanism next to the native presenter, and it is not a second document next to
//! the chrome: the WebView/native shell owns window lifetime, i18n and the
//! admission policy, and must **not** hold a CAD session or a copy of the document
//! (ADR 0024 D2, `AGENTS.md` iron rule 8).
//!
//! # One session, two carriers
//!
//! | entry point | canvas | runs in | session |
//! |---|---|---|---|
//! | [`start`] / [`open_bytes`] | the page's `<canvas id=...>` | the page's main thread | **the real [`CadSession`]** ([`live`] + [`page`]) |
//! | [`start_offscreen`] / [`open_bytes_offscreen`] | an `OffscreenCanvas` transferred with `transferControlToOffscreen()` | a **Worker** | the viewer ([`session`]), unchanged |
//!
//! The **page** carrier is the production flip of ADR 0024 stage ⑧: it applies the
//! ADR 0025 budgets, keeps the database (it is the authority), answers the whole
//! desktop wire vocabulary ([`direct::invoke`]) and runs the real input path. The
//! **worker** carrier still runs the older viewer session — camera-only navigation
//! over a released database — and is deliberately untouched by this change; it has
//! no `invoke`/`probe_input`/`shell_*` surface yet (those refuse explicitly). Moving
//! it onto the real session is the remaining half of stage ⑧ (`docs/handoff-archive/`).
//!
//! ## Measured capability split (2026-10-24)
//!
//! Worker-side rendering is a **browser capability**, and the two engines this
//! project targets disagree:
//!
//! - **Chromium 141** — WebGL2 **works** inside a dedicated Worker on an
//!   `OffscreenCanvas` transferred with `transferControlToOffscreen()` (verified:
//!   ANGLE/Intel adapter, clear + `readPixels` correct).
//! - **WebKitGTK 2.52.6** — `OffscreenCanvas.getContext("webgl2")` in a Worker
//!   returns **`null`** (verified). **WebKitGTK cannot do worker rendering at all**;
//!   it is not a tuning or a fallback problem. [`start_offscreen`] therefore fails
//!   with the explicit `webgl2` refusal (marker `yacr: unsupported-runtime: webgl2`)
//!   instead of painting a blank canvas.
//!
//! [`worker_capability`] is how a host learns this *before* choosing A carrier: it
//! returns `{ok, isolation, reason, context, webgl2_in_worker}`, so the page can
//! state `isolation=main-thread (no WebGL2 in worker)` on WebKitGTK and run isolated
//! on Chromium. A host must never guess isolation from a feature sniff
//! (`OffscreenCanvas` exists on both engines).
//!
//! ## Single owner, enforced
//!
//! A canvas has exactly one session and a wasm instance has exactly one of them:
//! [`start`] claims the page slot before the (async) presenter exists and refuses a
//! second start, [`open_bytes`] **replaces the document in place**
//! (`CadSession::open_bytes` → the host's own `deliver_external_open`), and
//! `start_offscreen` is refused outside a Worker so a page-side `OffscreenCanvas`
//! session can never compete with the page's own. The two carriers cannot both be
//! live: the page path needs a page `<canvas>` (absent in a Worker) and the worker
//! path needs an `OffscreenCanvas` in a Worker.
//!
//! # Exported API (the contract the hosts are wired against)
//!
//! ```text
//! start(canvas_id, css_w, css_h, dpr)                       -> JSON status (async, synthetic smoke fixture)
//! start_empty(canvas_id, css_w, css_h, dpr)                 -> JSON status (async, start page / no document)
//! set_font_package(catalog_json, files)                     -> JSON summary (lazy, after an open)
//! apply_font_package()                                      -> JSON status (lazy, reinstalls on the live session)
//! open_bytes(canvas_id, label, css_w, css_h, dpr, bytes)    -> JSON status (async)
//! frame()                                                   -> JSON frame line
//! resize(css_w, css_h, dpr)                                 -> JSON status
//! zoom_at(factor, x, y)                                     -> JSON status (CSS px)
//! pan(dx, dy)                                               -> JSON status (CSS px)
//! fit_view()                                                -> JSON status
//! status()                                                  -> JSON status
//! document()                                                -> JSON document summary
//! last_import_ms()                                          -> f64 milliseconds
//! probe_input(args_json)                                    -> JSON pointer acknowledgement
//! invoke(name, args_json) -> {"ok":true,"value":…} | {"ok":false,"error":…}
//! shell_status()                                            -> JSON `cad_status` snapshot
//! shell_commands()                                          -> JSON array of command names
//! shell_aliases()                                           -> JSON array of `{alias, command}` rows
//! shell_command(name)                                       -> `{"accepted":true}` or a refusal
//! vendor_records(token)                                     -> binary ABI v1 records frame
//! vendor_apply(token, generation, payload_b64, semantics_b64?) -> JSON `VendorAck` (flushes the pass)
//! vendor_status()                                           -> JSON `VendorStatus`
//! start_offscreen(canvas, css_w, css_h, dpr)                -> JSON status (async, Worker only)
//! open_bytes_offscreen(canvas, label, css_w, css_h, dpr, bytes) -> JSON status (async, Worker only)
//! worker_capability()                                       -> JSON capability report
//! ```
//!
//! `resize`/`zoom_at`/`pan`/`fit_view`/`status`/`document`/`last_import_ms` are
//! **carrier-agnostic**: they act on whichever carrier owns the session, so the page
//! and the Worker call exactly the same exports. Only the *opening* calls differ,
//! because only they need a canvas handle.
//!
//! # The frame loop is the host's, not wasm's
//!
//! [`frame`] is **one** explicit step (tick → publish the prepared scene → render →
//! blit on the canvas). The host calls it from `requestAnimationFrame`; nothing
//! inside wasm starts a timer. The navigation exports present one frame themselves,
//! so a chrome that predates [`frame`] (the current one) keeps repainting during a
//! pan or a zoom.
//!
//! # Failure vocabulary (stable)
//!
//! Every canvas export rejects with `Err(JsValue)` whose text is `step: message`,
//! and the status carries the same `step`/`error`:
//!
//! - `import` — the importer rejected the bytes; the message is the importer's own
//!   diagnostic, prefixed with the file label.
//! - `webgl2` — no usable WebGL2 context/surface (carries the refusal marker
//!   `yacr: unsupported-runtime: webgl2`, which the host turns into exit code 6).
//!   This includes the measured WebKitGTK worker case.
//! - `isolation` — `start_offscreen`/`open_bytes_offscreen` was called outside a
//!   Worker, i.e. where it would be a second owner of the single session.
//! - `canvas-element` — the page has no such element / it is not a `<canvas>`.
//! - `viewport` — the CSS size / `devicePixelRatio` is not usable.
//! - `budget` — a **named memory budget** refused the input (see [`budget`]): the
//!   file is larger than [`budget::MAX_INPUT_BYTES`], or the wasm heap already
//!   exceeds [`budget::MAX_WASM_HEAP_BYTES`] before another document is installed.
//!   The message names the budget, its limit and the measured value, and the status
//!   carries a structured `budget: {name, limit_bytes, measured_bytes}`. The open
//!   document stays intact and navigable — a refusal is never a blank canvas and
//!   never a silent degradation.
//! - `input` — a pointer/command step the session refused (an unsupported button, a
//!   stale metrics revision, the modal popup gate).
//! - `state` — there is no live session for the call.
//! - `font` — [`apply_font_package`] had no package (`font.package_missing`), no
//!   live session (`font.no_session`) or could not build the engine
//!   (`font.reinstall_failed`).
//!
//! [`open_bytes`] applies both budgets **before** the bytes reach the importer and
//! replaces the document in place, so a bad/unsupported/over-budget file leaves the
//! open document, its pixels and its camera exactly as they were.
//!
//! # Measurement surfaces (evidence, not performance claims)
//!
//! - `last_import_ms()` — the last completed build/import, measured with the
//!   session's injected `web_time` clock (never `std::time` on this target).
//! - `wasm_heap_bytes` — the module's own `WebAssembly.Memory` byte length at the
//!   time of the call. It is the **wasm heap**, not process RSS, and it is a
//!   high-water mark (wasm memory never shrinks).
//! - `heap_after_open` — the same measurement taken when an open completed; with
//!   [`live::DB_RETAINED`] `true` it includes the retained database, which is the
//!   number that separates this carrier from the viewer's released one.
//! - `batches` — the prepared scene's resident batch count; `draws` is `null` (the
//!   session's engine owns the draw submission count and does not publish it here).
//!
//! # Honest limits (2026-10-28, this lane)
//!
//! - **Bytes in, one file.** `open_bytes` takes the DWG bytes from the caller; there
//!   is no filesystem in wasm and no reading of a path. Import, proxy and resource
//!   decoding are exactly what `cad-connector-acadrust` does on this target.
//! - **WebGL2 only.** Neither target runtime exposes `navigator.gpu`, so the
//!   presenter requests `Backends::GL`. A missing/broken WebGL2 context is an
//!   explicit refusal, never a blank canvas.
//! - **The carrier advertises the host-side operations it really performs**
//!   ([`platform::BROWSER_CAPABILITIES`]): `canSave`/`canPlot` are `true` because
//!   the session performs both exports and owns the browser download
//!   ([`download`]); `canNew` is `true` because the session installs a blank
//!   document locally, with no picker and no filesystem; `canOpen` is `false`
//!   because a browser has no session-drivable picker — opening is the
//!   transport's command (the page's file picker), which lifts `canOpen` itself
//!   and delivers bytes through [`open_bytes`].
//! - **Shaping fonts are fetched lazily from the CDN; images have no decoder.**
//!   Nothing is preloaded: after a document opens, the page reads `cad_fonts`
//!   (`requested`/`textNeeded`), fetches only the catalogue entries the drawing
//!   can use from the project's Pages CDN (same-origin `fonts/`), installs them
//!   with [`set_font_package`] and re-runs the install on the live session with
//!   [`apply_font_package`]. Until that finishes — or when the CDN is unreachable
//!   — a drawing that requests a face still opens, and the resource install is
//!   reported as a non-fatal `unsupported-resources: fonts` diagnostic
//!   ([`platform`]); its text is drawn unshaped, never silently claimed. Raster
//!   images are still not decoded.
//! - **The worker carrier is still the viewer.** It has no wire surface
//!   (`invoke`/`probe_input`/`shell_*` refuse there), its status keeps the viewer's
//!   fields, and it still releases the database after the display build.
//! - **No browser run in this file's docs.** The runtime evidence for the flip is
//!   `docs/validation-dom-canvas-flip-2026-10-28.md` (headless Chromium,
//!   SwiftShader: layout/DOM/IPC evidence, **not** GPU, pixel-correctness or
//!   performance acceptance), and the host-side acceptance is `cargo test -p
//!   app-web` — a real session, no GPU, no DOM.

#![allow(unused_imports, unused_macros)]
#![recursion_limit = "256"]
/// Named memory budgets (ADR 0025), applied by the production session.
///
/// Target-independent (no `web-sys`, no `wgpu`, no CAD type) so its arithmetic is
/// unit-tested on the host, not only observable as a dead module in a browser.
pub mod budget;

/// The browser **read-only viewer** (the deployed `viewer` feature).
#[cfg(feature = "viewer")]
pub mod viewer;
#[cfg(all(feature = "viewer", target_arch = "wasm32"))]
pub use viewer::wasm::*;

/// **Wasm panic reporting**: a Rust panic in this module becomes a structured JSON
/// report (`{message, location?, stack?}`) the React chrome can show, instead of
/// only a `RuntimeError: unreachable` wasm trap.
///
/// The formatter ([`panic::panic_report_json`]) is target-independent, so the exact
/// payload is asserted by `cargo test -p app-web` on the host; the hook install is
/// wasm-only and runs from the module start function `yacr_wasm_start` before any
/// session export. Read the module docs for the delivery order
/// (`__yacr_report_panic` → `__YACR_PANIC_LOG__` → console) and for why the panic
/// still traps afterwards.
pub mod panic;

/// The camera arithmetic of the **viewer** carrier's open and `FIT` selector.
///
/// Target-independent on purpose (no DOM, no GPU, no session state). The production
/// page carrier does not use it: its fit and its zoom steps are the real session's
/// (`CadSession::command("FIT")`, the same rule the desktop hosts run).
pub mod view;

/// The four platform contracts the browser supplies to the shared desktop CAD
/// session, plus the bytes-based entry it is built with.
///
/// Target-independent on purpose (no DOM, no wgpu, no session state): every refusal
/// and every honest absence (no filesystem for reading, non-persistent config,
/// unmapped surface, no font/image package) is asserted by `cargo test -p app-web`
/// on the host. See [`platform`] for the capability table and the honest limits.
#[cfg(feature = "full-session")]
pub mod platform;

/// The **font package** the browser carrier receives from the page: an in-memory
/// [`cad_platform::fonts::MemoryFontLoader`] plus the synchronous engine build
/// `HostResources::install_fonts` needs.
///
/// Fonts are **not** bundled and **not** preloaded: after a document opens, the
/// page asks `cad_fonts` what the drawing needs, fetches those catalogue entries
/// from the project's Pages CDN (same-origin `fonts/`), installs them through
/// [`set_font_package`], and calls [`apply_font_package`] to re-run the install on
/// the live session. The package may be partial; a catalog face without bytes is
/// reported as a named `ResourceMissing` row when planned. Its slot is a
/// thread-local (one wasm instance, one owner thread) and a refused package never
/// replaces a good one. Target-independent so `cargo test -p app-web` drives it on
/// the host; the JS fetch lives in `scripts/build-canvas-wasm.sh` and
/// `web/main.js`.
pub mod fonts;

/// The browser [`platform::PlatformFiles`]: **save/plot become real downloads**.
///
/// `begin_save` synthesizes a `download://<seq>/<name>` target the session exports
/// into (a fresh handle per call: a browser download never replaces a file in
/// place) and `write_atomic` publishes those bytes through a
/// [`download::DownloadSink`]. `SAVE` therefore writes the native `.ymodel`
/// container through [`ymodel_archive`], and `PLOT`/`EXPORT` write their own
/// formats the same way. The wasm32 sink is a synchronous `Blob` +
/// `<a download>` click (same user gesture as the SAVE/PLOT click); the
/// host-target sink records name+bytes so the contract is asserted by
/// `cargo test -p app-web` without a browser. Open is **not** part of this
/// adapter: the page's file picker owns selection and the bytes arrive through
/// the session's `open_bytes` entry.
#[cfg(feature = "full-session")]
pub mod download;

/// The `dom-canvas` carrier's native `.ymodel` archive adapter
/// ([`ymodel_archive::ZipArchive`] over `cad-store-zip`).
///
/// Only an `apps/app-*` carrier may link the container crate
/// (`scripts/check-architecture.py`), so this is the wasm side of ADR-0037 D16:
/// a page upload that is a `.ymodel` decodes through the real store, and `SAVE`
/// encodes the same container in memory for the browser download. No filesystem,
/// no temp file, no `.bak`: the carrier has nothing durable to replace.
pub mod ymodel_archive;

/// Which isolation a browser can actually deliver (`worker_capability()`).
///
/// Target-independent model ([`capability::Capability`]) plus a wasm-only probe, so
/// the decision matrix (Chromium 141 vs WebKitGTK 2.52.6) is unit tested on the
/// host.
pub mod capability;

/// The cad-event transport (`cad_subscribe`, per-export flush).
#[cfg(feature = "full-session")]
pub mod events;

/// The **`dom-canvas` vendor pass**: the carrier-neutral
/// [`cad_ui_core::session::vendor::VendorStore`] behind the three
/// `cad_vendor_*` commands, plus the staging call the open path makes.
///
/// Target-independent on purpose (no DOM, no GPU, no `wasm-bindgen` type in the
/// state): the token/framing rules are the shared ones the native hosts drive, and
/// their `vendor.*` refusals are asserted by `cargo test -p app-web` on the host.
/// The three wasm exports are the only target-specific half.
#[cfg(feature = "full-session")]
pub mod vendor;

/// The **host-agnostic shell surface**: `shell_status`/`shell_commands`/
/// `shell_aliases`/`shell_command`, i.e. the `cad_status` snapshot and command
/// vocabulary the shared React chrome (`apps/desktop-ui`) polls, served without
/// Tauri IPC.
///
/// Target-independent on purpose: the status is the session's own
/// `CadStatus` snapshot plus the four carrier keys, so its exact wire shape is
/// asserted by host unit tests against a real session rather than only in a
/// browser. Read the module docs for the per-field table.
#[cfg(feature = "full-session")]
pub mod shell;

/// **The production `dom-canvas` session** (`CadSession` behind the canvas
/// exports): budgets, document replacement, input synthesis, the popup gate and
/// both status projections.
///
/// Target-independent on purpose — the session state and every rule are plain Rust
/// over `cad-host`/`cad-ui-core`, so the acceptance of the flip runs as
/// `cargo test -p app-web` on the host. The pixel half (device, render, blit) is
/// [`page`], which is wasm-only. Read [`live`] for the two things the real session
/// changes (retained database, in-place replacement) and for where the budgets
/// apply.
#[cfg(feature = "full-session")]
pub mod live;

/// **The `dom-canvas` transport**: one `invoke(name, args_json)` entry over the
/// shared command semantics (`cad_ui_core::session::wire`).
///
/// The desktop hosts serve the chrome through Tauri IPC; a browser has none, so the
/// same JS call is served in-process. This module decodes the same arguments into
/// the same typed values and calls the *same* `wire::*` function per command, so a
/// name, an argument or a refusal cannot differ between host transports.
/// Target-independent on purpose: the dispatch table and the equivalence matrix are
/// asserted by `cargo test -p app-web`.
#[cfg(feature = "full-session")]
pub mod direct;

#[cfg(all(feature = "full-session", target_arch = "wasm32"))]
mod page;

#[cfg(all(feature = "full-session", target_arch = "wasm32"))]
mod session;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

#[cfg(all(test, not(target_arch = "wasm32")))]
mod connector_tests;

#[cfg(all(feature = "full-session", test, not(target_arch = "wasm32")))]
mod native_tests {
    //! The honesty rule of the native target: every browser-only export refuses
    //! with the explicit NOT IMPLEMENTED diagnostic, and the **pure** answers keep
    //! their honest value instead of refusing.

    use super::*;

    #[test]
    fn every_browser_only_export_refuses_explicitly() {
        assert_eq!(
            start("cad-canvas", 800.0, 600.0, 1.0).unwrap_err(),
            NOT_IMPLEMENTED
        );
        assert_eq!(
            open_bytes("cad-canvas", "a.dwg", 800.0, 600.0, 1.0, b"x").unwrap_err(),
            NOT_IMPLEMENTED
        );
        assert_eq!(frame().unwrap_err(), NOT_IMPLEMENTED);
        assert_eq!(resize(800.0, 600.0, 1.0).unwrap_err(), NOT_IMPLEMENTED);
        assert_eq!(zoom_at(1.25, 1.0, 2.0).unwrap_err(), NOT_IMPLEMENTED);
        assert_eq!(pan(3.0, 4.0).unwrap_err(), NOT_IMPLEMENTED);
        assert_eq!(fit_view().unwrap_err(), NOT_IMPLEMENTED);
        assert_eq!(probe_input("{}").unwrap_err(), NOT_IMPLEMENTED);
        assert_eq!(status(), NOT_IMPLEMENTED);
        assert_eq!(document(), NOT_IMPLEMENTED);
        assert_eq!(last_import_ms(), -1.0);
        assert_eq!(
            start_offscreen((), 800.0, 600.0, 1.0).unwrap_err(),
            NOT_IMPLEMENTED
        );
        assert_eq!(set_font_package("[]", ()).unwrap_err(), NOT_IMPLEMENTED);
        assert_eq!(apply_font_package().unwrap_err(), NOT_IMPLEMENTED);
    }

    #[test]
    fn the_pure_answers_stay_honest_instead_of_refusing() {
        // The isolation report is a real answer on any target.
        let capability: serde_json::Value =
            serde_json::from_str(&worker_capability()).expect("valid JSON");
        assert_eq!(capability["isolation"], serde_json::json!("main-thread"));
        // The vocabulary and the status are properties of the carrier, not of the
        // target: `cargo test -p app-web` asserts their exact shape.
        assert!(shell::commands_json().starts_with('['));
        assert!(shell::aliases_json().starts_with('['));
    }
}
#[cfg(feature = "full-session")]
#[path = "lib/lib_last_import_ms.rs"]
mod lib_last_import_ms;
#[cfg(feature = "full-session")]
#[path = "lib/lib_not_implemented.rs"]
mod lib_not_implemented;
#[cfg(all(feature = "full-session", not(target_arch = "wasm32")))]
pub use lib_last_import_ms::{
    document, fit_view, frame, last_import_ms, open_bytes, pan, probe_input, resize, shell_aliases,
    shell_command, shell_commands, shell_status, start, start_empty, status, zoom_at,
};
#[cfg(all(feature = "full-session", target_arch = "wasm32"))]
pub use lib_last_import_ms::{
    last_import_ms, probe_input, shell_aliases, shell_command, shell_commands, shell_status,
};
#[cfg(feature = "full-session")]
pub use lib_not_implemented::NOT_IMPLEMENTED;
#[cfg(all(feature = "full-session", target_arch = "wasm32"))]
pub use lib_not_implemented::{
    apply_font_package, document, fit_view, frame, open_bytes, open_bytes_offscreen, pan, resize,
    set_font_package, start, start_empty, start_offscreen, status, worker_capability,
    yacr_wasm_start, zoom_at,
};
#[cfg(all(feature = "full-session", not(target_arch = "wasm32")))]
pub use lib_not_implemented::{
    apply_font_package, open_bytes_offscreen, set_font_package, start_offscreen, worker_capability,
};
#[cfg(all(feature = "full-session", target_arch = "wasm32"))]
pub(crate) use lib_not_implemented::{carrier, js_font_bytes, js_font_package_entries};
