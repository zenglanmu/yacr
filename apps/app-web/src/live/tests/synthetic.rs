#![allow(unused_imports, unused_macros)]
use super::*;

/// The compiled-in synthetic fixture: four `LINE`s, no text and no raster image.
pub(crate) const SYNTHETIC: &[u8] =
    include_bytes!("../../../../../fixtures/dwg/synthetic-four-lines.dwg");
/// A monotonic millisecond clock (the host-target stand-in for
/// `performance.now()`), so the session's request pump sees a real progression.
pub(crate) fn monotonic_clock() -> RequestClock {
    let millis = Cell::new(0.0_f64);
    Rc::new(move || {
        let now = millis.get();
        millis.set(now + 0.05);
        now
    })
}
/// The heap gauge a host test injects: a small, fixed module heap.
pub(crate) fn small_heap() -> Option<f64> {
    Some(2.0 * 1024.0 * 1024.0)
}
/// The fixture's metrics (800×600 CSS at dpr 1).
pub(crate) fn metrics() -> Metrics {
    Metrics::new(800.0, 600.0, 1.0).expect("valid metrics")
}
/// The production session over the synthetic fixture, built exactly as `start`
/// builds it (minus the device and the presenter).
pub(crate) fn live() -> Live {
    Live::install(
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        SYNTHETIC_LABEL,
        SYNTHETIC,
        metrics(),
        &small_heap,
    )
    .expect("the synthetic fixture installs through the production path")
}
/// The same session, without the wrapper: for tests that only need the `CadSession`.
pub(crate) fn fixture_session() -> CadSession {
    live().session
}
/// A persisted constrained sketch (four LINEs + `tables/constraints.json`).
pub(crate) const CONSTRAINED: &[u8] =
    include_bytes!("../../../../desktop-ui/test/fixtures/mechanical-constrained-sketch.ymodel");
/// The presenter facts of a host test (no GPU: the numbers are injected, and the
/// adapter name says so).
pub(crate) fn facts() -> PresenterFacts {
    PresenterFacts {
        backend: "gl".to_string(),
        adapter: "host-test adapter (no device)".to_string(),
        format: "Bgra8Unorm".to_string(),
        target: "html-canvas",
        isolation: "main-thread",
        physical: (800, 600),
        presented: 3,
        configure_count: 1,
    }
}
/// One primary click (press + release in the same place) at a canvas position.
pub(crate) fn click(live: &mut Live, at: [f64; 2]) {
    for (kind, button) in [
        (InputKind::PointerDown, Some(0)),
        (InputKind::PointerUp, Some(0)),
    ] {
        let sequence = live.input.next_sequence();
        let input = input::pointer(sequence, kind, at, button);
        live.probe(&input).expect("a primary click is accepted");
    }
}

