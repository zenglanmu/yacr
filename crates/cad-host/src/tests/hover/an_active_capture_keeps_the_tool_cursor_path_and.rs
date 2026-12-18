#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn an_active_capture_keeps_the_tool_cursor_path_and_claims_no_hover() {
    let core = hover_core();
    core.controller
        .borrow_mut()
        .begin_draw_tool(DrawToolKind::Line)
        .unwrap();
    let revision = core.request_context().metrics_revision.unwrap();

    EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::MoveCursor(PointInput::CanvasLocal {
            logical_position: [100.0, 100.0],
            metrics_revision: revision,
        })),
    )
    .expect("a capture owns the cursor request");

    assert!(
        hovered_refs(&core).is_empty(),
        "a drawing capture must not produce a hover tint"
    );
    assert_eq!(
        core.hover.queries.get(),
        0,
        "no hover pick runs while a capture is active"
    );
    // The request really drove the tool preview cursor instead.
    let preview = core
        .controller
        .borrow()
        .session
        .draw_preview()
        .expect("the active Line capture has a preview");
    assert!(
        preview.cursor.is_some(),
        "the MoveCursor still moves the tool cursor"
    );
}
#[test]
pub(crate) fn a_pan_mode_session_suppresses_hover() {
    let core = hover_core();
    core.controller.borrow_mut().fit().expect("the demo fits");
    let pixel = screen_of(&core, demo_circle_rim(&core));

    dispatch_pointer(&core, InteractionRequest::BeginPan);
    dispatch_pointer(&core, hover_cursor(&core, pixel));

    assert!(
        hovered_refs(&core).is_empty(),
        "an active pan owns the pointer: no hover tint"
    );
    assert_eq!(
        core.hover.queries.get(),
        0,
        "no hover pick runs while the host is navigating"
    );
}

