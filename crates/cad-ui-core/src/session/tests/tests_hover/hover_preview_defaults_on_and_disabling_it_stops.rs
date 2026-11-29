#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn hover_preview_defaults_on_and_disabling_it_stops_picks_and_tint() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // Immediate highlight, so the tint half is observable (the dwell has its
    // own contracts elsewhere).
    session
        .core
        .controller
        .borrow_mut()
        .session
        .set_hover_dwell_ms(0);
    let pixel = screen_of(&session, demo_circle_rim(&session));
    let expected = picked_ref_at(&session, pixel);
    assert!(
        session.snapshot(None, None, 0).hover_preview,
        "the status reports the AutoCAD-matching default: on"
    );

    // Default on: a move beyond the aperture runs exactly one pick and tints.
    session
        .handle_input(&pointer_at(InputKind::PointerMove, 1, pixel, None))
        .expect("the idle move is admitted");
    assert_eq!(
        session.core.hover_query_count(),
        1,
        "the default-on preview runs one pick on an idle move"
    );
    assert_eq!(hovered_refs(&session), vec![expected]);

    // Turning it off through the public selector clears the tint, and further
    // moves run no pick and tint nothing.
    session
        .command("HOVERPREVIEW")
        .expect("the toggle is admitted");
    assert!(!session.snapshot(None, None, 0).hover_preview);
    assert!(hovered_refs(&session).is_empty());
    let queries = session.core.hover_query_count();
    for (sequence, step) in (0..4).enumerate() {
        let position = [pixel[0] + step as f64 * 60.0, pixel[1]];
        session
            .handle_input(&pointer_at(
                InputKind::PointerMove,
                sequence as u64 + 2,
                position,
                None,
            ))
            .expect("the idle move is admitted");
        assert_eq!(
            session.core.hover_query_count(),
            queries,
            "no hover pick may run while the preview is off"
        );
        assert!(
            hovered_refs(&session).is_empty(),
            "nothing may be tinted while the preview is off"
        );
    }
}
#[test]
pub(crate) fn the_hover_preview_command_toggles_both_ways_and_clears_a_stationary_tint() {
    let session = hover_enabled_session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let pixel = screen_of(&session, demo_circle_rim(&session));
    let expected = picked_ref_at(&session, pixel);
    session
        .handle_input(&pointer_at(InputKind::PointerMove, 1, pixel, None))
        .expect("the hover move is admitted");
    assert_eq!(hovered_refs(&session), vec![expected.clone()]);
    let queries = session.core.hover_query_count();

    // Turning it off through the public selector clears the already painted
    // tint even though the cursor never moved again.
    session
        .command("HOVERPREVIEW")
        .expect("the toggle is admitted");
    assert!(!session.snapshot(None, None, 0).hover_preview);
    assert!(
        hovered_refs(&session).is_empty(),
        "disabling the preview immediately clears the stationary tint"
    );
    session
        .handle_input(&pointer_at(InputKind::PointerMove, 2, pixel, None))
        .expect("the idle move is admitted");
    assert_eq!(
        session.core.hover_query_count(),
        queries,
        "a disabled preview runs no pick on the next move"
    );
    assert!(hovered_refs(&session).is_empty());

    // Turning it back on restores the hover on the next real move.
    session
        .command("HOVERPREVIEW")
        .expect("the toggle is admitted");
    assert!(session.snapshot(None, None, 0).hover_preview);
    session
        .handle_input(&pointer_at(InputKind::PointerMove, 3, pixel, None))
        .expect("the hover move is admitted");
    assert_eq!(hovered_refs(&session), vec![expected]);
    assert_eq!(
        session.core.hover_query_count(),
        queries + 1,
        "the enabled preview queries once at the new position"
    );
}
#[test]
pub(crate) fn a_stale_hover_cursor_is_refused_and_never_tints() {
    let session = hover_enabled_session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let pixel = screen_of(&session, demo_circle_rim(&session));
    let context = session.core.request_context();
    let request =
        EngineRequest::Interaction(InteractionRequest::MoveCursor(PointInput::CanvasLocal {
            logical_position: pixel,
            metrics_revision: context.metrics_revision.unwrap_or(0),
        }));
    let receipt = session.core.submit(context, request).unwrap();
    session.track_receipt(receipt.id);
    // The canvas metrics advance before the queued hover runs, so the host
    // grades it stale.
    session.set_canvas_metrics([640.0, 480.0], 1.0).unwrap();
    session.pump().unwrap();
    assert!(
        session.drain_completions().is_err(),
        "a stale hover must not be an empty success"
    );
    assert!(
        hovered_refs(&session).is_empty(),
        "a refused hover must not tint anything"
    );
}

