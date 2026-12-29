
// --- 7. Base point pick / restore / Move origin -----------------------------

#[test]
fn base_point_is_picked_by_a_click_and_restored_to_the_selected_grip() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    {
        let mut controller = core.controller.borrow_mut();
        controller.set_snap_enabled(false);
        controller.set_snap_grid_enabled(false);
        controller.set_ortho_enabled(false);
    }
    select_entity(&core, line);
    let (start, _end) = endpoints(&core, line);
    let press = screen_of(&core, start);
    click_on_grip(&core, press);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let selection_before = selected_refs(&core);

    // Base point with the selected-grip default: arm a pick, write nothing.
    core.grip_base_point_option()
        .expect("the Base point option is real");
    assert!(core.grip_base_pick_pending());
    assert_eq!(
        core.grip_session().expect("hot").base_point(),
        Some(start),
        "while armed the base is still the selected grip"
    );
    assert_eq!(drawing_revision(&core), revision_before);
    assert_eq!(undo_depth(&core), undo_before);

    // A click supplies the point. It is not an edit and it does not select.
    let pick = [press[0] + 80.0, press[1] + 40.0];
    let expected = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(pick, viewport.logical_size)
            .expect("the pick resolves onto the work plane")
    };
    pick_base_point(&core, pick);
    click_select_at(&core, pick);
    assert!(!core.grip_base_pick_pending());
    assert!(
        core.grip_session_active(),
        "the hot session survives the pick"
    );
    let session = core.grip_session().expect("hot");
    assert_eq!(
        session.base_point(),
        Some(Point3 {
            x: expected.x,
            y: expected.y,
            z: start.z,
        }),
        "the picked point is the base (z stays the hot grip's)"
    );
    assert_eq!(
        selected_refs(&core),
        selection_before,
        "the pick is swallowed"
    );
    assert_eq!(drawing_revision(&core), revision_before);
    assert_eq!(undo_depth(&core), undo_before);

    // The same option with a picked base restores the selected grip.
    core.grip_base_point_option().expect("restore is real");
    assert!(!core.grip_base_pick_pending());
    let session = core.grip_session().expect("hot");
    assert!(
        session.base().is_selected_grip(),
        "restored to the selected grip"
    );
    assert_eq!(session.base_point(), Some(start));
}

#[test]
fn a_picked_base_point_is_the_move_origin_and_stretch_ignores_it() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    {
        let mut controller = core.controller.borrow_mut();
        controller.set_snap_enabled(false);
        controller.set_snap_grid_enabled(false);
        controller.set_ortho_enabled(false);
    }
    select_entity(&core, line);
    let (start, end) = endpoints(&core, line);
    let press = screen_of(&core, start);
    click_on_grip(&core, press);

    // Pick a base and stay in Stretch: the stretch target is the drag point,
    // never `base + delta` and never shifted by the base.
    let base_pixel = [press[0] + 80.0, press[1] + 40.0];
    let base = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(base_pixel, viewport.logical_size)
            .expect("the pick resolves")
    };
    core.grip_base_point_option().expect("arm");
    pick_base_point(&core, base_pixel);
    assert_eq!(
        core.grip_session()
            .expect("hot")
            .base_point()
            .map(|p| (p.x, p.y)),
        Some((base.x, base.y))
    );
    let release = [
        press[0] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 40.0,
        press[1] + 25.0,
    ];
    let target = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(release, viewport.logical_size)
            .expect("the release resolves")
    };
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    primary(&core, cad_app::interaction::PointerPhase::Up, release);
    let (stretched, stretched_end) = endpoints(&core, line);
    assert!(
        (stretched.x - target.x).abs() < 1e-9 && (stretched.y - target.y).abs() < 1e-9,
        "Stretch goes to the drag target, ignoring the picked base: {stretched:?}"
    );
    assert_eq!(stretched_end, end, "the other endpoint is untouched");

    // Now pick a base in Move and drag: delta is `target - picked_base`.
    core.command(CommandId::Undo, CommandPayload::None)
        .expect("the stretch undo");
    let (start, end) = endpoints(&core, line);
    let press = screen_of(&core, start);
    click_on_grip(&core, press);
    dispatch_pointer(&core, InteractionRequest::Confirm);
    assert_eq!(
        core.grip_session().expect("hot").mode(),
        cad_app::grips::GripMode::Move
    );
    let base_pixel = [press[0] + 80.0, press[1] + 40.0];
    let base = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(base_pixel, viewport.logical_size)
            .expect("the pick resolves")
    };
    core.grip_base_point_option().expect("arm");
    pick_base_point(&core, base_pixel);
    let release = [
        press[0] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 40.0,
        press[1] + 25.0,
    ];
    let target = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(release, viewport.logical_size)
            .expect("the release resolves")
    };
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    primary(&core, cad_app::interaction::PointerPhase::Up, release);
    let (moved_start, moved_end) = endpoints(&core, line);
    let dx = target.x - base.x;
    let dy = target.y - base.y;
    assert!(
        (moved_start.x - (start.x + dx)).abs() < 1e-9
            && (moved_start.y - (start.y + dy)).abs() < 1e-9,
        "Move uses target - picked_base: {moved_start:?}"
    );
    assert!(
        (moved_end.x - (end.x + dx)).abs() < 1e-9 && (moved_end.y - (end.y + dy)).abs() < 1e-9,
        "Move translates the whole selected entity: {moved_end:?}"
    );
}

// --- 8. Copy is only wired for Move -----------------------------------------

#[test]
fn copy_in_stretch_refuses_by_name_and_writes_nothing() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    let (start, end) = endpoints(&core, line);
    let press = screen_of(&core, start);
    click_on_grip(&core, press);
    assert!(
        core.toggle_grip_copy().expect("the option toggles"),
        "Copy is on"
    );
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let release = [
        press[0] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 40.0,
        press[1] + 10.0,
    ];
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    let result = EngineClient::dispatch(&core, EngineRequest::Interaction(mouse_up(release)));
    let error = result.expect_err("Stretch + Copy is not wired");
    let text = format!("{error:?}");
    assert!(
        text.contains(cad_app::grips::REASON_GRIP_COPY_PENDING),
        "the refusal names the pending Copy form, got {text}"
    );
    assert_eq!(endpoints(&core, line), (start, end), "nothing was written");
    assert_eq!(drawing_revision(&core), revision_before, "no transaction");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert!(
        core.grip_session_active(),
        "the refused commit keeps the session so Copy can be turned off"
    );
}
