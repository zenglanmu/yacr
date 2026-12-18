#![allow(unused_imports, unused_macros)]
use super::*;

/// First-frame attempts a `start`/`open_bytes` makes before it reports `waited`.
///
/// The scene reaches the GPU through the engine's staged pipeline, so the first
/// `render` after an install can legitimately report no frame. A *bounded* number
/// of attempts inside the open call reproduces what every native host gets for free
/// (its frame loop is already running) without starting a timer inside wasm; if the
/// scene still is not ready, the export returns with `waited` counted and the
/// caller's `frame()` loop finishes the job.
pub(crate) const FIRST_FRAME_ATTEMPTS: u32 = 6;
/// The one page session of this wasm instance.
pub(crate) enum State {
    /// Nothing started yet.
    Idle,
    /// `start`/`open_bytes` is awaiting the presenter (the slot is claimed, so a
    /// concurrent start cannot create a second presenter).
    Starting,
    /// A start failed before a session existed: the exact failure, so `status()`
    /// reports the real reason instead of a healthy empty carrier.
    Failed(Box<Failure>),
    /// The live session and its canvas presenter.
    Live(Box<PageSession>),
}
/// The live session plus the canvas presenter that owns its device and its pixels.
pub(crate) struct PageSession {
    pub(crate) live: Live,
    pub(crate) presenter: CanvasPresenter,
}
/// What one [`present_once`] call did.
pub(crate) enum FrameStep {
    /// A frame was rendered and blitted onto the canvas.
    Presented,
    /// `render` reported no frame: the scene is not committed yet (a real wait).
    Waited,
}
/// The session's request clock, in milliseconds since this module's first use.
pub(crate) fn browser_clock() -> cad_host::RequestClock {
    std::rc::Rc::new(|| CLOCK_EPOCH.with(|epoch| epoch.elapsed().as_secs_f64() * 1000.0))
}
/// The module's own **wasm linear memory** in bytes, or `None` if the host hides it.
///
/// The wasm heap (a high-water mark), **not** process RSS: a browser tab has no
/// process this module can see. Deliberately a small private reader rather than a
/// shared one: the viewer session owns the identical function for its own carrier,
/// and the two carriers must not grow a dependency on each other.
pub(crate) fn heap_gauge() -> Option<f64> {
    let memory: js_sys::WebAssembly::Memory = wasm_bindgen::memory().dyn_into().ok()?;
    let buffer: js_sys::ArrayBuffer = js_sys::WebAssembly::Memory::buffer(&memory)
        .dyn_into()
        .ok()?;
    Some(f64::from(js_sys::ArrayBuffer::byte_length(&buffer)))
}
/// The `Err` value of one failure: `step: message`, also echoed on the console so a
/// caller that swallows the rejection still sees why.
pub(crate) fn reject(failure: &Failure) -> JsValue {
    let text = failure.describe();
    web_sys::console::error_1(&JsValue::from_str(&text));
    JsValue::from_str(&text)
}
/// Resolve `canvas_id` to the page's `HtmlCanvasElement`.
pub(crate) fn canvas_element(canvas_id: &str) -> Result<web_sys::HtmlCanvasElement, Failure> {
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

// ---------------------------------------------------------------------------
// The registry
// ---------------------------------------------------------------------------
/// Whether this carrier owns the session slot (`Starting` or `Live`).
///
/// The shared exports (`resize`/`pan`/`zoom_at`/`status`/…) ask this to decide
/// between the page session and the Worker's viewer session; the two can never both
/// be live (`Surface::resolve` refuses the worker carrier outside a Worker, and a
/// page canvas cannot be resolved inside one).
pub(crate) fn is_engaged() -> bool {
    STATE.with(|cell| {
        matches!(
            &*cell.borrow(),
            State::Starting | State::Live(_) | State::Failed(_)
        )
    })
}
/// Claim the single start slot; refuse a second start while one is engaged.
pub(crate) fn begin_start() -> Result<(), JsValue> {
    STATE.with(|cell| match cell.try_borrow_mut() {
        Ok(mut state) => match &*state {
            State::Idle => {
                *state = State::Starting;
                Ok(())
            }
            State::Failed(failure) => {
                // A failed start is retried from scratch, not inherited.
                let _ = failure;
                *state = State::Starting;
                Ok(())
            }
            State::Starting | State::Live(_) => Err(reject(&Failure::new(
                STEP_STATE,
                "a canvas session is already starting or live; one canvas has exactly one presenter",
            ))),
        },
        Err(_) => Err(reject(&Failure::new(
            STEP_STATE,
            "the session state is already borrowed",
        ))),
    })
}
/// Publish the new session as the one live session.
pub(crate) fn install_live(page: PageSession) {
    STATE.with(|cell| {
        if let Ok(mut state) = cell.try_borrow_mut() {
            *state = State::Live(Box::new(page));
        }
    });
}
/// Record a failure that ended a start attempt, and turn it into the `Err` value.
pub(crate) fn fail_start(failure: Failure) -> JsValue {
    let error = reject(&failure);
    STATE.with(|cell| {
        if let Ok(mut state) = cell.try_borrow_mut() {
            *state = State::Failed(Box::new(failure));
        }
    });
    error
}
/// Install one settled vendor derived-representation snapshot.
///
/// Called by the wasm `vendor_apply` export on the same thread that owns the
/// session. Display-only: the next `frame()` preparation rebuilds the base with
/// the primitives; no `cad-db` entity is created.
pub(crate) fn apply_vendor_representations(
    plan: Option<std::sync::Arc<cad_app::vendor::VendorRepresentationStore>>,
    spatial: Option<std::sync::Arc<cad_app::vendor::VendorRepresentationStore>>,
) -> bool {
    with_live(|page| {
        page.live
            .session
            .set_vendor_view_representations(plan, spatial);
    })
    .is_some()
}
/// Persist one validated semantics batch on the live session (ADR-0030 D7/D8).
pub(crate) fn apply_vendor_semantics(rows: Vec<serde_json::Value>) -> Result<usize, String> {
    with_live(|page| page.live.session.apply_vendor_semantics(rows))
        .unwrap_or_else(|| Err("vendor.no_session".to_string()))
}
/// Publish the open-pipeline readiness on the live session (ADR-0030 D9).
pub(crate) fn set_document_ready(ready: bool) -> bool {
    with_live(|page| page.live.session.set_document_ready(ready)).is_some()
}
/// Run `action` on the live page session, or answer `None` when there is none.
pub(crate) fn with_live<T>(action: impl FnOnce(&mut PageSession) -> T) -> Option<T> {
    STATE.with(|cell| match cell.try_borrow_mut() {
        Ok(mut state) => match &mut *state {
            State::Live(page) => Some(action(page)),
            _ => None,
        },
        Err(_) => None,
    })
}
/// The refusal of an export that needs a live session.
pub(crate) fn no_session(step: &'static str) -> Failure {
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
/// The presenter facts of one page session.
pub(crate) fn facts(page: &PageSession) -> PresenterFacts {
    let info = page.presenter.adapter_info();
    PresenterFacts {
        backend: info.backend.to_string(),
        adapter: info.name,
        format: format!("{:?}", info.format),
        target: info.target.as_str(),
        isolation: if info.target.is_worker() {
            crate::capability::ISOLATION_WORKER
        } else {
            crate::capability::ISOLATION_MAIN_THREAD
        },
        physical: page.presenter.surface_size(),
        presented: page.presenter.presented_frames(),
        configure_count: page.presenter.configure_count(),
    }
}

// ---------------------------------------------------------------------------
// The frame step
// ---------------------------------------------------------------------------
/// One frame step: tick, publish the prepared scene, render, blit.
///
/// `Ok(FrameStep::Waited)` means the call completed and **nothing was presented**
/// (the scene is not committed yet). A failed step is recorded on the session so
/// `status()` keeps reporting it, and the session stays usable: a surface
/// `Outdated`/`Lost` frame is retryable and must not destroy the open document.
pub(crate) fn present_once(page: &mut PageSession) -> Result<FrameStep, Failure> {
    page.live.tick()?;
    let render = page.live.session.render_session();
    // The desktop host drives this from its present bridge: it is what publishes a
    // prepared scene revision to the GPU.
    render
        .apply_ready_updates()
        .map_err(|error| Failure::new(STEP_UPLOAD, error.to_string()))?;
    let metrics = page.live.metrics;
    let frame = render
        .render(metrics.css, metrics.dpr)
        .map_err(|error| Failure::new(STEP_RENDER, error.to_string()))?;
    let Some(frame) = frame else {
        page.live.waited += 1;
        return Ok(FrameStep::Waited);
    };
    page.presenter
        .present_texture(&frame.texture)
        .map_err(|error| Failure::new(live::STEP_PRESENT, error.to_string()))?;
    page.live.frames += 1;
    // The session's own frame accounting: the status reports the frames that
    // actually reached the canvas, never a requested count.
    page.live
        .session
        .note_frame(page.presenter.presented_frames());
    Ok(FrameStep::Presented)
}
/// Present one frame, keeping a retryable failure on the session.
///
/// Returns whether this call actually put a frame on the canvas.
pub(crate) fn frame_step(page: &mut PageSession) -> bool {
    match present_once(page) {
        Ok(FrameStep::Presented) => {
            page.live.clear_failure();
            true
        }
        Ok(FrameStep::Waited) => false,
        Err(failure) => {
            page.live.note_failure(failure);
            false
        }
    }
}
/// The first-frame attempts an open makes (see [`FIRST_FRAME_ATTEMPTS`]).
pub(crate) fn settle_first_frame(page: &mut PageSession) {
    for _ in 0..FIRST_FRAME_ATTEMPTS {
        match present_once(page) {
            Ok(FrameStep::Presented) => {
                page.live.clear_failure();
                return;
            }
            Ok(FrameStep::Waited) => continue,
            Err(failure) => {
                // Keep the session: the caller's frame loop may succeed on the next
                // attempt, and the status carries the reason either way.
                page.live.note_failure(failure);
                return;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Opening
// ---------------------------------------------------------------------------
pub(crate) async fn start_impl(
    canvas_id: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
) -> Result<String, JsValue> {
    begin_start()?;
    match start_session(canvas_id, css_w, css_h, dpr, SYNTHETIC_LABEL, SYNTHETIC_DWG).await {
        Ok(page) => {
            let status = page_with_status(&page);
            install_live(page);
            crate::events::flush_live();
            Ok(status)
        }
        Err(failure) => Err(fail_start(failure)),
    }
}
/// Start the session with **no document** (the production page carrier's start
/// page). The first `open_bytes` replaces that empty document in place.
pub(crate) async fn start_empty_impl(
    canvas_id: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
) -> Result<String, JsValue> {
    begin_start()?;
    match start_empty_session(canvas_id, css_w, css_h, dpr).await {
        Ok(page) => {
            let status = page_with_status(&page);
            install_live(page);
            crate::events::flush_live();
            Ok(status)
        }
        Err(failure) => Err(fail_start(failure)),
    }
}
pub(crate) async fn open_bytes_impl(
    canvas_id: &str,
    label: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
    bytes: &[u8],
) -> Result<String, JsValue> {
    // A live session replaces its document in place (the desktop open); there is no
    // second session and no second presenter.
    let live_exists = STATE.with(|cell| matches!(&*cell.borrow(), State::Live(_)));
    if live_exists {
        let metrics = Metrics::new(css_w, css_h, dpr)
            .map_err(|message| document_failure(Failure::new(STEP_VIEWPORT, message)))?;
        let outcome = with_live(|page| {
            let outcome = replace_document(page, label, bytes, metrics);
            match outcome {
                Ok(()) => Ok(page_with_status(page)),
                Err(failure) => {
                    page.live.note_failure(failure.clone());
                    Err(reject(&failure))
                }
            }
        })
        .unwrap_or_else(|| Err(reject(&no_session(live::STEP_IMPORT))));
        crate::events::flush_live();
        return outcome;
    }
    // No session yet: the first open builds one (the page may open a file before it
    // starts the fixture).
    begin_start()?;
    match start_session(canvas_id, css_w, css_h, dpr, label, bytes).await {
        Ok(page) => {
            let status = page_with_status(&page);
            install_live(page);
            crate::events::flush_live();
            Ok(status)
        }
        Err(failure) => Err(fail_start(failure)),
    }
}
/// Replace the document of a live session, re-sizing the presenter if asked.
pub(crate) fn replace_document(
    page: &mut PageSession,
    label: &str,
    bytes: &[u8],
    metrics: Metrics,
) -> Result<(), Failure> {
    let physical = metrics
        .physical()
        .map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
    page.presenter
        .resize(physical)
        .map_err(|error| Failure::new(live::STEP_PRESENT, error.to_string()))?;
    page.live.set_metrics(metrics)?;
    page.live.replace_document(label, bytes, &heap_gauge)?;
    settle_first_frame(page);
    Ok(())
}
/// Everything an open does after the slot is claimed (no state borrow across the
/// presenter await).
pub(crate) async fn start_session(
    canvas_id: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
    label: &str,
    bytes: &[u8],
) -> Result<PageSession, Failure> {
    let metrics =
        Metrics::new(css_w, css_h, dpr).map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
    let (presenter, render) = presenter_for(canvas_id, metrics).await?;
    let live = Live::install(render, browser_clock(), label, bytes, metrics, &heap_gauge)?;
    let mut page = PageSession { live, presenter };
    settle_first_frame(&mut page);
    Ok(page)
}
/// The start-page session: the same carrier, no document to deliver.
pub(crate) async fn start_empty_session(
    canvas_id: &str,
    css_w: f64,
    css_h: f64,
    dpr: f64,
) -> Result<PageSession, Failure> {
    let metrics =
        Metrics::new(css_w, css_h, dpr).map_err(|message| Failure::new(STEP_VIEWPORT, message))?;
    let (presenter, render) = presenter_for(canvas_id, metrics).await?;
    let live = Live::install_empty(render, browser_clock(), metrics, &heap_gauge)?;
    let mut page = PageSession { live, presenter };
    settle_first_frame(&mut page);
    Ok(page)
}
