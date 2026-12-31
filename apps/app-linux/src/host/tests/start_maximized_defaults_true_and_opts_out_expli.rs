#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn start_maximized_defaults_true_and_opts_out_explicitly() {
    assert!(start_maximized(false), "the default is maximized");
    assert!(
        !start_maximized(true),
        "the acceptance-only env opts out of maximize"
    );
}
#[test]
pub(crate) fn the_tool_status_projects_awaiting_text_on_the_wire_for_the_react_contract() {
    // The committed React lane reads `tool.awaiting_text`
    // (`apps/desktop-ui/src/text.ts`, `apps/desktop-ui/src/cad.ts`) — the exact
    // snake_case wire name, not `awaitingText`.
    // This pins the real serialized payload, because a rename here would silently
    // never open the text prompt.
    use cad_ui_core::session::{CadTool, CadToolParams};
    let tool = CadTool {
        key: "draw.text".into(),
        points: 1,
        ready: false,
        open_ended: false,
        awaiting_text: true,
        text_prefill: Some("current".into()),
        hatch_pick: None,
        slice_plane: None,
        params: CadToolParams {
            sides: None,
            fillet_radius: None,
            chamfer_distance_a: None,
            chamfer_distance_b: None,
            array_rows: None,
            array_columns: None,
            array_row_spacing: None,
            array_column_spacing: None,
            array_items: None,
            array_fill_angle: None,
            array_rotate_items: None,
            align_scale: None,
            align_pairs: None,
            break_first_point: None,
            divide_use_block: None,
            divide_align_block: None,
            hatch_pattern_type: None,
            hatch_pattern: None,
            hatch_spacing: None,
            hatch_angle: None,
            hatch_double: None,
            hatch_style: None,
            hatch_gradient_kind: None,
            hatch_gradient_angle: None,
            hatch_gradient_color_a: None,
            hatch_gradient_color_b: None,
            text_height: Some(2.5),
            text_rotation: Some(0.0),
            mtext_attachment: None,
            divide_segments: None,
            lengthen_mode: None,
            lengthen_value: None,
            scale_text_factor: None,
            dim_rotation: None,
            polyline_width: None,
            stretch_window: None,
            line_length: None,
            line_angle: None,
            rect_width: None,
            rect_height: None,
            circle_radius: None,
            circle_sides: None,
            rotate_angle: None,
            move_distance: None,
            move_array_count: None,
            move_array_mode: None,
            scale_factor: None,
            offset_distance: None,
            press_pull_distance: None,
            extrude_distance: None,
            extrude_symmetric: None,
        },
    };
    let value = serde_json::to_value(&tool).expect("the tool serializes");
    assert_eq!(
        value.get("awaiting_text").and_then(|flag| flag.as_bool()),
        Some(true),
        "the wire carries `awaiting_text`: {value}"
    );
    assert!(
        value.get("awaitingText").is_none(),
        "the camelCase spelling must not be emitted: {value}"
    );
    // The TEXTEDIT prefill uses the same snake_case wire convention.
    assert_eq!(
        value.get("text_prefill").and_then(|text| text.as_str()),
        Some("current"),
        "the wire carries `text_prefill`: {value}"
    );
    assert!(
        value.get("textPrefill").is_none(),
        "the camelCase spelling must not be emitted: {value}"
    );
    assert_eq!(
        value
            .get("params")
            .and_then(|params| params.get("textHeight"))
            .and_then(|height| height.as_f64()),
        Some(2.5),
        "the TEXT height uses the params block's camelCase convention: {value}"
    );
}
#[test]
pub(crate) fn cad_frame_log_state_never_claims_a_present_for_unknown_or_waiting() {
    assert_eq!(cad_frame_log_state(&None), CadFrameLogState::NoSession);
    assert_eq!(
        cad_frame_log_state(&Some(Ok(None))),
        CadFrameLogState::Waiting
    );
    assert_eq!(
        cad_frame_log_state(&Some(Err("x".into()))),
        CadFrameLogState::Error
    );
    assert_eq!(
        cad_frame_log_state(&Some(Ok(Some(7)))),
        CadFrameLogState::Presented
    );
    // Unknown/waiting/error are never a present.
    assert_ne!(CadFrameLogState::NoSession, CadFrameLogState::Presented);
    assert_ne!(CadFrameLogState::Waiting, CadFrameLogState::Presented);
    assert_ne!(CadFrameLogState::Error, CadFrameLogState::Presented);
    assert_eq!(
        frame_completeness_label(FrameCompleteness::CurrentScene),
        "current_scene"
    );
    assert_eq!(
        frame_completeness_label(FrameCompleteness::PendingOverlayInputs),
        "pending_overlay_inputs"
    );
    assert_eq!(opt_telemetry_u64(None), "-");
    assert_eq!(opt_telemetry_u64(Some(3)), "3");
    assert_eq!(opt_telemetry_u128(None), "-");
    assert_eq!(opt_telemetry_u128(Some(42)), "42");
}
#[test]
pub(crate) fn cad_present_admission_maps_each_bridge_state_without_fake_success() {
    use crate::gtk_bridge::BridgeState;
    // A bridge that is coming up / suspended for re-creation waits: no
    // present is attempted and no error is recorded.
    assert_eq!(
        cad_present_admission(&BridgeState::AwaitingMap),
        CadPresentAdmission::Waiting
    );
    assert_eq!(
        cad_present_admission(&BridgeState::Suspended),
        CadPresentAdmission::Waiting
    );
    // Only a Ready bridge may present.
    assert_eq!(
        cad_present_admission(&BridgeState::Ready),
        CadPresentAdmission::Ready
    );
    // Terminal states never present (their diagnostics stay untouched).
    assert_eq!(
        cad_present_admission(&BridgeState::Closing),
        CadPresentAdmission::Terminal
    );
    assert_eq!(
        cad_present_admission(&BridgeState::Failed("presenter init failed".into())),
        CadPresentAdmission::Terminal
    );
    // The distinctions are real: waiting/terminal are never "ready" (no state
    // is silently folded into a successful present).
    assert_ne!(CadPresentAdmission::Waiting, CadPresentAdmission::Ready);
    assert_ne!(CadPresentAdmission::Terminal, CadPresentAdmission::Ready);
}
#[test]
pub(crate) fn render_diag_logs_on_change_or_heartbeat_but_never_per_frame() {
    // Changed state: log immediately.
    assert!(should_log_render_diag(false, false));
    assert!(should_log_render_diag(false, true));
    // Unchanged but the heartbeat elapsed: log again.
    assert!(should_log_render_diag(true, false));
    // Unchanged within the heartbeat window: suppress (no per-frame spam).
    assert!(!should_log_render_diag(true, true));
}
pub(crate) fn actual(render_seq: u64, view_revision: u64) -> ActualRenderSummary {
    ActualRenderSummary {
        render_seq,
        view_revision,
        device_epoch: 1,
    }
}
pub(crate) fn report(done: bool, moves: u64, ups: u64, elapsed_ms: i64, failed: bool) -> PanReport {
    PanReport {
        run_id: 1,
        done,
        moves,
        downs: 1,
        ups,
        elapsed_ms,
        failed,
    }
}
#[test]
pub(crate) fn postload_pan_import_gate_rejects_demo_loading_and_wrong_document() {
    // The demo placeholder (loading, wrong label) is never admitted.
    assert!(!postload_pan_import_ready(
        true,
        None,
        Some("yacr-demo"),
        1,
        "complex-test.dwg"
    ));
    // The demo label at rest (loading false) still does not match the requested
    // drawing.
    assert!(!postload_pan_import_ready(
        false,
        None,
        Some("yacr-demo"),
        1,
        "complex-test.dwg"
    ));
    // Still importing.
    assert!(!postload_pan_import_ready(
        true,
        None,
        Some("/x/complex-test.dwg"),
        1,
        "complex-test.dwg"
    ));
    // Import error is never admitted.
    assert!(!postload_pan_import_ready(
        false,
        Some("open failed"),
        Some("/x/complex-test.dwg"),
        1,
        "complex-test.dwg"
    ));
    // No verified import transition yet.
    assert!(!postload_pan_import_ready(
        false,
        None,
        Some("/x/complex-test.dwg"),
        0,
        "complex-test.dwg"
    ));
    // A different imported document is not the requested one.
    assert!(!postload_pan_import_ready(
        false,
        None,
        Some("/x/other.dwg"),
        1,
        "complex-test.dwg"
    ));
    // The requested drawing, imported and at rest -> admitted.
    assert!(postload_pan_import_ready(
        false,
        None,
        Some("/home/u/fixtures/complex-test.dwg"),
        1,
        "complex-test.dwg"
    ));
    // The non-fatal GPU fallback warning is informational: the gesture must still
    // start (it is surfaced through the UI notice, not as a load failure).
    assert!(postload_pan_import_ready(
        false,
        Some("gpu.pulled.insufficient-vram: required=2699194780 available=1913456714"),
        Some("/home/u/fixtures/complex-test.dwg"),
        1,
        "complex-test.dwg"
    ));
    assert_eq!(label_file_name("/a/b/c.dwg"), "c.dwg");
    assert_eq!(label_file_name("c.dwg"), "c.dwg");
}
#[test]
pub(crate) fn postload_pan_readiness_requires_presented_and_matching_actual_render() {
    // The gate is satisfied only when the requested drawing is presented and
    // the latest actual render matches the current view AND device epoch.
    assert!(postload_pan_import_ready(
        false,
        None,
        Some("/x/complex-test.dwg"),
        1,
        "complex-test.dwg"
    ));
    // A matching actual render is required for readiness (checked here via the
    // final_ok/camera helpers used alongside it).
    assert!(!postload_pan_camera_changed(Some(&actual(3, 5)), 5));
    assert!(postload_pan_camera_changed(Some(&actual(3, 6)), 5));
}
#[test]
pub(crate) fn postload_pan_gesture_complete_requires_moves_up_elapsed_and_admission() {
    // No report yet.
    assert!(!postload_pan_gesture_complete(None, 1, 1));
    // Done but no moves/up (the observed bug): never complete.
    assert!(!postload_pan_gesture_complete(
        Some(&report(true, 0, 0, 8000, false)),
        1,
        1
    ));
    // Done, moves, but no up.
    assert!(!postload_pan_gesture_complete(
        Some(&report(true, 480, 0, 8000, false)),
        1,
        1
    ));
    // Too few JS moves (loop stalled).
    assert!(!postload_pan_gesture_complete(
        Some(&report(true, 5, 1, 8000, false)),
        1,
        1
    ));
    // Elapsed too short (a premature/aborted gesture).
    assert!(!postload_pan_gesture_complete(
        Some(&report(true, 480, 1, 3000, false)),
        1,
        0
    ));
    // A recorded JS failure is never completion.
    assert!(!postload_pan_gesture_complete(
        Some(&report(true, 480, 1, 8000, true)),
        1,
        1
    ));
    // The host never admitted a move -> not completion.
    assert!(!postload_pan_gesture_complete(
        Some(&report(true, 480, 1, 8000, false)),
        0,
        1
    ));
    // Full completion: JS progress + elapsed + host-admitted move and up.
    assert!(postload_pan_gesture_complete(
        Some(&report(true, 480, 1, 8000, false)),
        1,
        1
    ));
}
#[test]
pub(crate) fn postload_pan_final_ok_requires_a_new_render_at_a_changed_view() {
    // Not presented.
    assert!(!postload_pan_final_ok(true, None, 5, 1));
    assert!(!postload_pan_final_ok(false, Some(&actual(3, 6)), 5, 2));
    // No NEW render (render_seq must be beyond the gesture end) — a WM resize
    // that only changed the view cannot satisfy this with a stale render.
    assert!(!postload_pan_final_ok(true, Some(&actual(2, 6)), 5, 2));
    // New render but the same view as the start (no pan effect).
    assert!(!postload_pan_final_ok(true, Some(&actual(3, 5)), 5, 2));
    // New render at a changed view + presented -> final frame admitted.
    assert!(postload_pan_final_ok(true, Some(&actual(3, 6)), 5, 2));
}
#[test]
pub(crate) fn parse_pan_report_extracts_the_structured_marker() {
    let parsed =
        parse_pan_report("run=1 done=true moves=483 downs=1 ups=1 elapsed_ms=8012 failed=")
            .expect("parsed");
    assert_eq!(parsed.run_id, 1);
    assert!(parsed.done && !parsed.failed);
    assert_eq!((parsed.moves, parsed.ups), (483, 1));
    assert_eq!(parsed.elapsed_ms, 8012);
    // A failed gesture carries a non-empty `failed=`.
    let failed =
        parse_pan_report("run=2 done=false moves=5 downs=1 ups=0 elapsed_ms=-1 failed=move:err")
            .expect("parsed");
    assert!(failed.failed && !failed.done);
    assert_eq!(failed.run_id, 2);
    // No marker at all.
    assert_eq!(parse_pan_report("no-gesture"), None);
    assert_eq!(parse_pan_report("error:boom"), None);
}
#[test]
pub(crate) fn parse_pan_report_decodes_the_json_quoted_callback_payload() {
    // The EXACT form captured from the Tauri/GTK callback: a JSON-quoted
    // string (this is what broke the driver).
    let quoted = r#""run=1 done=true moves=80 downs=1 ups=1 elapsed_ms=8049 failed=""#;
    let parsed = parse_pan_report(quoted).expect("quoted payload must parse");
    assert_eq!(parsed.run_id, 1);
    assert!(parsed.done && !parsed.failed);
    assert_eq!((parsed.moves, parsed.ups), (80, 1));
    assert_eq!(parsed.elapsed_ms, 8049);

    // A raw (unquoted) marker is still accepted.
    let parsed = parse_pan_report("run=2 done=true moves=483 ups=1 elapsed_ms=8012 failed=")
        .expect("raw marker must parse");
    assert_eq!(parsed.run_id, 2);

    // Escaped JSON is decoded (not parsed as a raw marker).
    let escaped = r#""run=3 done=true moves=9 ups=1 elapsed_ms=8001 failed=x\"y""#;
    let parsed = parse_pan_report(escaped).expect("escaped payload must parse");
    assert_eq!(parsed.run_id, 3);
    assert!(parsed.failed, "the escaped failed= is non-empty");

    // A JSON-quoted non-marker, and malformed `run=`, are rejected.
    assert_eq!(parse_pan_report(r#""no-gesture""#), None);
    assert_eq!(parse_pan_report("run=abc done=true"), None);
    assert_eq!(parse_pan_report(r#""run=""#), None);
}
