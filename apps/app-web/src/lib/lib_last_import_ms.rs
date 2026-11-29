#![allow(unused_imports, unused_macros)]
use super::*;

/// Build/import (page carrier) or import + build + upload (viewer) of the last
/// completed open, in milliseconds.
///
/// Negative until one open has completed (no default or estimated number). This is
/// a measurement surface for the evidence run, not a performance claim.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn last_import_ms() -> f64 {
    carrier(
        || page::last_import_ms_impl(),
        || session::last_import_ms_impl(),
    )
}
/// Feed **one wire pointer input** to the live page session.
///
/// `args_json` is the same `ProbeInput` object the desktop `probe_input` IPC carries
/// (`{sequence, kind, x, y, dx, dy, width, height, dpr, button, shift}`), and the
/// effect is the session's own `handle_input` — the single input seam every carrier
/// uses. `kind` is one of `pointer_down`/`pointer_move`/`pointer_up`/
/// `pointer_cancel`/`wheel`/`resize`/`blur`/`pointer_leave`.
///
/// Answers `{ok, accepted, sequence, kind}`; a refusal is an answer with
/// `accepted: false` and a stable `reason` (the modal popup gate refuses every CAD
/// interaction by name, ADR-0021 D2). An argument object that is not a `ProbeInput`
/// rejects instead: that is a transport error, not a session verdict.
///
/// The worker carrier has no input surface of its own: there this refuses with the
/// explicit "no live CAD session on this carrier" message.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn probe_input(args_json: &str) -> Result<String, JsValue> {
    page::probe_input_impl(args_json)
}
/// Native builds cannot run the browser canvas host; this is a platform
/// constraint, not a placeholder (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn start(_canvas_id: &str, _css_w: f64, _css_h: f64, _dpr: f64) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds cannot run the browser canvas host (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn start_empty(
    _canvas_id: &str,
    _css_w: f64,
    _css_h: f64,
    _dpr: f64,
) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds cannot open a DWG into a DOM canvas (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn open_bytes(
    _canvas_id: &str,
    _label: &str,
    _css_w: f64,
    _css_h: f64,
    _dpr: f64,
    _bytes: &[u8],
) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds have no frame loop (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn frame() -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds cannot resize a DOM canvas (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn resize(_css_w: f64, _css_h: f64, _dpr: f64) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds cannot zoom a DOM canvas (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn zoom_at(_factor: f64, _x: f64, _y: f64) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds cannot pan a DOM canvas (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn pan(_dx: f64, _dy: f64) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds cannot refit a DOM canvas (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn fit_view() -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}
/// Native builds have no session to report on (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn status() -> String {
    NOT_IMPLEMENTED.to_string()
}
/// Native builds have no document (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn document() -> String {
    NOT_IMPLEMENTED.to_string()
}
/// Native builds measure nothing: the documented "no measurement" value, not a
/// fabricated duration (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn last_import_ms() -> f64 {
    -1.0
}
/// Native builds have no page session to feed input to (see [`NOT_IMPLEMENTED`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn probe_input(_args_json: &str) -> Result<String, String> {
    Err(NOT_IMPLEMENTED.to_string())
}

// ---------------------------------------------------------------------------
// The shell surface (see [`shell`] for the per-field table)
// ---------------------------------------------------------------------------
/// The JSON `cad_status` snapshot for the shared React chrome.
///
/// The session's own `CadStatus` snapshot plus the four `dom-canvas` carrier keys;
/// see [`shell`] for every field's source. Without a live session it is the honest
/// empty status.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn shell_status() -> String {
    page::shell_status_impl()
}
/// The command vocabulary this carrier executes: the router's whole
/// `admissible_names()` list, because the session behind it is the real one.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn shell_commands() -> String {
    page::shell_commands_impl()
}
/// The alias table (`{alias, command}` rows), the desktop one.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn shell_aliases() -> String {
    page::shell_aliases_impl()
}
/// Execute one command line through the **shared** wire layer, or refuse it.
///
/// Answers `{"accepted":true}` — the only shape `queueCadCommand` treats as
/// accepted. A name the shared gate does not admit is refused with the stable
/// `unsupported-runtime: cad_command` prefix followed by the gate's own sentence; a
/// refusal the session makes is returned verbatim. The worker carrier (viewer
/// session) answers the same refusal: it has no command router.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
pub fn shell_command(command: &str) -> Result<String, JsValue> {
    page::shell_command_impl(command).map_err(|message| JsValue::from_str(&message))
}
/// Native builds have no browser registry to project: the honest empty status is
/// the whole truth on that target (see [`shell`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn shell_status() -> String {
    shell::status_json(&shell::empty_status(), &shell::Carrier::default())
}
/// The same vocabulary on every target: it is a property of the router, not of the
/// build.
#[cfg(not(target_arch = "wasm32"))]
pub fn shell_commands() -> String {
    shell::commands_json()
}
/// The same alias table on every target (see [`shell::aliases_json`]).
#[cfg(not(target_arch = "wasm32"))]
pub fn shell_aliases() -> String {
    shell::aliases_json()
}
/// Resolve the name through the **shared** gate, then report the platform failure:
/// a native build has no wasm session to run it on, so it must never answer
/// `accepted`.
///
/// An unadmitted name keeps the stable [`shell::SHELL_COMMAND_REFUSAL`] prefix plus
/// the gate's own reason, exactly like a live carrier would refuse it.
#[cfg(not(target_arch = "wasm32"))]
pub fn shell_command(command: &str) -> Result<String, String> {
    match cad_ui_core::shell::check_command(true, false, 0, command) {
        Ok(_) => Err(NOT_IMPLEMENTED.to_string()),
        Err(reason) => Err(shell::refusal(&reason)),
    }
}
