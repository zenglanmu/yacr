//! Contract tests for the `dom-canvas` session descriptor relay.
//!
//! The relay is pure over an injected store (except for the one test that pins
//! the process-global reset seam), so the round-trip, the refusal and the label
//! bounds are unit-tested here.

use super::*;

fn wire(label: &str, batches: u64, draws: u64) -> CanvasSessionReport {
    CanvasSessionReport {
        label: label.to_string(),
        batches,
        draws,
    }
}

#[test]
fn a_report_round_trips_on_dom_canvas() {
    let store = CanvasSessionStore::new();
    let ack = report_for(SurfaceMode::DomCanvas, &store, &wire("plan.dwg", 3, 7))
        .expect("a dom-canvas report is accepted");

    assert!(ack.accepted);
    let stored = store.current().expect("the descriptor is stored");
    assert_eq!(stored.label, "plan.dwg");
    assert_eq!(stored.batches, 3);
    assert_eq!(stored.draws, 7);
    // The ack echoes exactly what was stored (after clamping).
    assert_eq!(ack.descriptor, stored);

    // The wire shape is the frozen three-field descriptor.
    let serialized = serde_json::to_value(&stored).expect("descriptor serializes");
    assert_eq!(serialized["label"], "plan.dwg");
    assert_eq!(serialized["batches"], 3);
    assert_eq!(serialized["draws"], 7);

    // The newest report wins: one descriptor, no history.
    report_for(SurfaceMode::DomCanvas, &store, &wire("second.dwg", 1, 2)).expect("accepted");
    assert_eq!(
        store.current().map(|descriptor| descriptor.label),
        Some("second.dwg".to_string())
    );
}

#[test]
fn a_report_is_refused_on_native_below_and_stores_nothing() {
    let store = CanvasSessionStore::new();
    let error = report_for(SurfaceMode::NativeBelow, &store, &wire("plan.dwg", 1, 1))
        .expect_err("native-below has no wasm session to report on");

    assert!(
        error.starts_with("unsupported_on_surface_mode"),
        "the reason must stay machine-readable: {error}"
    );
    assert!(error.contains(CANVAS_SESSION_STATUS_COMMAND), "{error}");
    assert!(error.contains("dom-canvas"), "{error}");
    assert!(error.contains("native-below"), "{error}");
    // No silent success: the refusal did not store anything.
    assert_eq!(store.current(), None);
    // The pure table says the same.
    assert_eq!(report_refusal(SurfaceMode::DomCanvas), None);
    assert!(report_refusal(SurfaceMode::NativeBelow).is_some());
}

#[test]
fn the_command_path_refuses_on_the_installed_native_below_carrier() {
    // Unit tests run before any `install_surface_mode` call, so the installed
    // carrier is the documented `native-below` default. This exercises the
    // real command entry (`report`), not just the pure table.
    assert_eq!(
        surface_mode(),
        SurfaceMode::NativeBelow,
        "this test pins the documented default carrier"
    );
    let error = report(&wire("plan.dwg", 1, 1)).expect_err("refused on native-below");
    assert!(error.starts_with("unsupported_on_surface_mode"), "{error}");
}

#[test]
fn the_reset_seam_forgets_the_process_global_descriptor() {
    // The only test that writes the process-global store: report a descriptor
    // into it directly (mode-independent), then clear through the seam the
    // reload/crash/exit hooks call.
    let descriptor = report_for(
        SurfaceMode::DomCanvas,
        global_store(),
        &wire("global.dwg", 2, 2),
    )
    .expect("accepted")
    .descriptor;
    assert_eq!(current_descriptor(), Some(descriptor));

    on_session_reset("reload");
    assert_eq!(current_descriptor(), None, "a reload must forget the name");

    // Idempotent: a second reset is a no-op, not an error.
    on_session_reset("reload");
    assert_eq!(current_descriptor(), None);

    // A store-level clear behaves the same (the seam is a thin wrapper).
    let store = CanvasSessionStore::new();
    report_for(SurfaceMode::DomCanvas, &store, &wire("x", 1, 1)).expect("accepted");
    store.clear();
    assert_eq!(store.current(), None);
}

