#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn open_popup_answers_a_real_acknowledgement_and_gates_the_input() {
    let mut live = live();
    let ack = {
        let mut popups = LivePopups::new(&live);
        popups.open("about").expect("about is allowlisted")
    };
    assert!(ack.accepted);
    assert_eq!(ack.kind, "about");
    assert!(!ack.existing, "a fresh open");
    assert_eq!(ack.popup_label, "popup-1");
    let payload = ack.payload.expect("about carries the build facts");
    match payload {
        cad_ui_core::popup::PopupPayload::About { version, build } => {
            assert!(!version.is_empty(), "the workspace version");
            assert!(build == "debug" || build == "release", "{build}");
        }
        other => panic!("about must carry the About payload, got {other:?}"),
    }
    // The gate is projected into the status, and it refuses CAD input by name.
    assert!(live.popups.modal_open());
    let status = live.cad_status(&facts());
    let popup = status.popup.expect("the open popup is projected");
    assert_eq!(popup.kind, "about");
    let refusal = live
        .probe(&input::pointer(
            99,
            InputKind::PointerDown,
            [10.0, 10.0],
            Some(0),
        ))
        .expect_err("the modal gate refuses pointer input");
    assert_eq!(refusal.message, POPUP_MODAL_OPEN);

    // A second open reports the existing popup instead of opening another one.
    let again = {
        let mut popups = LivePopups::new(&live);
        popups
            .open("options")
            .expect("an open popup is reported, not replaced")
    };
    assert!(again.existing);
    assert_eq!(
        again.kind, "about",
        "the open popup is the one that answers"
    );

    // Close is idempotent and clears the gate.
    {
        let mut popups = LivePopups::new(&live);
        popups.close().expect("close");
        popups.close().expect("close is idempotent");
    }
    assert!(!live.popups.modal_open());
    assert!(live.cad_status(&facts()).popup.is_none());
    live.probe(&input::pointer(
        100,
        InputKind::PointerMove,
        [10.0, 10.0],
        None,
    ))
    .expect("input flows again once the gate is clear");
}
#[test]
pub(crate) fn the_text_edit_popup_derives_its_payload_from_the_selection_or_refuses() {
    // Nothing selected: the host refusal, and no gate is set.
    let live = live();
    let refusal = {
        let mut popups = LivePopups::new(&live);
        popups.open("textEdit").expect_err("no text is selected")
    };
    assert!(
        refusal.starts_with("popup.no_text_selection"),
        "the stable refusal names the requirement: {refusal}"
    );
    assert!(
        !live.popups.modal_open(),
        "a refused open leaves no gate behind"
    );
    // An unknown kind is refused by the allowlist before anything is touched.
    let unknown = {
        let mut popups = LivePopups::new(&live);
        popups
            .open("settings")
            .expect_err("not an allowlisted kind")
    };
    assert!(unknown.starts_with("popup.unknown_kind"), "{unknown}");
}

