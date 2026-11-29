#![allow(unused_imports, unused_macros)]
use super::*;

/// The real WebGL2 capability check and the render session attached to it.
///
/// Both session entries (`start`/`start_empty` and a first `open_bytes`) go through
/// this one function, so a missing canvas or a refused WebGL2 context always emits
/// the same stable `webgl2` marker instead of showing a blank canvas (ADR 0024 D5).
pub(crate) async fn presenter_for(
    canvas_id: &str,
    metrics: Metrics,
) -> Result<(CanvasPresenter, RenderSessionHandle), Failure> {
    let physical = metrics
        .physical()
        .map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
    let canvas = canvas_element(canvas_id)?;
    let presenter = CanvasPresenter::create(canvas, physical)
        .await
        .map_err(|error| Failure::new(STEP_WEBGL2, error.to_string()))?;

    // The render session the desktop host would get from its surface bridge; here
    // the device comes from the page canvas presenter.
    let render = RenderSessionHandle::new(BackendPreference::WebGl2);
    let (device, queue) = presenter.device_queue();
    render.set_msaa_supported_samples(presenter.supported_msaa_samples());
    render
        .attach_device(device, queue)
        .map_err(|error| Failure::new(STEP_DEVICE, error))?;
    Ok((presenter, render))
}
/// The status object of a page session (canvas facts + the session's own).
pub(crate) fn page_with_status(page: &PageSession) -> String {
    page.live.canvas_status_json(&facts(page), heap_gauge())
}
/// The status + serialized `canvasSession` a `status-changed` event carries.
///
/// `None` when no session is live (the flush points are state-mutating exports, so
/// there is nothing to report). The status is the same projection `shell_status`
/// uses, and the descriptor is the same object `shell::Carrier` embeds.
pub(crate) fn event_snapshot() -> Option<(CadStatus, Option<String>)> {
    with_live(|page| {
        let mut status = page.live.cad_status(&facts(page));
        // The vendor pass lives on this carrier, not in the session; overlay its
        // live stage and terminal summary exactly like the native shell does
        // (ADR-0030 D9).
        crate::vendor::overlay_open(&mut status);
        // No document → no descriptor: the chrome keys its start page on the
        // absence of the identity, exactly like `shell_status_json`.
        let canvas = if page.live.label.is_empty() {
            None
        } else {
            serde_json::to_string(&shell::CanvasSession {
                label: page.live.label.clone(),
                batches: page.live.batches(),
                draws: None,
            })
            .ok()
        };
        (status, canvas)
    })
}
/// The initial subscription snapshot: the live session's, or the honest empty /
/// failed one `shell_status` would answer.
pub(crate) fn event_snapshot_or_empty() -> (CadStatus, Option<String>) {
    if let Some(snapshot) = event_snapshot() {
        return snapshot;
    }
    let failure = STATE.with(|cell| match &*cell.borrow() {
        State::Failed(failure) => Some(failure.describe()),
        _ => None,
    });
    let status = failure.map_or_else(shell::empty_status, |error| unsupported_status(Some(error)));
    (status, None)
}
/// An `open_bytes` failure that must not destroy a live session.
pub(crate) fn document_failure(failure: Failure) -> JsValue {
    reject(&failure)
}