// ---------------------------------------------------------------------------
// Build + replace
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_start_page_session_holds_no_document_and_publishes_no_identity() {
    let live = Live::install_empty(
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        metrics(),
        &small_heap,
    )
    .expect("the start-page session builds without a document");

    let status = live.cad_status(&facts());
    assert_eq!(status.document_label, None, "no document was opened");
    assert_eq!(status.entity_count, None, "nothing was imported");
    assert!(!status.can_fit, "an empty session has nothing to fit");
    assert!(status.can_new, "NEW is the way out of the start page");

    let mut live = live;
    live.tick()
        .expect("the owner tick runs with no document (the start page)");

    // The wire omits `canvasSession`: the chrome keys the start panel on the
    // absence of a drawing identity, not on an empty label.
    let wire: serde_json::Value =
        serde_json::from_str(&live.shell_status_json(&facts())).expect("valid JSON");
    assert_eq!(wire["documentLabel"], serde_json::json!(null));
    assert!(wire.get("canvasSession").is_none(), "{wire}");
    assert_eq!(wire["hostProfile"]["orbit"], serde_json::json!(true));

    // The first open is the ordinary in-place replacement.
    live.replace_document(SYNTHETIC_LABEL, SYNTHETIC, &small_heap)
        .expect("the first open installs a document");
    let opened = live.cad_status(&facts());
    assert_eq!(opened.document_label.as_deref(), Some(SYNTHETIC_LABEL));
    assert_eq!(opened.entity_count, Some(4));
    let wire: serde_json::Value =
        serde_json::from_str(&live.shell_status_json(&facts())).expect("valid JSON");
    assert_eq!(
        wire["canvasSession"]["label"],
        serde_json::json!(SYNTHETIC_LABEL)
    );
}
#[test]
pub(crate) fn the_production_session_holds_the_fixture_and_reports_its_own_facts() {
    let live = live();
    let status = live.cad_status(&facts());
    assert_eq!(status.document_label.as_deref(), Some(SYNTHETIC_LABEL));
    assert_eq!(status.entity_count, Some(4), "four LINEs in the fixture");
    assert_eq!(status.import_count, 1);
    assert_eq!(status.tool, None);
    assert_eq!(status.selection.count, 0);
    assert!(
        status.can_fit,
        "a delivered document can be refit (the session's own projection)"
    );
    // The carrier performs save/plot itself (the session exports and the download
    // adapter owns the bytes) and New installs a blank document locally; only the
    // session-drivable picker is absent.
    assert!(status.can_save && status.can_plot);
    assert!(status.can_new && !status.can_open);
    assert_eq!(status.error, None);
    // The database is retained: that is what makes the facts above real. The two
    // flags describe two carriers, so they are asserted as the constants they are.
    const { assert!(DB_RETAINED) };
    const {
        assert!(
            !budget::DB_RETAINED,
            "the viewer (worker carrier) still releases its database"
        )
    };
    let document: serde_json::Value =
        serde_json::from_str(&live.document_json(&facts(), small_heap())).expect("valid JSON");
    assert_eq!(document["label"], serde_json::json!(SYNTHETIC_LABEL));
    assert_eq!(document["entityCount"], serde_json::json!(4));
    assert_eq!(document["db_retained"], serde_json::json!(true));
    assert_eq!(document["ok"], serde_json::json!(true));
}
#[test]
pub(crate) fn open_bytes_replaces_the_document_in_place_and_keeps_the_session() {
    let mut live = live();
    let before = live.cad_status(&facts()).import_count;
    live.replace_document("second.dwg", SYNTHETIC, &small_heap)
        .expect("a valid drawing replaces the open document");
    let status = live.cad_status(&facts());
    assert_eq!(status.document_label.as_deref(), Some("second.dwg"));
    assert_eq!(
        status.import_count,
        before + 1,
        "a replacement is a second successful import (the device, presenter and session survive)"
    );
    assert_eq!(status.entity_count, Some(4), "same bytes, same document");
    assert_eq!(live.label, "second.dwg");
    assert_eq!(live.bytes, SYNTHETIC.len());
    assert_eq!(status.error, None);
}
#[test]
pub(crate) fn a_refused_replacement_leaves_the_open_document_and_its_status_intact() {
    let mut live = live();
    let error = live
        .replace_document("garbage.dwg", b"this is not a DWG file", &small_heap)
        .expect_err("an unparseable file is refused");
    assert_eq!(error.step, STEP_IMPORT);
    // The session still reports the previous document, and the failure is not
    // recorded as a session error (the open simply did not happen).
    let status = live.cad_status(&facts());
    assert_eq!(status.document_label.as_deref(), Some(SYNTHETIC_LABEL));
    assert_eq!(status.entity_count, Some(4));
    assert_eq!(status.import_count, 1);
}

