#![allow(unused_imports, unused_macros)]
use super::*;

/// The stable reason a native build has no canvas host.
///
/// This is a platform constraint, not a placeholder: presenting into a DOM
/// `<canvas>` requires a wasm module running in the page.
pub const NOT_IMPLEMENTED: &str =
    "web canvas host: NOT IMPLEMENTED on this target — build for wasm32-unknown-unknown";
/// The wasm module's **start function**: install the panic hook before any export
/// can run.
///
/// `#[wasm_bindgen(start)]` runs this from the generated `init()` (the bootstrap
/// awaits it), so a panic during module initialisation — the case that would
/// otherwise reach the DOM as a bare `unreachable` trap — is reported too. The
/// generated glue also emits it as a callable export; the chrome must not call it,
/// because the start section has already run it (installing the hook twice is
/// harmless but pointless).
///
/// The hook reports and lets the panic continue; it never aborts early, never
/// resumes and never turns a failed call into a success. See [`panic`].
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen(start)]
pub fn yacr_wasm_start() {
    panic::install_panic_hook();
}
/// Route a carrier-agnostic export to whichever carrier owns the session.
///
/// The page carrier is the real session ([`page`]); the worker carrier is the
/// viewer ([`session`]). They cannot both be live (see the module docs), so the
/// question "is the page carrier engaged" is the whole dispatch.
#[cfg(target_arch = "wasm32")]
pub(crate) fn carrier<T>(
    page_carrier: impl FnOnce() -> T,
    worker_carrier: impl FnOnce() -> T,
) -> T {
    if page::is_engaged() {
        page_carrier()
    } else {
        worker_carrier()
    }
}
/// Start the wasm CAD session on the **isolated carrier**: an `OffscreenCanvas`
/// transferred into this Worker.
///
/// This is the worker-side sibling of [`start`]: same viewer session, same
/// compiled-in synthetic fixture, same budgets and upload — only the carrier
/// differs. `canvas` must be an `OffscreenCanvas` this Worker owns, produced by the
/// page with `HtmlCanvasElement.transferControlToOffscreen()` and delivered with
/// `postMessage(message, [offscreen])`; the host must **not** keep using that canvas
/// (the transfer detaches it).
///
/// # Measured limits
///
/// - **Chromium 141**: works (WebGL2 on an `OffscreenCanvas` in a Worker).
/// - **WebKitGTK 2.52.6**: fails here with `step: "webgl2"` and the marker
///   `yacr: unsupported-runtime: webgl2`, because `getContext("webgl2")` returns
///   `null` for an `OffscreenCanvas` in a Worker on that engine. Worker rendering is
///   impossible there; the host must use the main-thread carrier ([`start`]) and
///   report `isolation=main-thread (no WebGL2 in worker)`.
///
/// Refused with `step: "isolation"` when called outside a Worker: a page-side
/// `OffscreenCanvas` session would be a second, competing owner of the single CAD
/// session. Query [`worker_capability`] first rather than attempting it.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn start_offscreen(
    canvas: web_sys::OffscreenCanvas,
    css_w: f64,
    css_h: f64,
    dpr: f64,
) -> Result<String, JsValue> {
    session::start_offscreen_impl(canvas, css_w, css_h, dpr).await
}
/// Open **caller-supplied DWG `bytes`** on the isolated carrier (worker-side
/// sibling of [`open_bytes`]).
///
/// Identical staged halves — geometry + budgets first, then replace — so a bad,
/// unsupported, empty or over-budget file leaves the Worker's live session (and its
/// canvas pixels) intact. `label`/`css_w`/`css_h`/`dpr` follow [`open_bytes`];
/// `canvas` and the isolation rule follow [`start_offscreen`].
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn open_bytes_offscreen(
    canvas: web_sys::OffscreenCanvas,
    label: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
    bytes: &[u8],
) -> Result<String, JsValue> {
    session::open_bytes_offscreen_impl(canvas, label, css_w, css_h, dpr, bytes).await
}
/// The capability report of the **current** JS context:
/// `{ok, isolation, reason, context, webgl2_in_worker}`.
///
/// Isolated worker rendering is a browser capability, and the measured engines
/// disagree (see the module docs): Chromium 141 gives WebGL2 on a worker-side
/// `OffscreenCanvas`, WebKitGTK 2.52.6 returns `null`. Called from the worker this
/// answers that question for real (`new OffscreenCanvas(1, 1).getContext("webgl2")`);
/// called from the page it reports `isolation: "main-thread"` with the reason that
/// the probe must run in a worker.
///
/// A host uses it to choose a carrier **before** creating any session: it must not
/// infer worker support from the presence of `OffscreenCanvas`/`transferControlToOffscreen`,
/// which both engines have.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn worker_capability() -> String {
    capability::report()
}
/// Native builds cannot start an isolated session (see the wasm-only
/// [`start_offscreen`]).
///
/// The canvas argument is `()` because there is no native `OffscreenCanvas` handle
/// to accept: this signature cannot be called into a success by construction, which
/// is the point — a native build has no Worker and no WebGL2 canvas.
#[cfg(not(target_arch = "wasm32"))]
pub fn start_offscreen(_canvas: (), _css_w: f64, _css_h: f64, _dpr: f64) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds cannot open a DWG on an isolated carrier (see
/// [`start_offscreen`] and [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn open_bytes_offscreen(
    _canvas: (),
    _label: &str,
    _css_w: f64,
    _css_h: f64,
    _dpr: f64,
    _bytes: &[u8],
) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds have no JS context to probe, so they report isolation lie-free:
/// `main-thread` (the only thing a native build could ever be) with the native
/// refusal as the reason. Never `worker`.
#[cfg(not(target_arch = "wasm32"))]
pub fn worker_capability() -> String {
    capability::Capability::new(capability::Context::Window, false).to_json()
}
/// Native builds have no JS context and therefore no way to receive the package
/// bytes; a native font package is the desktop `fonts/` directory, not this entry
/// point. Refused with the explicit NOT IMPLEMENTED diagnostic.
#[cfg(not(target_arch = "wasm32"))]
pub fn set_font_package(_catalog_json: &str, _files: ()) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Install the **font package** (`fonts.json` + the faces the page fetched) into
/// the wasm session.
///
/// `catalog_json` is the parsed-as-text content of the catalogue; `files`
/// is a plain JS object `{fileName: Uint8Array | ArrayBuffer}` (a `Map` with the
/// same keys/values is accepted too). The bytes are copied into the wasm heap and
/// validated before the package replaces whatever was installed: a bad or empty
/// catalogue, a zero-length file or a duplicate name is rejected with a message,
/// never installed as an empty success.
///
/// The package may be **partial**: the Web page fetches only the faces the open
/// drawing can use (its requested names plus the default and locale fallbacks), so
/// a catalogue face without bytes is not an error here. If a later plan selects
/// such a face, the load reports it as a named `ResourceMissing` row.
///
/// The Web carrier calls this **lazily, after a document is open** (nothing is
/// preloaded before `start`), then calls [`apply_font_package`] to install the
/// engine on the live session. Calling it before [`start`]/[`open_bytes`] still
/// works and makes the first open shape text directly.
///
/// Answers the JSON summary `{ok, catalog_entries, files, bytes}`.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn set_font_package(catalog_json: &str, files: JsValue) -> Result<String, JsValue> {
    let entries = js_font_package_entries(&files).map_err(|message| JsValue::from_str(&message))?;
    fonts::install_package(catalog_json, entries)
        .map(fonts::PackageSummary::to_json)
        .map_err(|message| JsValue::from_str(&message))
}
/// Re-run the session's shaping-font install from the package most recently
/// installed by [`set_font_package`].
///
/// This is the second half of the lazy Web font path. The page opens a document
/// without any package (so the open funnel records its honest
/// `unsupported-resources: fonts` diagnostic), asks `cad_fonts` what the drawing
/// needs, fetches those faces from the same-origin CDN, installs them with
/// [`set_font_package`] and then calls this to shape the **already open**
/// document. The document and the camera are untouched: only the shaping engine
/// is rebuilt, and one frame is presented so the re-shaped text reaches the
/// canvas.
///
/// Refused by name, never with a fake success:
///
/// * `font.package_missing` — no package has been installed on this wasm
///   instance (`set_font_package` was never called or was refused);
/// * `font.no_session` — no live page session to reinstall into (nothing is open,
///   or the start failed);
/// * `font.reinstall_failed` — the package was installed but the engine could not
///   be built (the underlying reason is included).
///
/// Answers the session status JSON (the same object [`status`] returns), so the
/// caller sees the real post-install resource state.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn apply_font_package() -> Result<String, JsValue> {
    page::apply_font_package_impl()
}
/// Native builds have no JS context and therefore no staged package to apply;
/// the same explicit NOT IMPLEMENTED refusal as [`set_font_package`].
#[cfg(not(target_arch = "wasm32"))]
pub fn apply_font_package() -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Read `{name: Uint8Array|ArrayBuffer}` (or the same `Map`) into owned bytes.
#[cfg(target_arch = "wasm32")]
pub(crate) fn js_font_package_entries(files: &JsValue) -> Result<Vec<(String, Vec<u8>)>, String> {
    if !files.is_object() {
        return Err("font package must be an object or Map of file names to bytes".to_string());
    }
    // A `Map` is iterable; a plain object is not. `try_iter` therefore tells the
    // two apart without guessing from a constructor name.
    if let Some(iter) = js_sys::try_iter(files)
        .map_err(|error| format!("font package is not iterable: {error:?}"))?
    {
        let mut out = Vec::new();
        for entry in iter {
            let entry = entry.map_err(|error| format!("font package entry: {error:?}"))?;
            let pair = js_sys::Array::from(&entry);
            let name = pair
                .get(0)
                .as_string()
                .ok_or_else(|| "font package keys must be strings".to_string())?;
            out.push((name, js_font_bytes(pair.get(1))?));
        }
        return Ok(out);
    }
    let entries = js_sys::Object::entries(files.unchecked_ref());
    let mut out = Vec::with_capacity(entries.length() as usize);
    for entry in entries.iter() {
        let pair = js_sys::Array::from(&entry);
        let name = pair
            .get(0)
            .as_string()
            .ok_or_else(|| "font package keys must be strings".to_string())?;
        out.push((name, js_font_bytes(pair.get(1))?));
    }
    Ok(out)
}
/// Copy a `Uint8Array`/`ArrayBuffer` value; anything else is refused by name.
#[cfg(target_arch = "wasm32")]
pub(crate) fn js_font_bytes(value: JsValue) -> Result<Vec<u8>, String> {
    if value.is_instance_of::<js_sys::Uint8Array>() {
        Ok(js_sys::Uint8Array::from(value).to_vec())
    } else if value.is_instance_of::<js_sys::ArrayBuffer>() {
        Ok(js_sys::Uint8Array::new(&value).to_vec())
    } else {
        Err("font package values must be Uint8Array or ArrayBuffer".to_string())
    }
}
/// Start the wasm CAD session on the compiled-in synthetic fixture and present the
/// first frame on `canvas_id`.
///
/// The session is the **real** desktop session ([`live`]): `cad-db` authority,
/// command router, the full wire vocabulary. `css_w`/`css_h` are the canvas's
/// CSS-pixel size and `dpr` its `devicePixelRatio`; the presenter is configured in
/// physical pixels (`CSS px × dpr`) and the session's canvas metrics are set from
/// the same measurement, so a fractional-DPI display is not blurred and a
/// canvas-local pointer coordinate is not scaled twice.
///
/// The ADR 0025 budgets run before the bytes are parsed. A first frame that the
/// engine has not prepared yet is reported as `waited` (see [`frame`]), never as a
/// presented frame.
///
/// Fails (and records the failure in [`status()`]) when the canvas is missing, when
/// no usable WebGL2 context can be created, when a budget refuses the fixture or
/// when the fixture cannot be imported. A second `start` on a live session is
/// refused: one canvas has exactly one presenter. Use [`open_bytes`] to open
/// another file.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn start(canvas_id: &str, css_w: f64, css_h: f64, dpr: f64) -> Result<String, JsValue> {
    page::start_impl(canvas_id, css_w, css_h, dpr).await
}
/// Start the wasm CAD session with **no document** (the production page carrier's
/// start page).
///
/// The React chrome calls this instead of [`start`]: a page that opens with no
/// file shows its start panel, exactly like the native carriers' `StartDocument::
/// Empty`. The session is fully built (canvas presenter, platform adapters, the
/// carrier archive), so the first [`open_bytes`] replaces the empty document in
/// place rather than building a second session. [`start`] keeps the compiled-in
/// fixture for the standalone smoke harness.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn start_empty(
    canvas_id: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
) -> Result<String, JsValue> {
    page::start_empty_impl(canvas_id, css_w, css_h, dpr).await
}
/// Open **caller-supplied DWG `bytes`** as the session document and present the
/// first frame on `canvas_id`.
///
/// `label` is the source file name shown by the host (`status()`/`document()` report
/// it); it must not be empty. `css_w`/`css_h`/`dpr` follow [`start`].
///
/// A live session **replaces its document in place** (the desktop open path:
/// `CadSession::open_bytes` → `HostCore::deliver_external_open`), so the device, the
/// presenter, the platform adapters and the import counter survive. Both budgets run
/// first, and a failure — an import refusal, a budget refusal — is reported
/// **without** disturbing the live session: the open document keeps its pixels and
/// stays navigable. With no session yet, this builds one exactly like [`start`].
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub async fn open_bytes(
    canvas_id: &str,
    label: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
    bytes: &[u8],
) -> Result<String, JsValue> {
    page::open_bytes_impl(canvas_id, label, css_w, css_h, dpr, bytes).await
}
/// **One frame step** on the live page session.
///
/// The host calls this from its `requestAnimationFrame` loop (that is the whole
/// loop; nothing inside wasm runs a timer): the session ticks (host pass, metrics,
/// view sync, scene preparation), the prepared scene revision is published to the
/// GPU, the frame is rendered and blitted onto the canvas.
///
/// Answers `{ok, presented, frames, waited, ticks, canvasFrames}`. `presented` is
/// `false` when `render` reported no frame — a real wait for a scene that is not
/// committed yet, counted in `waited`, **never** a presented frame.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn frame() -> Result<String, JsValue> {
    page::frame_impl()
}
/// Reconfigure the canvas for a new CSS size / device pixel ratio, set the session's
/// canvas metrics, and present a fresh frame at the new physical size.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn resize(css_w: f64, css_h: f64, dpr: f64) -> Result<String, JsValue> {
    carrier(
        || page::resize_impl(css_w, css_h, dpr),
        || session::resize_impl(css_w, css_h, dpr),
    )
}
/// Zoom about a canvas-local CSS-pixel cursor, then present immediately.
///
/// `factor > 1` zooms in. On the page carrier this is **one wheel event** through
/// the session's own input path (`handle_input`), synthesized from the factor with
/// the host's `1 + delta × 0.0015` rule, so the world point under the cursor stays
/// under it. A factor the host would clamp (`0.2..=5.0`) is refused instead of
/// applied approximately.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn zoom_at(factor: f64, x: f64, y: f64) -> Result<String, JsValue> {
    carrier(
        || page::zoom_at_impl(factor, x, y),
        || session::zoom_at_impl(factor, x, y),
    )
}
/// Pan the view by a CSS-pixel pointer delta, then present immediately.
///
/// The delta is a **screen** delta (x right, y down). On the page carrier it is the
/// **middle-button drag** the desktop host pans with: the press is retained across
/// calls (anchored at the viewport centre) and the accumulated delta is moved, so
/// the pan is exact and no pixel is lost to the drag threshold. The gesture ends at
/// the next non-pan interaction (`probe_input`, a command, a resize).
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn pan(dx: f64, dy: f64) -> Result<String, JsValue> {
    carrier(|| page::pan_impl(dx, dy), || session::pan_impl(dx, dy))
}
/// Refit the camera to the drawing extents, then present.
///
/// On the page carrier this is the `FIT` selector through the **real** router
/// (`CadSession::command("FIT")`) — the same fit the desktop `FIT` button runs. It
/// fails explicitly when the session holds no drawing; never a silent no-op that
/// would look like a refit.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn fit_view() -> Result<String, JsValue> {
    carrier(|| page::fit_view_impl(), || session::fit_view_impl())
}
/// The JSON status object of the current session (or of the last failure).
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn status() -> String {
    carrier(|| page::status_impl(), || session::status_impl())
}
/// The JSON summary of the open document.
///
/// Page carrier: `{ok, label, bytes, entityCount, batches, draws, presented, frames,
/// importCount, import_ms, wasm_heap_bytes, heap_after_open, db_retained}` — the
/// session's own facts, with `db_retained: true` because the real session keeps the
/// document (`draws` is `null`: the engine does not publish a draw count here).
///
/// With no live session it is `ok: false` with null/zero values — never a made-up
/// file.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn document() -> String {
    carrier(|| page::document_impl(), || session::document_impl())
}
