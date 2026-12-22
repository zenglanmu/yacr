//! The wasm exports of the browser read-only viewer.
//!
//! One session slot (`STATE`), the same single-owner contract as the desktop
//! carrier, but the session is deliberately the trimmed viewer: import, display,
//! pan/zoom/FIT, click-select and read-only property rows. Every mutating command
//! is refused by name (`unsupported-runtime: cad_command`).

use std::cell::{Cell, RefCell};

use cad_render_wgpu::canvas::CanvasPresenter;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;

use super::error::{
    Failure, Metrics, STEP_CANVAS, STEP_INPUT, STEP_ISOLATION, STEP_STATE, STEP_VIEWPORT,
    STEP_WEBGL2,
};
use super::input::ProbeInput;
use super::session::{failure_status_value, reject_failure, wasm_heap_bytes, Session};
use super::status::{self, VIEWER_COMMANDS};
use crate::capability::{self, Context};

const SYNTHETIC_DWG: &[u8] = include_bytes!("../../../../fixtures/dwg/synthetic-four-lines.dwg");
const SYNTHETIC_LABEL: &str = "synthetic-four-lines.dwg";

enum State {
    Idle,
    Starting,
    Failed(Box<Failure>),
    Live(Box<Session>),
}

struct EventState {
    revision: u64,
    callback: Option<js_sys::Function>,
    last_status: Option<String>,
}

impl EventState {
    const fn new() -> Self {
        Self {
            revision: 0,
            callback: None,
            last_status: None,
        }
    }
}

thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State::Idle) };
    static LAST_IMPORT_MS: Cell<f64> = const { Cell::new(-1.0) };
    static EVENTS: RefCell<EventState> = const { RefCell::new(EventState::new()) };
}

fn begin_start() -> Result<(), JsValue> {
    STATE.with(|cell| match cell.try_borrow_mut() {
        Ok(mut state) => match &*state {
            State::Idle | State::Failed(_) => {
                *state = State::Starting;
                Ok(())
            }
            _ => Err(reject_failure(&Failure::new(
                STEP_STATE,
                "a canvas session is already starting or live; one canvas has exactly one presenter",
            ))),
        },
        Err(_) => Err(reject_failure(&Failure::new(
            STEP_STATE,
            "the session state is already borrowed",
        ))),
    })
}

fn fail_start(failure: Failure) -> JsValue {
    let value = reject_failure(&failure);
    STATE.with(|cell| {
        if let Ok(mut state) = cell.try_borrow_mut() {
            *state = State::Failed(Box::new(failure));
        }
    });
    value
}

fn install_live(session: Session) {
    STATE.with(|cell| {
        if let Ok(mut state) = cell.try_borrow_mut() {
            *state = State::Live(Box::new(session));
        }
    });
}

fn no_live_failure(step: &'static str) -> Failure {
    STATE.with(|cell| match &*cell.borrow() {
        State::Starting => Failure::new(
            step,
            "the canvas session is starting or being replaced; await that call first",
        ),
        State::Failed(failure) => Failure::new(
            step,
            format!(
                "the canvas session failed to start ({}: {})",
                failure.step, failure.message
            ),
        ),
        _ => Failure::new(
            step,
            "the canvas session has not started; call start() first",
        ),
    })
}

fn with_live<T>(action: impl FnOnce(&mut Session) -> Result<T, Failure>) -> Result<T, Failure> {
    STATE.with(|cell| match cell.try_borrow_mut() {
        Ok(mut state) => match &mut *state {
            State::Live(session) => match action(session) {
                Ok(value) => Ok(value),
                Err(failure) => {
                    session.last_error = Some(failure.clone());
                    Err(failure)
                }
            },
            _ => Err(no_live_failure(STEP_STATE)),
        },
        Err(_) => Err(Failure::new(
            STEP_STATE,
            "the session state is already borrowed",
        )),
    })
}

fn canvas_element(canvas_id: &str) -> Result<web_sys::HtmlCanvasElement, Failure> {
    let window = web_sys::window()
        .ok_or_else(|| Failure::new(STEP_CANVAS, "the host page has no window object"))?;
    let document = window
        .document()
        .ok_or_else(|| Failure::new(STEP_CANVAS, "the host page has no document object"))?;
    let element = document
        .get_element_by_id(canvas_id)
        .ok_or_else(|| Failure::new(STEP_CANVAS, format!("no element with id {canvas_id:?}")))?;
    element
        .dyn_into::<web_sys::HtmlCanvasElement>()
        .map_err(|_| Failure::new(STEP_CANVAS, format!("element #{canvas_id} is not a canvas")))
}