// ---------------------------------------------------------------------------
// Budgets
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_input_byte_budget_refuses_before_anything_is_parsed() {
    // One byte over the cap: the refusal must happen before the importer runs, so
    // the "file" can be bytes that would never parse.
    let oversized = vec![0_u8; budget::MAX_INPUT_BYTES + 1];
    let mut live = live();
    let before = live.cad_status(&facts());
    let error = live
        .replace_document("huge.dwg", &oversized, &small_heap)
        .expect_err("over MAX_INPUT_BYTES is refused");
    assert_eq!(error.step, STEP_BUDGET);
    let refusal = error.budget.expect("the structured numbers travel with it");
    assert_eq!(refusal.name, "MAX_INPUT_BYTES");
    assert_eq!(refusal.limit_bytes, budget::MAX_INPUT_BYTES as f64);
    assert_eq!(refusal.measured_bytes, (budget::MAX_INPUT_BYTES + 1) as f64);
    // The viewer's own message shape: the label, the budget, the measurement.
    assert!(refusal.message.contains("huge.dwg"), "{}", refusal.message);
    assert!(
        refusal.message.contains("MAX_INPUT_BYTES"),
        "{}",
        refusal.message
    );
    assert!(
        refusal.message.contains("not parsed"),
        "{}",
        refusal.message
    );
    assert!(refusal.message.contains("unchanged"), "{}", refusal.message);
    // Nothing changed.
    let after = live.cad_status(&facts());
    assert_eq!(after.document_label.as_deref(), Some(SYNTHETIC_LABEL));
    assert_eq!(after.import_count, before.import_count);
}
#[test]
pub(crate) fn the_heap_budget_refuses_before_another_document_is_installed() {
    // A module heap already above MAX_WASM_HEAP_BYTES: another document could only
    // push the module toward the 4 GiB abort, so the install is refused and nothing
    // is touched.
    let over = budget::MAX_WASM_HEAP_BYTES + 4096.0;
    let gauge = move || Some(over);
    let mut live = live();
    let error = live
        .replace_document("another.dwg", SYNTHETIC, &gauge)
        .expect_err("an over-budget heap refuses the install");
    assert_eq!(error.step, STEP_BUDGET);
    let refusal = error.budget.expect("structured numbers");
    assert_eq!(refusal.name, "MAX_WASM_HEAP_BYTES");
    assert_eq!(refusal.measured_bytes, over);
    assert!(
        refusal.message.contains("before any GPU upload"),
        "{}",
        refusal.message
    );
    assert_eq!(
        live.cad_status(&facts()).import_count,
        1,
        "no document was installed"
    );

    // The same heap also refuses the very first install (a fresh module already over
    // the cap has no honest path to a complete frame).
    let refused = Live::install(
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        SYNTHETIC_LABEL,
        SYNTHETIC,
        metrics(),
        &gauge,
    )
    .err()
    .expect("over budget");
    assert_eq!(refused.step, STEP_BUDGET);
}
#[test]
pub(crate) fn a_post_install_measurement_over_the_cap_is_reported_not_ignored() {
    // The carrier cannot undo a delivered open, so an over-budget *measurement* after
    // the install is published (with the limit and the number) instead of being
    // swallowed or quietly turning the cap up.
    let reads = Cell::new(0_u32);
    let gauge = move || {
        reads.set(reads.get() + 1);
        // The pre-install checks see a small heap; the post-install read sees the
        // retained session's real (over-cap) footprint.
        if reads.get() <= 1 {
            Some(1024.0)
        } else {
            Some(budget::MAX_WASM_HEAP_BYTES + 1.0)
        }
    };
    let live = Live::install(
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        SYNTHETIC_LABEL,
        SYNTHETIC,
        metrics(),
        &gauge,
    )
    .expect("the pre-install heap admitted the file");
    let refusal = live
        .over_budget
        .as_ref()
        .expect("the measurement is published");
    assert_eq!(refusal.name, "MAX_WASM_HEAP_BYTES");
    let status: serde_json::Value =
        serde_json::from_str(&live.canvas_status_json(&facts(), Some(refusal.measured_bytes)))
            .expect("valid JSON");
    assert_eq!(
        status["over_budget"]["name"],
        serde_json::json!("MAX_WASM_HEAP_BYTES")
    );
    assert_eq!(
        status["over_budget"]["measured_bytes"],
        serde_json::json!(budget::MAX_WASM_HEAP_BYTES + 1.0)
    );
}

// ---------------------------------------------------------------------------
// The wire surface
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn a_command_reaches_the_real_router_and_moves_the_status() {
    let mut live = live();
    live.command("LINE")
        .expect("LINE is admitted by the router");
    let status = live.cad_status(&facts());
    let tool = status.tool.expect("LINE begins a draw capture");
    assert!(tool.key.starts_with("draw."), "{}", tool.key);
    assert!(
        !status.command_log.is_empty(),
        "the router echo is the session's command log"
    );
    live.command("CANCEL").expect("CANCEL ends the capture");
    assert!(live.cad_status(&facts()).tool.is_none());
}
#[test]
pub(crate) fn the_vocabulary_the_carrier_advertises_is_what_the_router_executes() {
    // A name the old carrier refused is now executed by the same session: `PAN` is
    // an admitted selector, and the router's own refusal for an unknown name is the
    // desktop one.
    let mut live = live();
    live.command("PAN").expect("PAN is admitted (modal pan)");
    live.command("CANCEL").expect("CANCEL ends the modal pan");
    let error = live
        .command("FLOOPY")
        .expect_err("an unknown name is refused");
    assert!(error.message.contains("FLOOPY"), "{}", error.message);
}
#[test]
pub(crate) fn imageauthoring_commands_are_refused_before_they_touch_the_drawing() {
    let mut live = live();
    for line in [
        "IMAGEATTACH textures/logo.png 0 0 10 10 1",
        "IMAGECLIP 0 0 10 10",
    ] {
        let error = live.command(line).expect_err("no image decoder here");
        assert!(
            error.message.contains(crate::platform::UNSUPPORTED_IMAGES),
            "{}",
            error.message
        );
        assert!(
            error
                .message
                .contains(crate::platform::IMAGE_COMMAND_UNSUPPORTED),
            "{}",
            error.message
        );
    }
}

// ---------------------------------------------------------------------------
// Popups
// ---------------------------------------------------------------------------
