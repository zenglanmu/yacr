#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_changed_pending_ref_restarts_the_dwell_timer() {
    let mut core = hover_core();
    let clock = install_hover_clock(&mut core);
    core.controller.borrow_mut().session.set_hover_dwell_ms(300);
    core.controller.borrow_mut().fit().expect("the demo fits");
    let rim_pixel = screen_of(&core, demo_circle_rim(&core));
    let line_pixel = demo_line_midpoint_pixel(&core);
    let rim_ref = picked_ref_at(&core, rim_pixel);
    let line_ref = picked_ref_at(&core, line_pixel);
    assert_ne!(rim_ref, line_ref, "the two pixels hit different entities");

    // Resolve the rim first: pending from t=0.
    dispatch_pointer(&core, hover_cursor(&core, rim_pixel));
    assert!(hovered_refs(&core).is_empty());
    assert!(core.hover.pending.borrow().is_some());

    // At t=200 a different ref is resolved: the timer restarts, nothing tints.
    clock.set(200);
    dispatch_pointer(&core, hover_cursor(&core, line_pixel));
    assert!(hovered_refs(&core).is_empty());
    assert_eq!(
        core.hover
            .pending
            .borrow()
            .as_ref()
            .map(|p| p.reference.clone()),
        Some(line_ref.clone()),
        "the pending ref is now the line"
    );

    // t=300 would have been the rim's deadline, but the line has only had 100 ms.
    clock.set(300);
    core.tick().unwrap();
    assert!(
        hovered_refs(&core).is_empty(),
        "the restarted dwell has not elapsed"
    );

    // The line becomes due 300 ms after it was resolved (t=500).
    clock.set(500);
    core.tick().unwrap();
    assert_eq!(
        hovered_refs(&core),
        vec![line_ref],
        "the last stable ref is the one applied"
    );
}
#[test]
pub(crate) fn leaving_geometry_clears_the_applied_tint_immediately() {
    let mut core = hover_core();
    let clock = install_hover_clock(&mut core);
    core.controller.borrow_mut().session.set_hover_dwell_ms(300);
    core.controller.borrow_mut().fit().expect("the demo fits");
    let pixel = screen_of(&core, demo_circle_rim(&core));

    // Establish an applied hover through the dwell.
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    clock.set(300);
    core.tick().unwrap();
    assert!(!hovered_refs(&core).is_empty(), "the rim is now tinted");

    // Moving onto empty space resolves `None`: the applied tint must drop at
    // once, not linger for another 300 ms.
    let empty = [1.0, 1.0];
    assert!(picks_nothing(&core, empty));
    dispatch_pointer(&core, hover_cursor(&core, empty));
    assert!(
        hovered_refs(&core).is_empty(),
        "leaving geometry clears the applied tint immediately"
    );
    assert!(core.hover.pending.borrow().is_none());

    // An idle tick cannot resurrect it.
    clock.set(900);
    core.tick().unwrap();
    assert!(hovered_refs(&core).is_empty());
}
#[test]
pub(crate) fn clear_hover_drops_the_pending_dwell_as_well_as_the_applied_tint() {
    let mut core = hover_core();
    let clock = install_hover_clock(&mut core);
    core.controller.borrow_mut().session.set_hover_dwell_ms(300);
    core.controller.borrow_mut().fit().expect("the demo fits");
    let pixel = screen_of(&core, demo_circle_rim(&core));

    // Pending only: a leave clears it.
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    assert!(core.hover.pending.borrow().is_some());
    assert!(hovered_refs(&core).is_empty());
    dispatch_pointer(&core, InteractionRequest::ClearCursor);
    assert!(
        core.hover.pending.borrow().is_none(),
        "clear_hover (cursor leave) drops the pending dwell"
    );

    // Applied: a leave clears that too.
    dispatch_pointer(&core, hover_cursor(&core, pixel));
    clock.set(300);
    core.tick().unwrap();
    assert!(!hovered_refs(&core).is_empty());
    dispatch_pointer(&core, InteractionRequest::ClearCursor);
    assert!(hovered_refs(&core).is_empty());
    assert!(core.hover.pending.borrow().is_none());
}

// --- pointer cursor transient (renderer-owned, ADR 0028) ---------------------
#[test]
pub(crate) fn an_idle_move_feeds_the_renderer_cursor_transient() {
    let core = hover_core();
    core.controller.borrow_mut().fit().expect("the demo fits");
    let pixel = [200.0, 150.0];
    assert!(
        core.render.cursor_transient().is_none(),
        "no cursor transient before any move"
    );
    assert!(core.cursor_world().is_none());

    let suffix_before = core.render.overlay_suffix_commits();
    dispatch_pointer(&core, hover_cursor(&core, pixel));

    assert_eq!(
        core.render.overlay_suffix_commits(),
        suffix_before,
        "a pure move feeds the transient only: no scene suffix commit"
    );
    let cursor_world = core
        .cursor_world()
        .expect("a 2D pointer move publishes the cursor world point");
    let transient = core
        .render
        .cursor_transient()
        .expect("the same sync feeds the renderer-owned transient cursor");
    assert_eq!(
        transient.draw_order,
        cad_app::render_scene::CURSOR_DRAW_ORDER,
        "the transient uses the pointer draw order (between preview and snap)"
    );
    assert_eq!(
        transient.segments.len(),
        6,
        "crosshair + pickbox in a 2D view"
    );
    // The crosshair passes through exactly the status/readout world point.
    assert!((transient.segments[0][0].y - cursor_world.y).abs() < 1e-9);
    assert!((transient.segments[1][0].x - cursor_world.x).abs() < 1e-9);
    // The world point is the viewport's own screen_to_world of the pixel.
    let expected = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(pixel, viewport.logical_size)
            .expect("the 2D plan view projects the pixel")
    };
    assert!((cursor_world.x - expected.x).abs() < 1e-9);
    assert!((cursor_world.y - expected.y).abs() < 1e-9);

    // Leaving the surface clears both the transient and the readout (never a
    // stale cursor).
    dispatch_pointer(&core, InteractionRequest::ClearCursor);
    assert!(core.render.cursor_transient().is_none());
    assert!(core.cursor_world().is_none());
}