async fn page_presenter(canvas_id: &str, metrics: Metrics) -> Result<CanvasPresenter, Failure> {
    let physical = metrics
        .physical()
        .map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
    let canvas = canvas_element(canvas_id)?;
    CanvasPresenter::create(canvas, physical)
        .await
        .map_err(|error| Failure::new(STEP_WEBGL2, error.to_string()))
}

async fn offscreen_presenter(
    canvas: web_sys::OffscreenCanvas,
    metrics: Metrics,
) -> Result<CanvasPresenter, Failure> {
    if capability::current_context() != Context::Worker {
        return Err(Failure::new(
            STEP_ISOLATION,
            "start_offscreen is only valid inside a Worker: an OffscreenCanvas \
             session opened from the page would be a second, competing owner of \
             the single CAD session",
        ));
    }
    let physical = metrics
        .physical()
        .map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
    CanvasPresenter::create_offscreen(canvas, physical)
        .await
        .map_err(|error| Failure::new(STEP_WEBGL2, error.to_string()))
}

fn empty_status_value(error: Option<&str>) -> Value {
    status::status_value(&status::StatusFacts {
        document_label: None,
        entity_count: None,
        error,
        can_fit: false,
        backend: None,
        adapter: None,
        camera: None,
        selection: status::selection_value(None, &cad_app::SelectionSet::new()),
        cursor_world: None,
        import_count: 0,
        frame_count: 0,
        theme: "dark",
    })
}

fn shell_status_value() -> Value {
    STATE.with(|cell| match &*cell.borrow() {
        State::Live(session) => session.status_value(),
        State::Failed(failure) => empty_status_value(Some(&failure.describe())),
        _ => empty_status_value(None),
    })
}

fn flush_events() {
    let value = shell_status_value();
    let text = value.to_string();
    let some = EVENTS.with(|cell| {
        let mut events = cell.borrow_mut();
        if events.last_status.as_deref() == Some(text.as_str()) {
            return None;
        }
        events.last_status = Some(text);
        events.revision = events.revision.saturating_add(1);
        let frame = json!({
            "revision": events.revision,
            "type": "status-changed",
            "status": value,
        })
        .to_string();
        events.callback.clone().map(|callback| (callback, frame))
    });
    if let Some((callback, frame)) = some {
        let _ = callback.call1(&JsValue::NULL, &JsValue::from_str(&frame));
    }
}

fn envelope(result: Result<Value, String>) -> String {
    match result {
        Ok(value) => json!({ "ok": true, "value": value }).to_string(),
        Err(error) => json!({ "ok": false, "error": error }).to_string(),
    }
}

fn unsupported(name: &str) -> String {
    format!("unsupported-runtime: {name}: not available in the read-only web viewer")
}

fn args_value(args_json: &str) -> Result<Value, String> {
    let text = if args_json.trim().is_empty() {
        "{}"
    } else {
        args_json
    };
    serde_json::from_str(text).map_err(|error| format!("invalid-args: {error}"))
}

fn run_command(text: &str) -> Result<Value, String> {
    let result = with_live(|session| session.apply_command(text));
    match result {
        Ok(()) => {
            flush_events();
            Ok(json!({ "accepted": true }))
        }
        Err(failure) => {
            flush_events();
            Err(failure.message)
        }
    }
}

