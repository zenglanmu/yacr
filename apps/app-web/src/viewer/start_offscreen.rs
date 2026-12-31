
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
            "images": 0,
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
