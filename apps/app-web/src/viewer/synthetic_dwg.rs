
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