// ---------------------------------------------------------------------------
// Navigation and frames
// ---------------------------------------------------------------------------
pub(crate) fn frame_impl() -> Result<String, JsValue> {
    let result = with_live(|page| {
        let presented = frame_step(page);
        let present = facts(page);
        Ok(serde_json::json!({
            "ok": page.live.last_error.is_none(),
            "presented": presented,
            "frames": page.live.frames,
            "waited": page.live.waited,
            "ticks": page.live.ticks,
            "canvasFrames": present.presented,
        })
        .to_string())
    })
    .unwrap_or_else(|| Err(reject(&no_session(STEP_STATE))));
    crate::events::flush_live();
    result
}
pub(crate) fn resize_impl(css_w: f64, css_h: f64, dpr: f64) -> Result<String, JsValue> {
    let result = with_live(|page| {
        let metrics = Metrics::new(css_w, css_h, dpr)
            .map_err(|message| reject(&Failure::new(STEP_VIEWPORT, message)))?;
        let physical = metrics
            .physical()
            .map_err(|message| reject(&Failure::new(STEP_VIEWPORT, message)))?;
        page.presenter
            .resize(physical)
            .map_err(|error| reject(&Failure::new(live::STEP_PRESENT, error.to_string())))?;
        page.live
            .set_metrics(metrics)
            .map_err(|failure| reject(&failure))?;
        frame_step(page);
        Ok(page_with_status(page))
    })
    .unwrap_or_else(|| Err(reject(&no_session(STEP_VIEWPORT))));
    crate::events::flush_live();
    result
}
pub(crate) fn pan_impl(dx: f64, dy: f64) -> Result<String, JsValue> {
    let result = with_live(|page| {
        page.live
            .pan_by([dx, dy])
            .map_err(|failure| reject(&failure))?;
        frame_step(page);
        Ok(page_with_status(page))
    })
    .unwrap_or_else(|| Err(reject(&no_session(live::STEP_NAVIGATION))));
    crate::events::flush_live();
    result
}
pub(crate) fn zoom_at_impl(factor: f64, x: f64, y: f64) -> Result<String, JsValue> {
    let result = with_live(|page| {
        page.live
            .zoom_about(factor, [x, y])
            .map_err(|failure| reject(&failure))?;
        frame_step(page);
        Ok(page_with_status(page))
    })
    .unwrap_or_else(|| Err(reject(&no_session(live::STEP_NAVIGATION))));
    crate::events::flush_live();
    result
}
pub(crate) fn fit_view_impl() -> Result<String, JsValue> {
    let result = with_live(|page| {
        page.live
            .command("FIT")
            .map_err(|failure| reject(&failure))?;
        frame_step(page);
        Ok(page_with_status(page))
    })
    .unwrap_or_else(|| Err(reject(&no_session(live::STEP_NAVIGATION))));
    crate::events::flush_live();
    result
}

// ---------------------------------------------------------------------------
// Status, document, input, wire
// ---------------------------------------------------------------------------
pub(crate) fn status_impl() -> String {
    with_live(|page| page_with_status(page)).unwrap_or_else(|| {
        STATE.with(|cell| match &*cell.borrow() {
            State::Starting => live::failure_status_json(
                &Failure::new(
                    STEP_STATE,
                    "the canvas session is starting or being replaced; await that call first",
                ),
                heap_gauge(),
            ),
            State::Failed(failure) => live::failure_status_json(failure, heap_gauge()),
            _ => live::failure_status_json(&no_session(STEP_STATE), heap_gauge()),
        })
    })
}
pub(crate) fn document_impl() -> String {
    with_live(|page| page.live.document_json(&facts(page), heap_gauge()))
        .unwrap_or_else(|| empty_document())
}
/// The `document()` object with no live session: explicit nulls, no invented file.
pub(crate) fn empty_document() -> String {
    serde_json::json!({
        "ok": false,
        "label": null,
        "bytes": 0,
        "entityCount": null,
        "batches": null,
        "draws": null,
        "presented": 0,
        "frames": 0,
        "importCount": 0,
        "import_ms": -1.0,
        "wasm_heap_bytes": heap_gauge(),
        "heap_after_open": null,
        "db_retained": live::DB_RETAINED,
    })
    .to_string()
}
pub(crate) fn last_import_ms_impl() -> f64 {
    with_live(|page| page.live.import_ms).unwrap_or(-1.0)
}
/// Feed one wire pointer input, exactly as the desktop `probe_input` IPC does.
///
/// The argument object is the **same** `ProbeInput` the desktop command
/// deserializes (kind/sequence/x/y/button/shift), and the effect is the session's
/// own `handle_input`. A refusal is an answer (`accepted: false` plus a stable
/// reason), never a silent drop; an unparseable argument object is a transport
/// error and rejects.
pub(crate) fn probe_input_impl(args_json: &str) -> Result<String, JsValue> {
    let text = if args_json.trim().is_empty() {
        "{}"
    } else {
        args_json
    };
    let input: ProbeInput = serde_json::from_str(text)
        .map_err(|error| JsValue::from_str(&format!("invalid-input: {error}")))?;
    let sequence = input.sequence;
    let kind = input.kind.as_str();
    let result = with_live(|page| match page.live.probe(&input) {
        Ok(()) => Ok(serde_json::json!({
            "ok": true,
            "accepted": true,
            "sequence": sequence,
            "kind": kind,
        })
        .to_string()),
        Err(failure) => Ok(serde_json::json!({
            "ok": false,
            "accepted": false,
            "sequence": sequence,
            "kind": kind,
            "step": failure.step,
            "reason": failure.message,
        })
        .to_string()),
    })
    .unwrap_or_else(|| Err(reject(&no_session(live::STEP_INPUT))));
    crate::events::flush_live();
    result
}
/// The one `dom-canvas` wire entry: serve a Tauri command name in-process.
pub(crate) fn invoke_impl(name: &str, args_json: &str) -> String {
    let served = with_live(|page| {
        // A command ends any synthetic pan gesture: the two must never own the
        // single pointer press at the same time.
        page.live.close_pan_inputs();
        let modal = page.live.popups.modal_open();
        let mut sink = DirectSink::with_gates(&page.live.session, true, modal);
        let mut popups = LivePopups::new(&page.live);
        direct::dispatch(
            name,
            args_json,
            &mut sink,
            &DirectReads::new(&page.live.session),
            &mut popups,
        )
    });
    let result = match served {
        Some(result) => direct::envelope(result),
        None => direct::envelope(direct::without_session(name)),
    };
    crate::events::flush_live();
    result
}