// --- pointer-crosshair status flag (the 3D pointer decision) ----------------
pub(crate) fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}
/// The frontend hides the system cursor over the CAD partition only while the
/// host is actually drawing its own crosshair: a 2D view with a pointer on the
/// surface. Without a pointer (and after leaving) the system cursor must stay.
#[test]
pub(crate) fn the_crosshair_flag_follows_the_drawn_crosshair() {
    let session = fresh_session();
    assert!(
        !session.snapshot(None, None, 0).crosshair,
        "no pointer on the surface: the host draws no crosshair, so the system cursor stays"
    );

    session
        .handle_input(&move_input(200.0, 150.0))
        .expect("the 2D move is admitted");
    assert!(
        session.snapshot(None, None, 0).crosshair,
        "a 2D pointer move publishes the cursor overlay input: the host draws the crosshair"
    );

    session
        .handle_input(&probe(InputKind::PointerLeave))
        .expect("the leave is admitted");
    assert!(
        !session.snapshot(None, None, 0).crosshair,
        "leaving the surface clears the crosshair, so the system cursor returns"
    );
}
/// A 3D view is **never left pointerless**: the crosshair is 2D-only, so the
/// flag must stay `false` there and the frontend keeps the system arrow.
#[test]
pub(crate) fn a_3d_view_keeps_the_system_cursor() {
    let session = fresh_session();
    {
        let mut c = session.core.controller.borrow_mut();
        let id = c.viewport_id;
        let viewport = c
            .application
            .workspace
            .viewports
            .get_mut(&id)
            .expect("an active viewport");
        let saved = viewport.view_mode.saved_2d_camera();
        viewport
            .set_view_mode(cad_app::ViewMode2d3d::ThreeD { saved_2d: saved })
            .expect("the 3D switch is admitted");
    }
    session
        .handle_input(&move_input(200.0, 150.0))
        .expect("the move is admitted");
    assert!(
        !session.snapshot(None, None, 0).crosshair,
        "a 3D view draws no crosshair (no planar view rectangle), so the system cursor must stay"
    );
}

// --- status-bar world coordinate (the drawing-unit readout) -----------------
/// The status bar's coordinate readout is the **very same** world point the
/// renderer draws the crosshair from: a 2D pointer publishes one host cursor
/// source (`HostCore::cursor_world`, also fed to the renderer transient), and the
/// status projects exactly that point (`cursorWorld`), never a re-derived pointer
/// guess that could disagree with the drawn crosshair.
#[test]
pub(crate) fn the_world_cursor_is_exactly_the_overlay_cursor() {
    let session = fresh_session();
    assert_eq!(
        session.snapshot(None, None, 0).cursor_world,
        None,
        "no pointer on the surface: there is no reliable world coordinate (not zero)"
    );

    session
        .handle_input(&move_input(200.0, 150.0))
        .expect("the 2D move is admitted");
    let world = session
        .core
        .cursor_world()
        .expect("a 2D pointer move publishes the host cursor source");
    assert!(
        session.render_session().cursor_transient().is_some(),
        "the same sync feeds the renderer-owned transient cursor"
    );
    let status = session.snapshot(None, None, 0);
    assert_eq!(
        status.cursor_world,
        Some([world.x, world.y, world.z]),
        "the readout must be the host cursor source itself, field for field"
    );
    assert_eq!(
        status.cursor_world.is_some(),
        status.crosshair,
        "the readout and the drawn crosshair come from one source"
    );

    session
        .handle_input(&probe(InputKind::PointerLeave))
        .expect("the leave is admitted");
    assert_eq!(
        session.snapshot(None, None, 0).cursor_world,
        None,
        "leaving the surface clears both the crosshair and the coordinate"
    );
}
/// A 3D view has no planar cursor, so it reports no world coordinate — never a
/// fabricated `0, 0, 0`.
#[test]
pub(crate) fn a_3d_view_reports_no_world_cursor() {
    let session = fresh_session();
    {
        let mut c = session.core.controller.borrow_mut();
        let id = c.viewport_id;
        let viewport = c
            .application
            .workspace
            .viewports
            .get_mut(&id)
            .expect("an active viewport");
        let saved = viewport.view_mode.saved_2d_camera();
        viewport
            .set_view_mode(cad_app::ViewMode2d3d::ThreeD { saved_2d: saved })
            .expect("the 3D switch is admitted");
    }
    session
        .handle_input(&move_input(200.0, 150.0))
        .expect("the move is admitted");
    assert_eq!(
        session.snapshot(None, None, 0).cursor_world,
        None,
        "a 3D view has no planar cursor, so there is no world coordinate to show"
    );
}
/// A snapshot with no CAD session advertises no cursor at all.
#[test]
pub(crate) fn an_unsupported_status_reports_no_world_cursor() {
    assert_eq!(unsupported_status(None).cursor_world, None);
    assert_eq!(
        unsupported_status(Some("CAD is disabled".into())).cursor_world,
        None,
        "probe/failed sessions have no cursor, so no coordinate either"
    );
}
