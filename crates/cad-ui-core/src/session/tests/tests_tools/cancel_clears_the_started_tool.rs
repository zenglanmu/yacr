#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn cancel_clears_the_started_tool() {
    let session = fresh_session();
    session.command("LINE").expect("LINE is admitted");
    assert!(session.snapshot(None, None, 0).tool.is_some());
    session.command("CANCEL").expect("CANCEL is admitted");
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "CANCEL clears the active tool"
    );
    assert!(matches!(
        session.core.tool_snapshot(),
        cad_app::ToolSnapshot::Idle
    ));
    // NOTE (evidence honesty): this assertion is **post-state only** — after
    // `CANCEL` both the correct pre-submit sampling and the buggy post-submit
    // sampling leave the tool Idle, so it does not pin the sampling order. The
    // ordering decision itself is pinned by the pure `cancel_target` test in
    // `tests_input.rs`; a discriminating session-level test needs an observable
    // `dispatch_command` seam and is recorded as a follow-up in `docs/handoff-archive/`.
    assert!(!session.capturing());
}
#[test]
pub(crate) fn status_projects_the_best_snap_candidate_kind_or_none() {
    let session = fresh_session();
    // Idle: no point prompt, so no candidate kind is projected, never a
    // placeholder.
    assert_eq!(session.snapshot(None, None, 0).snap_kind, None);

    session.command("LINE").expect("LINE is admitted");
    // A live draw prompt with no cursor yet: still no candidate.
    assert_eq!(session.snapshot(None, None, 0).snap_kind, None);

    // The demo circle's 0° rim is a real quadrant candidate; the projection
    // reports the same best-candidate kind the snap overlay resolves.
    let rim = demo_circle_rim(&session);
    // AutoCAD 2024's initial OSMODE 4133 leaves quadrant (16) off, so the rim
    // resolves nothing until the bit is enabled explicitly.
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_osnap_mode(4133 | cad_app::SessionState::OSMODE_QUADRANT)
        .expect("quadrant bit is valid");
    session
        .core
        .controller
        .borrow_mut()
        .move_tool_cursor(rim)
        .expect("the cursor move is admitted");
    assert_eq!(
        session.snapshot(None, None, 0).snap_kind.as_deref(),
        Some("quadrant")
    );

    // Far from any geometry the honest `None` is reported, never a fabricated
    // kind.
    session
        .core
        .controller
        .borrow_mut()
        .move_tool_cursor(Point3 {
            x: 1_000_000.0,
            y: 1_000_000.0,
            z: 0.0,
        })
        .expect("a far cursor move is admitted");
    assert_eq!(session.snapshot(None, None, 0).snap_kind, None);
}
#[test]
pub(crate) fn a_second_cancel_stays_idle_safe() {
    // Idle-safety only: the host-cancel forwarding of this selector is not
    // observable from this harness (no live import exists here).
    let session = fresh_session();
    session.command("CANCEL").expect("CANCEL is admitted");
    session.command("CANCEL").expect("CANCEL stays admitted");
    assert!(matches!(
        session.core.tool_snapshot(),
        cad_app::ToolSnapshot::Idle
    ));
}
#[test]
pub(crate) fn unknown_command_is_still_refused_with_the_existing_reason() {
    let session = fresh_session();
    let before = session.snapshot(None, None, 0);
    let error = session.command("BOGUS").unwrap_err();
    assert_eq!(error, "unsupported CAD command: BOGUS");
    assert_eq!(session.snapshot(None, None, 0), before);
    assert_eq!(session.snapshot(None, None, 0).tool, None);
}
#[test]
pub(crate) fn a_click_inside_a_capture_captures_a_point_instead_of_selecting() {
    let press = primary_press([10.0, 20.0]);
    let up = pointer_at(InputKind::PointerUp, 2, [10.5, 20.0], None);
    let (requests, next) = plan_input(Some(press), &up, 7, ClickIntent::CapturePoint).unwrap();
    assert!(next.is_none(), "a release ends the press");
    assert_eq!(requests.len(), 2, "release then capture: {requests:?}");
    assert!(matches!(
        requests[0],
        InteractionRequest::Pointer {
            phase: PointerPhase::Up,
            ..
        }
    ));
    assert!(
        matches!(
            &requests[1],
            InteractionRequest::CapturePoint(PointInput::CanvasLocal {
                logical_position,
                metrics_revision,
            }) if *logical_position == [10.5, 20.0] && *metrics_revision == 7
        ),
        "a capture click carries the current revision: {requests:?}"
    );
    assert!(
        !requests
            .iter()
            .any(|request| matches!(request, InteractionRequest::SelectAt { .. })),
        "a click never captures and selects at once"
    );
}
#[test]
pub(crate) fn a_click_without_a_capture_still_selects() {
    let press = primary_press([10.0, 20.0]);
    let up = pointer_at(InputKind::PointerUp, 2, [10.5, 20.0], None);
    let (requests, _) = plan_input(Some(press), &up, 7, ClickIntent::SelectReplace).unwrap();
    assert!(matches!(
        requests[1],
        InteractionRequest::SelectAt {
            mode: SelectionMode::Replace,
            ..
        }
    ));
    assert!(
        !requests
            .iter()
            .any(|request| matches!(request, InteractionRequest::CapturePoint(_))),
        "an idle click must not capture"
    );
}
#[test]
pub(crate) fn a_preselection_click_adds_to_the_pending_boundary_set() {
    let press = primary_press([10.0, 20.0]);
    let up = pointer_at(InputKind::PointerUp, 2, [10.5, 20.0], None);
    let (requests, _) = plan_input(Some(press), &up, 7, ClickIntent::SelectAdd).unwrap();
    assert!(matches!(
        requests[1],
        InteractionRequest::SelectAt {
            mode: SelectionMode::Add,
            ..
        }
    ));
    assert!(
        !requests
            .iter()
            .any(|request| matches!(request, InteractionRequest::CapturePoint(_))),
        "a pre-selection click must select, never capture a point"
    );
}
#[test]
pub(crate) fn a_drag_inside_a_capture_neither_captures_nor_selects() {
    let press = primary_press([10.0, 20.0]);
    let far = pointer_at(
        InputKind::PointerUp,
        2,
        [10.0 + DRAG_THRESHOLD_LOGICAL_PX, 20.0],
        None,
    );
    let (requests, next) = plan_input(Some(press), &far, 7, ClickIntent::CapturePoint).unwrap();
    assert!(next.is_none());
    assert_eq!(
        requests.len(),
        1,
        "a dragged release is only the ordinary release: {requests:?}"
    );
    assert!(
        !requests.iter().any(|request| matches!(
            request,
            InteractionRequest::CapturePoint(_) | InteractionRequest::SelectAt { .. }
        )),
        "a drag never captures a point and never selects"
    );
}
#[test]
pub(crate) fn a_non_primary_click_inside_a_capture_never_captures() {
    let press = PointerPress {
        button: PointerButton::Middle,
        down: [10.0, 20.0],
        dragged: false,
    };
    let up = pointer_at(InputKind::PointerUp, 2, [10.0, 20.0], Some(BUTTON_MIDDLE));
    let (requests, _) = plan_input(Some(press), &up, 7, ClickIntent::CapturePoint).unwrap();
    assert_eq!(requests.len(), 1, "{requests:?}");
    assert!(!requests
        .iter()
        .any(|request| matches!(request, InteractionRequest::CapturePoint(_))));
}
#[test]
pub(crate) fn handle_input_captures_points_while_a_tool_is_active_and_status_reports_them() {
    let session = fresh_session();
    assert_eq!(
        session.snapshot(None, None, 0).tool,
        None,
        "an idle session has no active tool"
    );

    session.command("LINE").expect("LINE is admitted");
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("LINE is active");
    assert_eq!(tool.key, "draw.line");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);

    let click = |sequence: u64, pixel: [f64; 2], session: &CadSession| {
        session
            .handle_input(&pointer_at(InputKind::PointerDown, sequence, pixel, None))
            .expect("the press is admitted");
        session
            .handle_input(&pointer_at(InputKind::PointerUp, sequence + 1, pixel, None))
            .expect("the release is admitted");
    };

    click(1, [400.0, 300.0], &session);
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("LINE is active");
    assert_eq!(tool.points, 1, "a click in a capture captures one point");
    assert!(!tool.ready, "one point does not define a LINE");
    assert!(
        session
            .core
            .controller
            .borrow()
            .session
            .selection
            .is_empty(),
        "a capture click must not select"
    );

    click(3, [500.0, 350.0], &session);
    let tool = session
        .snapshot(None, None, 0)
        .tool
        .expect("LINE is active");
    assert_eq!(tool.points, 2, "a second click captures the end point");
    assert!(tool.ready, "two points define a LINE");
}
#[test]
pub(crate) fn cad_tool_open_ended_reports_only_the_open_arity_tools() {
    // ADR 0015 decision B (frozen frontend wire shape): `CadTool.openEnded` is
    // derived from the real `cad-app` arity model, `true` only for the
    // open-ended draw kinds (PLINE, SPLINE) while their capture is active and
    // `false` for every fixed-arity draw kind and every measurement tool. The
    // whole `tool` stays `null` when idle, exactly like `params.sides`.
    let idle = fresh_session();
    assert_eq!(
        idle.snapshot(None, None, 0).tool,
        None,
        "no active tool carries no `tool`/`openEnded` at all"
    );

    // PLINE is open-ended from the first point: it accepts more and finishes
    // with Enter, so the flag is `true` even before the minimum is reached.
    let pline = fresh_session();
    pline.command("PLINE").expect("PLINE is admitted");
    let tool = pline.snapshot(None, None, 0).tool.expect("PLINE is active");
    assert_eq!(tool.key, "draw.polyline");
    assert_eq!(tool.points, 0);
    assert!(
        tool.open_ended,
        "PLINE is an open-ended capture and reports openEnded"
    );

    // SPLINE is the other open-ended kind (at least four fit points).
    let spline = fresh_session();
    spline.command("SPLINE").expect("SPLINE is admitted");
    let tool = spline
        .snapshot(None, None, 0)
        .tool
        .expect("SPLINE is active");
    assert_eq!(tool.key, "draw.spline");
    assert!(tool.open_ended, "SPLINE is an open-ended capture");

    // LINE is the continuous-chain capture: at least two points, more accepted.
    let line = fresh_session();
    line.command("LINE").expect("LINE is admitted");
    let tool = line.snapshot(None, None, 0).tool.expect("LINE is active");
    assert_eq!(tool.key, "draw.line");
    assert!(tool.open_ended, "LINE is a continuous, open-ended chain");

    // A fixed-arity draw kind reports the honest `false`.
    let circle = fresh_session();
    circle.command("CIRCLE").expect("CIRCLE is admitted");
    let tool = circle
        .snapshot(None, None, 0)
        .tool
        .expect("CIRCLE is active");
    assert_eq!(tool.key, "draw.circle");
    assert!(!tool.open_ended, "CIRCLE has a fixed arity of two points");

    // A measurement tool is never open-ended either.
    let measure = fresh_session();
    measure.command("MEASURE").expect("MEASURE is admitted");
    let tool = measure
        .snapshot(None, None, 0)
        .tool
        .expect("MEASURE is active");
    assert_eq!(tool.key, "measure.distance");
    assert!(
        !tool.open_ended,
        "a measurement capture is never open-ended"
    );
}
#[test]
pub(crate) fn cad_tool_params_report_the_polygon_side_count_only_for_polygon() {
    // ADR 0015 decision C (frozen frontend wire shape): `CadTool.params.sides` is
    // present **only** for a POLYGON capture (the session sysvar, default 4) and
    // is `null` for every other active tool, so a stepper's enablement is derived
    // from `tool.key` and never from a stale local value.
    let idle = fresh_session();
    assert_eq!(
        idle.snapshot(None, None, 0).tool,
        None,
        "no active tool carries no `tool`/`params` block at all"
    );

    let polygon = fresh_session();
    polygon.command("POLYGON").expect("POLYGON is admitted");
    let tool = polygon
        .snapshot(None, None, 0)
        .tool
        .expect("POLYGON is active");
    assert_eq!(tool.key, "draw.polygon");
    assert_eq!(tool.points, 0);
    assert!(!tool.ready);
    assert_eq!(
        tool.params.sides,
        Some(4),
        "the POLYGON capture reports the session side count (default 4)"
    );

    // A different active tool reports `null`, never a carried-over value.
    let line = fresh_session();
    line.command("LINE").expect("LINE is admitted");
    let tool = line.snapshot(None, None, 0).tool.expect("LINE is active");
    assert_eq!(tool.key, "draw.line");
    assert_eq!(
        tool.params.sides, None,
        "a non-POLYGON draw tool reports null sides"
    );

    // A measurement tool reports `null` as well.
    let measure = fresh_session();
    measure.command("MEASURE").expect("MEASURE is admitted");
    let tool = measure
        .snapshot(None, None, 0)
        .tool
        .expect("MEASURE is active");
    assert_eq!(tool.params.sides, None);
}