// ---------------------------------------------------------------------------
// Input
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn probe_input_draws_a_line_through_the_real_input_seam() {
    let mut live = live();
    live.command("LINE").expect("start the line tool");
    assert_eq!(live.cad_status(&facts()).entity_count, Some(4));
    // Two clicks in the drawing area: inside a capture each click is a point.
    click(&mut live, [200.0, 200.0]);
    click(&mut live, [500.0, 350.0]);
    live.command("CONFIRM").expect("confirm the two points");
    let status = live.cad_status(&facts());
    assert_eq!(
        status.entity_count,
        Some(5),
        "the confirmed LINE is a real entity in the session's database: {:?}",
        status.error
    );
    assert_eq!(status.tool, None, "the capture closed on confirm");
    assert_eq!(status.error, None);
}
#[test]
pub(crate) fn probe_input_refuses_a_position_it_cannot_use_instead_of_guessing() {
    let mut live = live();
    let mut input = input::pointer(1, InputKind::PointerDown, [0.0, 0.0], None);
    input.x = None;
    let refusal = live.probe(&input).expect_err("a pointer needs a position");
    assert_eq!(refusal.step, STEP_INPUT);
    let mut input = input::pointer(2, InputKind::PointerDown, [0.0, 0.0], Some(-1));
    input.button = Some(-1);
    let refusal = live
        .probe(&input)
        .expect_err("an undefined button is refused");
    assert!(
        refusal.message.contains("unsupported pointer button"),
        "{}",
        refusal.message
    );
}
#[test]
pub(crate) fn the_synthesized_pan_is_the_middle_drag_the_chrome_sends() {
    let mut live = live();
    let before = live.cad_status(&facts()).camera.expect("a 2D view");
    // A gesture is a press plus moves; the anchor is the viewport centre and the
    // delta accumulates, so nothing is lost to the drag threshold.
    for _ in 0..4 {
        live.pan_by([50.0, 0.0]).expect("a pan step");
    }
    assert!(
        live.input.pan_open(),
        "the press is retained across the calls"
    );
    live.close_pan_inputs();
    assert!(!live.input.pan_open(), "the gesture is closed");
    let after = live.cad_status(&facts()).camera.expect("still a 2D view");
    // 200 CSS px to the right moves the camera *left* by 200 × world_per_px.
    let expected = before.center[0] - 200.0 * after.scale;
    assert!(
        (after.center[0] - expected).abs() < 1e-6,
        "pan moved the camera to {:?}, expected x≈{expected} (before {:?})",
        after.center,
        before.center
    );
    assert!(
        (after.center[1] - before.center[1]).abs() < 1e-9,
        "no vertical pan"
    );
    assert!(
        (after.scale - before.scale).abs() < 1e-12,
        "a pan never zooms"
    );
}
#[test]
pub(crate) fn the_synthesized_zoom_is_one_wheel_event_about_the_cursor() {
    let mut live = live();
    let before = live.cad_status(&facts()).camera.expect("a 2D view");
    live.zoom_about(1.25, [400.0, 300.0])
        .expect("a wheel notch in");
    let after = live.cad_status(&facts()).camera.expect("a 2D view");
    assert!(
        (after.scale - before.scale / 1.25).abs() < 1e-9,
        "one 1.25× notch: {} -> {}",
        before.scale,
        after.scale
    );
    live.zoom_about(0.8, [400.0, 300.0])
        .expect("a wheel notch out");
    let back = live.cad_status(&facts()).camera.expect("a 2D view");
    assert!(
        (back.scale - before.scale).abs() < 1e-9,
        "the reciprocal step returns to the framing: {} vs {}",
        back.scale,
        before.scale
    );
}
#[test]
pub(crate) fn a_zoom_factor_the_wheel_would_clamp_is_refused_not_approximated() {
    let mut live = live();
    for factor in [0.1, 10.0, 0.0, -2.0, f64::NAN] {
        let error = live
            .zoom_about(factor, [400.0, 300.0])
            .expect_err("outside the host's wheel range");
        assert_eq!(error.step, STEP_NAVIGATION, "{factor}");
    }
    // …and nothing moved.
    assert_eq!(live.cad_status(&facts()).error, None);
}