fn dispatch_invoke(name: &str, args_json: &str) -> Result<Value, String> {
    match name {
        "cad_commands" => Ok(json!(VIEWER_COMMANDS)),
        "cad_command_aliases" => Ok(json!([])),
        "cad_app_version" => Ok(json!(env!("CARGO_PKG_VERSION"))),
        "cad_api_status" => Err("unsupported-runtime: cad_api_status".to_string()),
        // The local file chooser (`cad_pick_file`, XREF Attach Browse): a page
        // has no local file chooser, so answer the stable capability marker
        // instead of the generic viewer sentence and never a `null`.
        "cad_pick_file" => Err(super::status::VIEWER_PICK_FILE_REFUSAL.to_string()),
        "cad_command" => {
            let args = args_value(args_json)?;
            let command = args
                .get("command")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid-args: cad_command: missing command".to_string())?;
            run_command(command)
        }
        "cad_fonts" => STATE.with(|cell| match &*cell.borrow() {
            State::Live(session) => Ok(status::fonts_value(
                session.font_report.as_ref(),
                &session.requested_fonts,
                session.text_needed,
                session.locale,
            )),
            _ => Ok(status::fonts_value(
                None,
                &[],
                false,
                cad_platform::fonts::TextLocale::Latin,
            )),
        }),
        "cad_settings" => STATE.with(|cell| match &*cell.borrow() {
            State::Live(session) => Ok(status::settings_value(
                &session.theme,
                session.format_notice_enabled,
            )),
            _ => Ok(status::settings_value("dark", true)),
        }),
        "cad_set_setting" => {
            let args = args_value(args_json)?;
            let key = args
                .get("key")
                .and_then(Value::as_str)
                .ok_or_else(|| "invalid-args: cad_set_setting: missing key".to_string())?;
            let value = args
                .get("value")
                .cloned()
                .ok_or_else(|| "invalid-args: cad_set_setting: missing value".to_string())?;
            let result = STATE.with(|cell| match &mut *cell.borrow_mut() {
                State::Live(session) => match key {
                    "theme" => {
                        let Some(theme) = value.as_str().filter(|v| *v == "dark" || *v == "light")
                        else {
                            return Err(
                                "settings.invalid_value: theme must be dark or light".into()
                            );
                        };
                        session.theme = theme.to_string();
                        Ok(json!({ "accepted": true }))
                    }
                    "formatNoticeEnabled" => {
                        let Some(enabled) = value.as_bool() else {
                            return Err(
                                "settings.invalid_value: formatNoticeEnabled must be boolean"
                                    .into(),
                            );
                        };
                        session.format_notice_enabled = enabled;
                        Ok(json!({ "accepted": true }))
                    }
                    other => Err(unsupported(&format!("cad_set_setting:{other}"))),
                },
                _ => Err(unsupported("cad_set_setting")),
            });
            if result.is_ok() {
                flush_events();
            }
            result
        }
        "cad_set_layer_visible"
        | "cad_restore_layers"
        | "cad_set_active_layer"
        | "cad_create_layer"
        | "cad_rename_layer"
        | "cad_delete_layer"
        | "cad_set_layer_property"
        | "cad_set_selected_property"
        | "cad_set_selected_text"
        | "cad_set_tool_parameter"
        | "cad_tool_point"
        | "cad_tool_option"
        | "cad_tool_value"
        | "cad_set_tool_text"
        | "cad_select_entities"
        | "cad_standard_view"
        | "cad_orbit"
        | "cad_set_view"
        | "cad_api_submit"
        | "cad_api_poll"
        | "cad_set_application_domain"
        | "cad_layers"
        | "cad_api_call"
        | "cad_bim_query"
        | "cad_param_list"
        | "cad_mechanical_tree"
        | "cad_scenes"
        | "cad_display"
        | "cad_outliner"
        | "cad_match_photo"
        | "cad_overlays"
        | "cad_materials"
        | "cad_textures"
        | "cad_capture"
        | "cad_capture_full"
        | "cad_action_recorder"
        | "cad_layer_states"
        | "cad_open_popup"
        | "cad_close_popup" => Err(unsupported(name)),
        other => Err(format!(
            "unsupported-runtime: {other}: no such wire command on this carrier"
        )),
    }
}