#[test]
fn every_existing_reset_trigger_also_clears_the_descriptor() {
    // Source-structure contract: the three hooks that already reset the shell
    // state (page reload, renderer crash, process exit) must also forget the
    // descriptor, so no stale drawing name can outlive its session.
    let init = include_str!("../init.rs");
    assert_eq!(
        init.matches("canvas_session::on_session_reset(\"reload\")")
            .count(),
        1,
        "init.rs must clear the descriptor on the page-load/reload trigger"
    );

    let popup = include_str!("../popup.rs");
    assert!(
        popup
            .matches("canvas_session::on_session_reset(\"renderer-crash\")")
            .count()
            >= 1,
        "popup.rs must clear the descriptor on the renderer-crash trigger"
    );
    assert!(
        popup.contains("Some(false.to_value())"),
        "the web-process-crashed handler must return the gboolean GLib requires \
         (returning None panics the whole app while it handles the crash)"
    );
    assert!(
        popup.contains("web-process-terminated") && popup.contains("termination_reason"),
        "the host must listen to web-process-terminated so the crash reason is logged"
    );

    let entry = include_str!("../../entry.rs");
    assert_eq!(
        entry
            .matches("canvas_session::on_session_reset(\"exit\")")
            .count(),
        2,
        "entry.rs must clear the descriptor on ExitRequested and Exit"
    );
}

#[test]
fn labels_are_bounded_and_control_characters_are_dropped() {
    assert_eq!(sanitize_label("plain.dwg"), "plain.dwg");
    // Control characters never reach the chrome, and they do not cost the
    // rest of the name.
    assert_eq!(sanitize_label("a\nb\tc\u{0}d\u{7}e\u{1b}[31m"), "abcde[31m");
    assert_eq!(sanitize_label(""), "");

    // Exactly at the bound: unchanged, no marker.
    let exact = "x".repeat(MAX_LABEL_CHARS);
    assert_eq!(sanitize_label(&exact), exact);

    // One over: truncated **with an explicit marker**, still at the bound.
    let clamped = sanitize_label(&"y".repeat(MAX_LABEL_CHARS + 1));
    assert!(clamped.ends_with(TRUNCATION_MARKER), "{clamped}");
    assert_eq!(clamped.chars().count(), MAX_LABEL_CHARS);
    assert!(clamped.chars().filter(|c| *c == 'y').count() < MAX_LABEL_CHARS);

    // Counted in characters, not bytes: a multi-byte label is cut on a
    // character boundary and stays valid UTF-8.
    let cjk = sanitize_label(&"図".repeat(MAX_LABEL_CHARS + 5));
    assert_eq!(cjk.chars().count(), MAX_LABEL_CHARS);
    assert!(cjk.ends_with(TRUNCATION_MARKER));
    assert_eq!(cjk, sanitize_label(&cjk), "clamping is stable");

    // A label that is only control characters becomes empty, never a panic.
    assert_eq!(sanitize_label("\u{0}\u{1}\u{7f}"), "");
}

#[test]
fn counts_saturate_instead_of_overflowing() {
    assert_eq!(saturate(0), 0);
    assert_eq!(saturate(42), 42);
    assert_eq!(saturate(u64::from(u32::MAX)), u32::MAX);
    assert_eq!(saturate(u64::MAX), u32::MAX);

    let descriptor = wire("plan.dwg", u64::MAX, 7).descriptor();
    assert_eq!(descriptor.batches, u32::MAX);
    assert_eq!(descriptor.draws, 7);
}

#[test]
fn unknown_report_fields_are_ignored_so_the_session_can_grow() {
    let body = serde_json::json!({
        "label": "plan.dwg",
        "batches": 2,
        "draws": 4,
        "futureField": { "nested": [1, 2, 3] },
        "anotherOne": "ignored",
    });
    let parsed: CanvasSessionReport =
        serde_json::from_value(body).expect("unknown fields are ignored");
    let descriptor = parsed.descriptor();
    assert_eq!(descriptor.label, "plan.dwg");
    assert_eq!(descriptor.batches, 2);
    assert_eq!(descriptor.draws, 4);

    // A missing field is a default, not a hard failure of a display string.
    let sparse: CanvasSessionReport =
        serde_json::from_value(serde_json::json!({ "label": "plan.dwg" }))
            .expect("missing counts default");
    assert_eq!(sparse.descriptor().batches, 0);
    assert_eq!(sparse.descriptor().draws, 0);
}

#[test]
fn the_host_stores_only_the_descriptor_shape() {
    // Wire-shape guard: exactly the three relayed fields. A future change
    // cannot smuggle document state (entity counts, paths, geometry,
    // selection) into the descriptor without failing this test.
    let serialized = serde_json::to_value(wire("plan.dwg", 1, 2).descriptor()).expect("serializes");
    let mut keys: Vec<&str> = serialized
        .as_object()
        .expect("descriptor is an object")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, ["batches", "draws", "label"]);

    // Structural guard: the relay never touches a document authority. The
    // forbidden names are assembled at runtime so this test's own source is
    // not a false positive.
    let source = include_str!("../canvas_session.rs");
    for forbidden in [
        format!("Cad{}", "Session"),
        format!("cad_{}", "db"),
        format!("std::{}", "fs"),
        format!("Path{}", "Buf"),
        format!("entity_{}", "count"),
    ] {
        assert!(
            !source.contains(&forbidden),
            "the descriptor relay must not reference {forbidden}"
        );
    }
}