// --- idle hover preview toggle (default ON, AutoCAD-matching) ----------------
#[test]
pub(crate) fn idle_hover_preview_defaults_on_and_disabling_it_stops_picks_and_tint() {
    let core = core();
    // Immediate highlight, so the tint half is observable (the dwell has its
    // own tests).
    core.controller.borrow_mut().session.set_hover_dwell_ms(0);
    core.controller.borrow_mut().fit().expect("the demo fits");
    let pixel = screen_of(&core, demo_circle_rim(&core));
    let expected = picked_ref_at(&core, pixel);
    let aperture = cad_domain::TolerancePolicy::default().pickbox_logical_pixels;
    assert!(
        core.controller.borrow().hover_preview_enabled(),
        "the idle hover preview defaults on (AutoCAD SELECTIONPREVIEW 3)"
    );

    // Default on: a move beyond the aperture runs exactly one pick and tints.
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    assert_eq!(
        core.hover_query_count(),
        1,
        "the default-on preview runs one pick on an idle move"
    );
    assert_eq!(hovered_refs(&core), vec![expected]);

    // Turning it off clears the tint immediately and further moves (each beyond
    // the aperture) run no pick and leave no tint.
    core.command(CommandId::ToggleHoverPreview, CommandPayload::None)
        .expect("the toggle command is admitted");
    assert!(!core.controller.borrow().hover_preview_enabled());
    assert!(hovered_refs(&core).is_empty());
    let queries = core.hover_query_count();
    for step in 0..5 {
        let position = [pixel[0] + step as f64 * (aperture + 10.0), pixel[1]];
        dispatch_pointer(&core, hover_cursor(&core, position));
        assert_eq!(
            core.hover_query_count(),
            queries,
            "a disabled preview must run no pick on a plain cursor move"
        );
        assert!(hovered_refs(&core).is_empty(), "nothing may be tinted");
        assert!(
            core.render.overlays().hovered.is_empty(),
            "no FLAG_HOVERED may reach the overlay inputs"
        );
    }
}
#[test]
pub(crate) fn turning_hover_preview_on_restores_the_pick_and_the_tint() {
    let core = core();
    // Pin off explicitly: the default is on, and this contract is about the
    // off→on transition.
    core.controller
        .borrow_mut()
        .session
        .set_hover_preview(false);
    // Immediate highlight (the dwell has its own tests).
    core.controller.borrow_mut().session.set_hover_dwell_ms(0);
    core.controller.borrow_mut().fit().expect("the demo fits");
    let pixel = screen_of(&core, demo_circle_rim(&core));
    let expected = picked_ref_at(&core, pixel);

    // While off, the same move is a no-op...
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    assert_eq!(core.hover_query_count(), 0);
    assert!(hovered_refs(&core).is_empty());

    // ...and enabling it makes that exact move query once and tint the entity,
    // even though the position never changed (no stale cached query survives
    // the disabled window).
    core.command(CommandId::ToggleHoverPreview, CommandPayload::None)
        .expect("the toggle command is admitted");
    assert!(core.controller.borrow().hover_preview_enabled());
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    assert_eq!(
        core.hover_query_count(),
        1,
        "the enabled preview queries once at the cursor"
    );
    assert_eq!(
        hovered_refs(&core),
        vec![expected.clone()],
        "the rim is hovered again once the preview is enabled"
    );

    // Moving strictly beyond the aperture re-hits exactly once more.
    let aperture = cad_domain::TolerancePolicy::default().pickbox_logical_pixels;
    let outside = [pixel[0] + aperture + 1.0, pixel[1]];
    dispatch_pointer(&core, hover_cursor(&core, outside));
    assert_eq!(
        core.hover_query_count(),
        2,
        "leaving the aperture beyond the preview's own query re-hits once"
    );
}
#[test]
pub(crate) fn the_hover_preview_command_flips_both_ways_and_clears_a_stationary_tint() {
    let core = hover_core();
    core.controller.borrow_mut().fit().expect("the demo fits");
    let pixel = screen_of(&core, demo_circle_rim(&core));
    let expected = picked_ref_at(&core, pixel);

    dispatch_pointer(&core, hover_cursor(&core, pixel));
    assert_eq!(hovered_refs(&core), vec![expected]);
    let queries = core.hover_query_count();

    // The cursor does not move again: turning the preview off must still clear
    // the already painted tint, through the single host command funnel.
    core.command(CommandId::ToggleHoverPreview, CommandPayload::None)
        .expect("the toggle command is admitted");
    assert!(!core.controller.borrow().hover_preview_enabled());
    assert!(
        hovered_refs(&core).is_empty(),
        "disabling the preview clears the stationary tint immediately"
    );
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    assert_eq!(
        core.hover_query_count(),
        queries,
        "a disabled preview runs no pick on the next move"
    );
    assert!(hovered_refs(&core).is_empty());

    // The second toggle re-enables it and the next move hovers again.
    core.command(CommandId::ToggleHoverPreview, CommandPayload::None)
        .expect("the toggle command is admitted");
    assert!(core.controller.borrow().hover_preview_enabled());
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    assert_eq!(
        core.hover_query_count(),
        queries + 1,
        "the re-enabled preview queries once at the cursor"
    );
    assert!(!hovered_refs(&core).is_empty());
}
#[test]
pub(crate) fn click_selection_is_unaffected_by_the_hover_preview_switch() {
    // Preview explicitly off (the session default is now on).
    let disabled = core();
    disabled
        .controller
        .borrow_mut()
        .session
        .set_hover_preview(false);
    disabled
        .controller
        .borrow_mut()
        .fit()
        .expect("the demo fits");
    let pixel = screen_of(&disabled, demo_circle_rim(&disabled));
    let expected = picked_ref_at(&disabled, pixel);
    let selected = click_select_at(&disabled, pixel);
    assert_eq!(selected, expected, "the click picks the same entity");
    assert!(
        disabled.render.overlays().selection.contains(&expected),
        "the selection still reaches the flags input with the preview off"
    );
    assert_eq!(
        disabled.hover_query_count(),
        0,
        "the click runs no hover query"
    );

    // Preview on: the same click selects identically and runs no hover query
    // either (the click path never consults the preview switch).
    let enabled = hover_core();
    enabled
        .controller
        .borrow_mut()
        .fit()
        .expect("the demo fits");
    let pixel = screen_of(&enabled, demo_circle_rim(&enabled));
    let expected = picked_ref_at(&enabled, pixel);
    let selected = click_select_at(&enabled, pixel);
    assert_eq!(selected, expected, "the click picks the same entity");
    assert!(
        enabled.render.overlays().selection.contains(&expected),
        "the selection is unaffected by the enabled preview"
    );
    assert_eq!(
        enabled.hover_query_count(),
        0,
        "the click runs no hover query even with the preview enabled"
    );
}