fn js_font_package_entries(files: &JsValue) -> Result<Vec<(String, Vec<u8>)>, String> {
    if !files.is_object() {
        return Err("font package must be an object or Map of file names to bytes".to_string());
    }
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

fn js_font_bytes(value: JsValue) -> Result<Vec<u8>, String> {
    if value.is_instance_of::<js_sys::Uint8Array>() {
        Ok(js_sys::Uint8Array::from(value).to_vec())
    } else if value.is_instance_of::<js_sys::ArrayBuffer>() {
        Ok(js_sys::Uint8Array::new(&value).to_vec())
    } else {
        Err("font package values must be Uint8Array or ArrayBuffer".to_string())
    }
}

#[wasm_bindgen(start)]
pub fn yacr_wasm_start() {
    crate::panic::install_panic_hook();
}

#[wasm_bindgen]
pub async fn start(canvas_id: &str, css_w: f64, css_h: f64, dpr: f64) -> Result<String, JsValue> {
    begin_start()?;
    let metrics = Metrics::new(css_w, css_h, dpr)
        .map_err(|message| fail_start(Failure::new(STEP_VIEWPORT, message)))?;
    let presenter = page_presenter(canvas_id, metrics)
        .await
        .map_err(fail_start)?;
    match Session::open(presenter, metrics, SYNTHETIC_LABEL, SYNTHETIC_DWG) {
        Ok(session) => {
            let status = session.canvas_status_value().to_string();
            LAST_IMPORT_MS.with(|cell| cell.set(session.import_ms));
            install_live(session);
            flush_events();
            Ok(status)
        }
        Err(failure) => Err(fail_start(failure)),
    }
}

#[wasm_bindgen]
pub async fn start_empty(
    canvas_id: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
) -> Result<String, JsValue> {
    begin_start()?;
    let metrics = Metrics::new(css_w, css_h, dpr)
        .map_err(|message| fail_start(Failure::new(STEP_VIEWPORT, message)))?;
    let presenter = page_presenter(canvas_id, metrics)
        .await
        .map_err(fail_start)?;
    let session = Session::empty(presenter, metrics);
    let status = session.canvas_status_value().to_string();
    install_live(session);
    flush_events();
    Ok(status)
}

#[wasm_bindgen]
pub async fn open_bytes(
    canvas_id: &str,
    label: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
    bytes: &[u8],
) -> Result<String, JsValue> {
    let live_exists = STATE.with(|cell| matches!(&*cell.borrow(), State::Live(_)));
    if live_exists {
        let metrics = Metrics::new(css_w, css_h, dpr)
            .map_err(|message| reject_failure(&Failure::new(STEP_VIEWPORT, message)))?;
        let result = with_live(|session| session.replace_document(label, bytes, metrics));
        match result {
            Ok(()) => {
                let status = with_live(|session| Ok(session.canvas_status_value().to_string()))
                    .unwrap_or_default();
                flush_events();
                return Ok(status);
            }
            Err(failure) => {
                flush_events();
                return Err(reject_failure(&failure));
            }
        }
    }
    begin_start()?;
    let metrics = Metrics::new(css_w, css_h, dpr)
        .map_err(|message| fail_start(Failure::new(STEP_VIEWPORT, message)))?;
    let presenter = page_presenter(canvas_id, metrics)
        .await
        .map_err(fail_start)?;
    match Session::open(presenter, metrics, label, bytes) {
        Ok(session) => {
            let status = session.canvas_status_value().to_string();
            LAST_IMPORT_MS.with(|cell| cell.set(session.import_ms));
            install_live(session);
            flush_events();
            Ok(status)
        }
        Err(failure) => Err(fail_start(failure)),
    }
}

#[wasm_bindgen]
pub async fn start_offscreen(
    canvas: web_sys::OffscreenCanvas,
    css_w: f64,
    css_h: f64,
    dpr: f64,
) -> Result<String, JsValue> {
    if capability::current_context() != Context::Worker {
        return Err(reject_failure(&Failure::new(
            STEP_ISOLATION,
            "start_offscreen is only valid inside a Worker",
        )));
    }
    begin_start()?;
    let metrics = Metrics::new(css_w, css_h, dpr)
        .map_err(|message| fail_start(Failure::new(STEP_VIEWPORT, message)))?;
    let presenter = offscreen_presenter(canvas, metrics)
        .await
        .map_err(fail_start)?;
    match Session::open(presenter, metrics, SYNTHETIC_LABEL, SYNTHETIC_DWG) {
        Ok(session) => {
            let status = session.canvas_status_value().to_string();
            LAST_IMPORT_MS.with(|cell| cell.set(session.import_ms));
            install_live(session);
            flush_events();
            Ok(status)
        }
        Err(failure) => Err(fail_start(failure)),
    }
}

#[wasm_bindgen]
pub async fn open_bytes_offscreen(
    canvas: web_sys::OffscreenCanvas,
    label: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
    bytes: &[u8],
) -> Result<String, JsValue> {
    let live_exists = STATE.with(|cell| matches!(&*cell.borrow(), State::Live(_)));
    if live_exists {
        let metrics = Metrics::new(css_w, css_h, dpr)
            .map_err(|message| reject_failure(&Failure::new(STEP_VIEWPORT, message)))?;
        match with_live(|session| session.replace_document(label, bytes, metrics)) {
            Ok(()) => {
                let status = with_live(|session| Ok(session.canvas_status_value().to_string()))
                    .unwrap_or_default();
                flush_events();
                return Ok(status);
            }
            Err(failure) => {
                flush_events();
                return Err(reject_failure(&failure));
            }
        }
    }
    begin_start()?;
    let metrics = Metrics::new(css_w, css_h, dpr)
        .map_err(|message| fail_start(Failure::new(STEP_VIEWPORT, message)))?;
    let presenter = offscreen_presenter(canvas, metrics)
        .await
        .map_err(fail_start)?;
    match Session::open(presenter, metrics, label, bytes) {
        Ok(session) => {
            let status = session.canvas_status_value().to_string();
            LAST_IMPORT_MS.with(|cell| cell.set(session.import_ms));
            install_live(session);
            flush_events();
            Ok(status)
        }
        Err(failure) => Err(fail_start(failure)),
    }
}

#[wasm_bindgen]
pub fn resize(css_w: f64, css_h: f64, dpr: f64) -> Result<String, JsValue> {
    let result = with_live(|session| {
        let metrics = Metrics::new(css_w, css_h, dpr)
            .map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
        session.set_metrics(metrics)?;
        Ok(session.canvas_status_value().to_string())
    });
    match result {
        Ok(status) => {
            flush_events();
            Ok(status)
        }
        Err(failure) => Err(reject_failure(&failure)),
    }
}

#[wasm_bindgen]
pub fn pan(dx: f64, dy: f64) -> Result<String, JsValue> {
    let result = with_live(|session| {
        if !(dx.is_finite() && dy.is_finite()) {
            return Err(Failure::new(
                super::error::STEP_NAVIGATION,
                format!("pan delta must be finite: ({dx}, {dy})"),
            ));
        }
        if dx != 0.0 || dy != 0.0 {
            session.pan_css([dx, dy])?;
            session.render_and_present()?;
        }
        Ok(session.canvas_status_value().to_string())
    });
    match result {
        Ok(status) => {
            flush_events();
            Ok(status)
        }
        Err(failure) => Err(reject_failure(&failure)),
    }
}

#[wasm_bindgen]
pub fn zoom_at(factor: f64, x: f64, y: f64) -> Result<String, JsValue> {
    let result = with_live(|session| {
        session.zoom_at(factor, [x, y])?;
        session.render_and_present()?;
        Ok(session.canvas_status_value().to_string())
    });
    match result {
        Ok(status) => {
            flush_events();
            Ok(status)
        }
        Err(failure) => Err(reject_failure(&failure)),
    }
}

#[wasm_bindgen]
pub fn fit_view() -> Result<String, JsValue> {
    let result = with_live(|session| {
        session.fit_view()?;
        session.render_and_present()?;
        Ok(session.canvas_status_value().to_string())
    });
    match result {
        Ok(status) => {
            flush_events();
            Ok(status)
        }
        Err(failure) => Err(reject_failure(&failure)),
    }
}

#[wasm_bindgen]
pub fn frame() -> Result<String, JsValue> {
    with_live(|session| {
        let presented = session.presenter.presented_frames();
        Ok(json!({
            "ok": session.last_error.is_none(),
            "presented": false,
            "frames": presented,
            "waited": 0,
            "ticks": 0,
            "canvasFrames": presented,
        })
        .to_string())
    })
    .map_err(|failure| reject_failure(&failure))
}

#[wasm_bindgen]
pub fn probe_input(args_json: &str) -> Result<String, JsValue> {
    let text = if args_json.trim().is_empty() {
        "{}"
    } else {
        args_json
    };
    let input: ProbeInput = serde_json::from_str(text)
        .map_err(|error| JsValue::from_str(&format!("invalid-input: {error}")))?;
    let sequence = input.sequence;
    let kind = input.kind.as_str();
    let result = with_live(|session| session.handle_input(&input));
    flush_events();
    match result {
        Ok(()) => Ok(json!({
            "ok": true,
            "accepted": true,
            "sequence": sequence,
            "kind": kind,
            "terminal": false,
        })
        .to_string()),
        Err(failure) => Ok(json!({
            "ok": true,
            "accepted": false,
            "sequence": sequence,
            "kind": kind,
            "terminal": false,
            "reason": failure.message,
        })
        .to_string()),
    }
}

#[wasm_bindgen]
pub fn status() -> String {
    STATE.with(|cell| match &*cell.borrow() {
        State::Live(session) => session.canvas_status_value().to_string(),
        State::Failed(failure) => failure_status_value(failure).to_string(),
        State::Starting => failure_status_value(&Failure::new(
            STEP_STATE,
            "the canvas session is starting; await that call first",
        ))
        .to_string(),
        State::Idle => failure_status_value(&no_live_failure(STEP_STATE)).to_string(),
    })
}

#[wasm_bindgen]
pub fn document() -> String {
    STATE.with(|cell| match &*cell.borrow() {
        State::Live(session) => session.document_value().to_string(),
        _ => json!({
            "ok": false,
            "label": null,
            "batches": 0,
            "draws": 0,
            "presented": 0,
            "bytes": 0,
            "entityCount": null,
            "import_ms": -1.0,
            "wasm_heap_bytes": wasm_heap_bytes(),
            "heap_after_open": null,
            "upload_chunks": 0,
            "peak_batches_per_chunk": 0,
            "db_retained": false,
        })
        .to_string(),
    })
}

#[wasm_bindgen]
pub fn last_import_ms() -> f64 {
    LAST_IMPORT_MS.with(Cell::get)
}

#[wasm_bindgen]
pub fn set_font_package(catalog_json: &str, files: JsValue) -> Result<String, JsValue> {
    let entries = js_font_package_entries(&files).map_err(|message| JsValue::from_str(&message))?;
    crate::fonts::install_package(catalog_json, entries)
        .map(crate::fonts::PackageSummary::to_json)
        .map_err(|message| JsValue::from_str(&message))
}

#[wasm_bindgen]
pub fn apply_font_package() -> Result<String, JsValue> {
    let result = with_live(|session| {
        session
            .reinstall_fonts()
            .map_err(|message| Failure::new(STEP_INPUT, message))?;
        Ok(session.canvas_status_value().to_string())
    });
    match result {
        Ok(status) => {
            flush_events();
            Ok(status)
        }
        Err(failure) => Err(reject_failure(&failure)),
    }
}

#[wasm_bindgen]
pub fn shell_status() -> String {
    shell_status_value().to_string()
}

#[wasm_bindgen]
pub fn shell_commands() -> String {
    json!(VIEWER_COMMANDS).to_string()
}

#[wasm_bindgen]
pub fn shell_aliases() -> String {
    "[]".to_string()
}

#[wasm_bindgen]
pub fn shell_command(command: &str) -> Result<String, JsValue> {
    run_command(command)
        .map(|_| json!({ "accepted": true }).to_string())
        .map_err(|message| JsValue::from_str(&message))
}

#[wasm_bindgen]
pub fn invoke(name: &str, args_json: &str) -> String {
    envelope(dispatch_invoke(name, args_json))
}

#[wasm_bindgen]
pub fn cad_subscribe(callback: js_sys::Function) -> String {
    let value = shell_status_value();
    let text = value.to_string();
    let (revision, frame) = EVENTS.with(|cell| {
        let mut events = cell.borrow_mut();
        events.callback = Some(callback);
        events.revision = events.revision.saturating_add(1);
        events.last_status = Some(text);
        let frame = json!({
            "revision": events.revision,
            "type": "status-changed",
            "status": value,
        })
        .to_string();
        (events.revision, frame)
    });
    let _ = revision;
    frame
}

#[wasm_bindgen]
pub fn cad_unsubscribe() {
    EVENTS.with(|cell| {
        cell.borrow_mut().callback = None;
    });
}

#[wasm_bindgen]
pub fn worker_capability() -> String {
    capability::report()
}