// ---------------------------------------------------------------------------
// The lazy font package
// ---------------------------------------------------------------------------
/// The refusal step of [`crate::apply_font_package`] (see the crate docs).
pub(crate) const STEP_FONTS: &str = "font";
/// Re-run the shaping-font install on the **live** session from the package the
/// page installed with `set_font_package`, then present one frame.
///
/// The lazy Web path: the page opens a document first, reads what the drawing
/// needs from `cad_fonts`, fetches those faces and installs them, and only then
/// asks the live session to shape the document it already holds. Nothing about
/// the document, the camera or the presenter changes.
///
/// Refusals are named (`font.package_missing`, `font.no_session`,
/// `font.reinstall_failed`), never a status that claims fonts loaded.
pub(crate) fn apply_font_package_impl() -> Result<String, JsValue> {
    if crate::fonts::current().is_none() {
        return Err(reject(&Failure::new(
            STEP_FONTS,
            "font.package_missing: no font package is installed on this wasm instance; \
             call set_font_package with the fetched package first",
        )));
    }
    let result = with_live(|page| {
        page.live.session.reinstall_fonts().map_err(|error| {
            reject(&Failure::new(
                STEP_FONTS,
                format!("font.reinstall_failed: {error}"),
            ))
        })?;
        // One frame so the re-shaped text reaches the canvas; a not-yet-committed
        // scene is a real wait (see `frame_step`), never a presented frame.
        frame_step(page);
        Ok(page_with_status(page))
    })
    .unwrap_or_else(|| {
        Err(reject(&Failure::new(
            STEP_FONTS,
            "font.no_session: apply_font_package needs a live canvas session; \
             open a document (or start) first",
        )))
    });
    crate::events::flush_live();
    result
}

// ---------------------------------------------------------------------------
// The shell surface
// ---------------------------------------------------------------------------
pub(crate) fn shell_status_impl() -> String {
    with_live(|page| page.live.shell_status_json(&facts(page))).unwrap_or_else(|| {
        // A failed start is reported instead of an empty status that would look
        // healthy; with no session at all the honest empty status is the truth.
        let failure = STATE.with(|cell| match &*cell.borrow() {
            State::Failed(failure) => Some(failure.describe()),
            _ => None,
        });
        let status = failure.map_or_else(shell::empty_status, |error| {
            cad_ui_core::session::unsupported_status(Some(error))
        });
        shell::status_json(&status, &shell::Carrier::default())
    })
}
pub(crate) fn shell_commands_impl() -> String {
    shell::commands_json()
}
pub(crate) fn shell_aliases_impl() -> String {
    shell::aliases_json()
}
/// Execute one line through the **shared** wire layer, or refuse it.
///
/// A gate refusal keeps the stable [`shell::SHELL_COMMAND_REFUSAL`] prefix; a
/// refusal the session itself made is returned verbatim (it is the session's own
/// diagnostic, not a transport problem).
pub(crate) fn shell_command_impl(command: &str) -> Result<String, String> {
    let served = with_live(|page| {
        page.live.close_pan_inputs();
        let modal = page.live.popups.modal_open();
        let mut sink = DirectSink::with_gates(&page.live.session, true, modal);
        let outcome = cad_ui_core::session::wire::command(&mut sink, command);
        match outcome {
            Ok(_) => Ok(shell::accepted_json()),
            Err(error) => match sink.take_refusal() {
                // The session refused the applied request: its words, unchanged.
                Some(refusal) => Err(refusal),
                // The shared gate refused it before the sink: keep the machine
                // prefix a caller keys on, then the gate's own sentence.
                None => Err(shell::refusal(&error)),
            },
        }
    });
    match served {
        Some(result) => result,
        None => Err(shell::refusal(
            "no live CAD session on this carrier (start the canvas session first)",
        )),
    }
}