// --- pickbox (PICKBOX analogue) vs snap aperture (APERTURE analogue) --------
/// The pixel of the midpoint of the demo's first LINE, a different entity from
/// the circle rim used by the hover tests.
pub(crate) fn demo_line_midpoint_pixel(core: &HostCore) -> [f64; 2] {
    let mid = {
        let c = core.controller.borrow();
        let drawing = c.drawing().expect("the demo document");
        let (start, end) = drawing
            .model_space()
            .iter()
            .find_map(|entity| match &entity.geometry {
                cad_domain::SemanticGeometry::Line { start, end } => Some((*start, *end)),
                _ => None,
            })
            .expect("the demo document has a line");
        Point3 {
            x: (start.x + end.x) * 0.5,
            y: (start.y + end.y) * 0.5,
            z: 0.0,
        }
    };
    screen_of(core, mid)
}
#[test]
pub(crate) fn pick_and_hover_use_the_pickbox_value_and_snap_keeps_the_wider_aperture() {
    let policy = cad_domain::TolerancePolicy::default();
    assert!(
        (policy.pickbox_logical_pixels - 3.0).abs() < 1e-12,
        "the pickbox defaults to AutoCAD's PICKBOX initial value of 3"
    );
    assert!(
        (policy.interaction_logical_pixels - 12.0).abs() < 1e-12,
        "the snap/candidate aperture stays at the project's 12"
    );

    let core = core();
    // AutoCAD 2024's initial OSMODE 4133 leaves quadrant (16) off; this test
    // checks the aperture distance, so enable the quadrant bit explicitly.
    core.controller
        .borrow_mut()
        .session
        .set_osnap_mode(
            cad_app::SessionState::DEFAULT_OSNAP_MODE | cad_app::SessionState::OSMODE_QUADRANT,
        )
        .expect("quadrant bit is valid");
    core.controller.borrow_mut().fit().expect("the demo fits");
    let rim = demo_circle_rim(&core);
    let rim_pixel = screen_of(&core, rim);

    // 10 logical pixels outside the circle rim: beyond the 3 px pickbox but
    // still inside the 12 px snap aperture.
    let cursor_pixel = [rim_pixel[0] + 10.0, rim_pixel[1]];
    assert!(
        picks_nothing(&core, cursor_pixel),
        "a pick at 10 px must miss the 3 px pickbox"
    );

    let cursor_world = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(cursor_pixel, viewport.logical_size)
            .expect("the point is on the canvas")
    };
    let snapped = core
        .controller
        .borrow()
        .resolve_snap(cursor_world)
        .expect("snap resolution succeeds");
    assert!(
        snapped.is_some(),
        "the same geometry must remain snappable through the 12 px snap aperture"
    );
}

// --- hover dwell (an explicit product extension, not AutoCAD) ----------------
#[test]
pub(crate) fn dwell_zero_applies_the_highlight_immediately() {
    let core = hover_core(); // dwell 0
    core.controller.borrow_mut().fit().expect("the demo fits");
    let pixel = screen_of(&core, demo_circle_rim(&core));
    let expected = picked_ref_at(&core, pixel);

    dispatch_pointer(&core, hover_cursor(&core, pixel));
    assert_eq!(
        hovered_refs(&core),
        vec![expected],
        "dwell 0 restores the immediate highlight"
    );
    assert!(core.hover.pending.borrow().is_none());
}
#[test]
pub(crate) fn dwell_defers_the_tint_until_the_deadline_then_tick_applies_it() {
    let mut core = hover_core();
    let clock = install_hover_clock(&mut core);
    core.controller.borrow_mut().session.set_hover_dwell_ms(300);
    core.controller.borrow_mut().fit().expect("the demo fits");
    let pixel = screen_of(&core, demo_circle_rim(&core));
    let expected = picked_ref_at(&core, pixel);

    dispatch_pointer(&core, hover_cursor(&core, pixel));
    assert_eq!(core.hover_query_count(), 1, "the pick still runs");
    assert!(
        hovered_refs(&core).is_empty(),
        "the resolved hover is not tinted before the dwell"
    );
    assert!(
        core.hover.pending.borrow().is_some(),
        "the resolved ref is recorded as pending"
    );

    // Settle the render so the next revision change is attributable to the tint.
    core.sync_view().unwrap();
    let overlay_before = core.render.overlay_revision();

    clock.set(299);
    core.tick().unwrap();
    assert!(
        hovered_refs(&core).is_empty(),
        "299 ms is before the 300 ms deadline"
    );
    assert_eq!(
        core.render.overlay_revision(),
        overlay_before,
        "a tick with nothing due must not churn the overlay revision"
    );

    clock.set(300);
    core.tick().unwrap();
    assert_eq!(
        hovered_refs(&core),
        vec![expected],
        "the due pending hover is applied by the per-frame tick"
    );
    assert!(core.hover.pending.borrow().is_none());
    assert!(
        core.render.overlay_revision() > overlay_before,
        "applying the tint republishes the overlay inputs"
    );

    // An idle tick afterwards touches nothing.
    let overlay_after = core.render.overlay_revision();
    for now in [301, 500] {
        clock.set(now);
        core.tick().unwrap();
    }
    assert_eq!(
        core.render.overlay_revision(),
        overlay_after,
        "an idle tick with no pending hover is a no-op"
    );
}