// ---------------------------------------------------------------------------
// Status / document projections
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn the_canvas_status_reports_the_session_and_never_the_viewer_fields() {
    let live = live();
    let status: serde_json::Value =
        serde_json::from_str(&live.canvas_status_json(&facts(), small_heap())).expect("valid JSON");
    assert_eq!(status["ok"], serde_json::json!(true));
    assert_eq!(status["label"], serde_json::json!(SYNTHETIC_LABEL));
    assert_eq!(status["entityCount"], serde_json::json!(4));
    assert_eq!(status["target"], serde_json::json!("html-canvas"));
    assert_eq!(status["isolation"], serde_json::json!("main-thread"));
    assert_eq!(status["presented"], serde_json::json!(3));
    assert_eq!(status["db_retained"], serde_json::json!(true));
    // No draw count and no chunked upload on this carrier: absent or null, never a
    // number standing in for something nobody measured.
    assert_eq!(status["draws"], serde_json::json!(null));
    assert!(status.get("upload_chunks").is_none());
}
#[test]
pub(crate) fn a_failed_start_reports_the_step_and_the_marker() {
    let failure = Failure::new(STEP_WEBGL2, "request_adapter(html-canvas): no adapter");
    assert_eq!(failure.marker(), Some(WEBGL2_MARKER));
    let status: serde_json::Value =
        serde_json::from_str(&failure_status_json(&failure, small_heap())).expect("valid JSON");
    assert_eq!(status["ok"], serde_json::json!(false));
    assert_eq!(status["step"], serde_json::json!(STEP_WEBGL2));
    assert_eq!(status["marker"], serde_json::json!(WEBGL2_MARKER));
    assert_eq!(status["label"], serde_json::json!(null));
    // Only `webgl2` carries the marker.
    assert_eq!(Failure::new(STEP_IMPORT, "bad file").marker(), None);
}
#[test]
pub(crate) fn the_metrics_are_validated_like_the_viewer_does() {
    assert!(Metrics::new(f64::NAN, 600.0, 1.0).is_err());
    assert!(Metrics::new(0.0, 600.0, 1.0).is_err());
    assert!(Metrics::new(800.0, 600.0, 0.0).is_err());
    assert!(Metrics::new(800.0, 600.0, 1.0).is_ok());
    // A CSS size that rounds to nothing in physical pixels is refused.
    let tiny = Metrics::new(0.2, 0.2, 1.0).expect("positive");
    assert!(tiny.physical().is_err());
    assert_eq!(metrics().physical().expect("800x600"), (800, 600));
    assert_eq!(metrics().centre(), [400.0, 300.0]);
}
#[test]
pub(crate) fn a_persisted_constraint_graph_is_visible_in_the_status_after_open() {
    let live = Live::install(
        RenderSessionHandle::new(BackendPreference::WebGl2),
        monotonic_clock(),
        "mechanical-constrained-sketch.ymodel",
        CONSTRAINED,
        metrics(),
        &small_heap,
    )
    .expect("the constrained archive installs through the production path");
    let status = live.cad_status(&facts());
    assert_eq!(
        status.constraint_count, 13,
        "the session reloaded the graph"
    );
    assert_eq!(
        status.constraint_glyphs.len(),
        13,
        "one anchor per relation"
    );
    assert!(
        status
            .constraint_glyphs
            .iter()
            .all(|glyph| (0.0..=1.0).contains(&glyph.x) && (0.0..=1.0).contains(&glyph.y)),
        "glyph anchors are normalized viewport fractions"
    );
    let dimension = status
        .constraint_glyphs
        .iter()
        .find(|glyph| glyph.kind == "LENGTH")
        .expect("the persisted driving dimension is projected");
    assert_eq!(
        dimension.text.as_deref(),
        Some("9"),
        "the label is the saved driving value, not a re-measured guess"
    );
    let angle = status
        .constraint_glyphs
        .iter()
        .find(|glyph| glyph.kind == "ANGULAR")
        .expect("the persisted angular dimension is projected");
    assert_eq!(angle.text.as_deref(), Some("90°"));
    let radius = status
        .constraint_glyphs
        .iter()
        .find(|glyph| glyph.kind == "RADIUS")
        .expect("the persisted radial dimension is projected");
    assert_eq!(radius.text.as_deref(), Some("R2"));
}
#[test]
pub(crate) fn the_constrained_fixture_archive_contains_the_relation_table() {
    use cad_platform::DocumentArchive;
    let loaded = crate::ymodel_archive::ZipArchive::new()
        .read(CONSTRAINED)
        .expect("archive reads");
    let rows = loaded
        .snapshot
        .tables
        .get(cad_db::TableKind::Constraints)
        .expect("constraint table");
    assert_eq!(rows.len(), 13);
}
#[test]
pub(crate) fn the_archive_snapshot_installs_the_graph_into_a_controller() {
    use cad_platform::DocumentArchive;
    let loaded = crate::ymodel_archive::ZipArchive::new()
        .read(CONSTRAINED)
        .expect("archive reads");
    let mut controller =
        cad_app::host::HostController::with_blank_document([800.0, 600.0]).expect("blank");
    controller
        .install_snapshot(
            &loaded.snapshot,
            cad_app::PersistenceState::untitled(),
            Some("constrained".into()),
        )
        .expect("install");
    assert_eq!(controller.session.constraint_relations.len(), 13);
}
