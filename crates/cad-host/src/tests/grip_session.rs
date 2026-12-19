//! The host-side **grip session** contracts: a click makes a handle hot, a drag
//! still commits, `Space`/`Enter` cycle the mode, the first `Esc` ends the
//! session only, `Move` is a real one-transaction translation and the
//! preview-less transform modes refuse by name.
//!
//! These are synthetic contracts over `HostCore` (no window, no GPU): they drive
//! the request sequence the session emits and then read the real database,
//! history and session state. Nothing here is render or pixel evidence.
use super::*;

fn revision_now(core: &HostCore) -> u64 {
    core.request_context()
        .metrics_revision
        .expect("the host always reports a metrics revision")
}

/// One single-contact primary pointer phase at `position`.
fn primary(core: &HostCore, phase: cad_app::interaction::PointerPhase, position: [f64; 2]) {
    dispatch_pointer(core, mouse(1, phase, position, revision_now(core)));
}

/// The `SelectAt` the session emits as the second half of a click.
fn click_select_at(core: &HostCore, pixel: [f64; 2]) {
    dispatch_pointer(
        core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: pixel,
                metrics_revision: revision_now(core),
            },
            mode: SelectionMode::Replace,
        },
    );
}

fn drawing_revision(core: &HostCore) -> cad_domain::Revision {
    core.controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .revision()
}

fn undo_depth(core: &HostCore) -> usize {
    let controller = core.controller.borrow();
    controller
        .application
        .history
        .get(&controller.document_id)
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn selected_refs(core: &HostCore) -> Vec<cad_domain::SelectionRef> {
    core.controller.borrow().session.selection.refs().to_vec()
}

/// The endpoint positions of a LINE (the shared fixture helper).
fn endpoints(core: &HostCore, line: cad_domain::EntityId) -> (Point3, Point3) {
    line_endpoints(core, line)
}

/// Press and release at the same pixel: the documented **click** on a handle.
fn click_on_grip(core: &HostCore, pixel: [f64; 2]) {
    primary(core, cad_app::interaction::PointerPhase::Down, pixel);
    primary(core, cad_app::interaction::PointerPhase::Up, pixel);
    // The session emits `SelectAt` for a click; the grip path swallows it.
    click_select_at(core, pixel);
}

// --- 1. a click makes the handle hot and writes nothing ----------------------

#[test]
fn a_click_on_a_grip_opens_a_session_and_writes_nothing() {
    let core = core();
    let (line, other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    let (start, end) = endpoints(&core, line);
    let (other_start, other_end) = endpoints(&core, other);
    let pixel = screen_of(&core, start);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let selection_before = selected_refs(&core);
    let status_before = core.last_status();

    primary(&core, cad_app::interaction::PointerPhase::Down, pixel);
    assert!(core.grip_drag_active(), "the press still arms the drag");
    primary(&core, cad_app::interaction::PointerPhase::Up, pixel);

    assert!(!core.grip_drag_active(), "the release ends the gesture");
    assert!(
        core.grip_session_active(),
        "a click on a handle makes it hot instead of writing"
    );
    let session = core.grip_session().expect("the session is open");
    assert_eq!(session.hot_count(), 1);
    assert_eq!(session.mode(), cad_app::grips::GripMode::Stretch);
    assert!(!session.copy());
    assert_eq!(
        session.base_point(),
        Some(start),
        "the base is the hot grip"
    );

    // Nothing was written, graded or selected by the click itself.
    assert_eq!(
        endpoints(&core, line),
        (start, end),
        "the geometry is intact"
    );
    assert_eq!(
        drawing_revision(&core),
        revision_before,
        "no transaction, so no revision bump"
    );
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert_eq!(core.last_status(), status_before, "no status is graded");
    assert_eq!(
        endpoints(&core, other),
        (other_start, other_end),
        "no other entity was touched"
    );

    // The follow-up `SelectAt` is swallowed: a click on a handle never re-selects.
    assert_eq!(
        selected_refs(&core),
        selection_before,
        "the click must not change the selection"
    );
}

// --- 2. Space/Enter cycles the mode and writes nothing ----------------------

#[test]
fn space_cycles_the_grip_mode_without_a_transaction() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    let (start, _end) = endpoints(&core, line);
    click_on_grip(&core, screen_of(&core, start));
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);

    let order = [
        cad_app::grips::GripMode::Move,
        cad_app::grips::GripMode::Rotate,
        cad_app::grips::GripMode::Scale,
        cad_app::grips::GripMode::Mirror,
        cad_app::grips::GripMode::Stretch,
    ];
    for expected in order {
        dispatch_pointer(&core, InteractionRequest::Confirm);
        let session = core.grip_session().expect("the session is still open");
        assert_eq!(session.mode(), expected, "`Confirm` advances the cycle");
        assert_eq!(session.hot_count(), 1, "the hot handle survives the cycle");
        assert_eq!(drawing_revision(&core), revision_before, "no write");
        assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    }
    // A full cycle returns to `Stretch`, which is the wired default again.
    assert!(core
        .grip_session()
        .expect("the session is still open")
        .mode_is_wired());
}

// --- 3. Esc is two-level ----------------------------------------------------

#[test]
fn the_first_escape_ends_the_session_and_the_second_cancels_the_tool() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    let (start, _end) = endpoints(&core, line);
    let pixel = screen_of(&core, start);
    click_on_grip(&core, pixel);
    assert!(core.grip_session_active());
    let selection_before = selected_refs(&core);

    // The first `Esc`: the session ends (mode, copy and the base point with it)
    // and the selection is untouched — no cancel, no reselect.
    dispatch_pointer(&core, InteractionRequest::Cancel);
    assert!(
        !core.grip_session_active(),
        "the first Esc ends the hot session"
    );
    assert_eq!(
        selected_refs(&core),
        selection_before,
        "the first Esc does not clear the selection"
    );
    assert!(
        matches!(
            core.controller.borrow().session.tool,
            cad_app::ToolState::Idle | cad_app::ToolState::Selecting
        ),
        "the first Esc is not a tool cancel"
    );

    // The second `Esc` is the ordinary cancel (nothing left to dismiss, so the
    // documented path runs unchanged).
    dispatch_pointer(&core, InteractionRequest::Cancel);
    assert!(!core.grip_session_active());
}

/// A committed edit survives the `Esc` that follows it: each commit was its own
/// transaction, so a session dismissal can never roll one back.
#[test]
fn committed_grip_edits_survive_the_session_ending() {
    let core = core();
    let (line, _other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    let (start, end) = endpoints(&core, line);
    let press = screen_of(&core, start);
    let release = [
        press[0] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 40.0,
        press[1] - cad_app::DRAG_THRESHOLD_LOGICAL_PX - 25.0,
    ];
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    primary(&core, cad_app::interaction::PointerPhase::Up, release);
    let (stretched, stretched_end) = endpoints(&core, line);
    assert_ne!(stretched, start, "the drag committed a real edit");
    assert_eq!(stretched_end, end, "the other endpoint is untouched");

    dispatch_pointer(&core, InteractionRequest::Cancel);
    assert_eq!(
        endpoints(&core, line),
        (stretched, end),
        "Esc keeps what was already committed"
    );
}

// --- 4. Move mode commits one real translation ------------------------------

#[test]
fn move_mode_translates_the_selection_in_one_transaction() {
    let core = core();
    let (line, other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    let (start, end) = endpoints(&core, line);
    let (other_start, other_end) = endpoints(&core, other);
    let press = screen_of(&core, start);
    click_on_grip(&core, press);
    // One `Space`/`Enter`: `Stretch → Move`.
    dispatch_pointer(&core, InteractionRequest::Confirm);
    assert_eq!(
        core.grip_session().expect("hot").mode(),
        cad_app::grips::GripMode::Move
    );
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);

    // Drag the hot handle: in `Move` mode the whole selection translates by
    // `target - base`.
    let release = [
        press[0] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 50.0,
        press[1] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 30.0,
    ];
    let target = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(release, viewport.logical_size)
            .expect("the release resolves onto the work plane")
    };
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    primary(&core, cad_app::interaction::PointerPhase::Up, release);

    let (moved_start, moved_end) = endpoints(&core, line);
    let dx = target.x - start.x;
    let dy = target.y - start.y;
    assert!(
        (moved_start.x - (start.x + dx)).abs() < 1e-9
            && (moved_start.y - (start.y + dy)).abs() < 1e-9,
        "the start point moved by the drag delta: {moved_start:?}"
    );
    assert!(
        (moved_end.x - (end.x + dx)).abs() < 1e-9 && (moved_end.y - (end.y + dy)).abs() < 1e-9,
        "a Move translates both endpoints: {moved_end:?}"
    );
    assert_eq!(
        drawing_revision(&core),
        cad_domain::Revision(revision_before.0 + 1),
        "one transaction for the whole translation"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert_eq!(
        endpoints(&core, other),
        (other_start, other_end),
        "an unselected entity never moves"
    );
    assert!(
        !core.grip_session_active(),
        "the commit ends the session (the hot position is stale)"
    );
}

// --- 5. the preview-less modes refuse by name -------------------------------

#[test]
fn a_transform_mode_without_a_preview_refuses_by_name_and_writes_nothing() {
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
    // Walk the cycle to `Rotate` (Stretch → Move → Rotate).
    dispatch_pointer(&core, InteractionRequest::Confirm);
    dispatch_pointer(&core, InteractionRequest::Confirm);
    assert_eq!(
        core.grip_session().expect("hot").mode(),
        cad_app::grips::GripMode::Rotate
    );
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);

    let release = [
        press[0] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 60.0,
        press[1] + 10.0,
    ];
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    // The gesture is refused at the release: the refusal reaches the contract
    // directly (the pointer path propagates it), and nothing was written.
    dispatch_pointer_expecting_error(&core, mouse_up(release));

    assert_eq!(
        endpoints(&core, line),
        (start, end),
        "no geometry was written"
    );
    assert_eq!(drawing_revision(&core), revision_before, "no transaction");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert!(
        core.grip_session_active(),
        "the refused commit keeps the session so the user can pick another mode"
    );
}

/// The `Pointer Up` request for the primary contact.
fn mouse_up(position: [f64; 2]) -> InteractionRequest {
    mouse(1, cad_app::interaction::PointerPhase::Up, position, 0)
}

/// Dispatch a request that is expected to be refused, asserting the named error.
fn dispatch_pointer_expecting_error(core: &HostCore, request: InteractionRequest) {
    let result = EngineClient::dispatch(core, EngineRequest::Interaction(request));
    let error = result.expect_err("the refused transform mode must not silently succeed");
    let text = format!("{error:?}");
    assert!(
        text.contains(cad_app::grips::REASON_GRIP_MODE_PENDING),
        "the refusal names the pending mode, got {text}"
    );
}

/// The model-space entity ids in draw order.
fn model_entity_ids(core: &HostCore) -> Vec<cad_domain::EntityId> {
    core.controller
        .borrow()
        .drawing()
        .expect("a drawing is open")
        .model_space()
        .iter()
        .map(|entity| entity.id)
        .collect()
}

/// Press/release on a drawing pixel while the `Base point` option waits for a
/// pick. No drag is armed and the click is swallowed.
fn pick_base_point(core: &HostCore, pixel: [f64; 2]) {
    primary(core, cad_app::interaction::PointerPhase::Down, pixel);
    assert!(
        !core.grip_drag_active(),
        "a base-point pick must not arm a grip drag"
    );
    primary(core, cad_app::interaction::PointerPhase::Up, pixel);
}

// --- 6. Move + Copy commits the existing Copy command -----------------------

#[test]
fn move_copy_keeps_the_source_and_adds_one_translated_copy_in_one_transaction() {
    let core = core();
    let (line, other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    select_entity(&core, line);
    let (start, end) = endpoints(&core, line);
    let (other_start, other_end) = endpoints(&core, other);
    let press = screen_of(&core, start);
    click_on_grip(&core, press);
    dispatch_pointer(&core, InteractionRequest::Confirm);
    assert_eq!(
        core.grip_session().expect("hot").mode(),
        cad_app::grips::GripMode::Move
    );

    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let ids_before = model_entity_ids(&core);
    assert!(
        core.toggle_grip_copy().expect("a hot session accepts Copy"),
        "the Copy option is now on"
    );
    assert!(core.grip_session().expect("hot").copy());
    assert_eq!(
        drawing_revision(&core),
        revision_before,
        "toggling Copy writes nothing"
    );
    assert_eq!(
        undo_depth(&core),
        undo_before,
        "no undo entry for the toggle"
    );

    let release = [
        press[0] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 50.0,
        press[1] + cad_app::DRAG_THRESHOLD_LOGICAL_PX + 30.0,
    ];
    let target = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(release, viewport.logical_size)
            .expect("the release resolves onto the work plane")
    };
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    primary(&core, cad_app::interaction::PointerPhase::Up, release);

    assert_eq!(
        endpoints(&core, line),
        (start, end),
        "Copy retains the source geometry bit-for-bit"
    );
    let ids_after = model_entity_ids(&core);
    assert_eq!(
        ids_after.len(),
        ids_before.len() + 1,
        "exactly one copy is inserted"
    );
    let copy_id = ids_after
        .iter()
        .copied()
        .find(|id| !ids_before.contains(id))
        .expect("the new entity is the copy");
    let (copy_start, copy_end) = endpoints(&core, copy_id);
    let dx = target.x - start.x;
    let dy = target.y - start.y;
    assert!(
        (copy_start.x - (start.x + dx)).abs() < 1e-9
            && (copy_start.y - (start.y + dy)).abs() < 1e-9,
        "the copy is translated by target - base: {copy_start:?}"
    );
    assert!(
        (copy_end.x - (end.x + dx)).abs() < 1e-9 && (copy_end.y - (end.y + dy)).abs() < 1e-9,
        "the copy translates both endpoints: {copy_end:?}"
    );
    assert_eq!(
        drawing_revision(&core),
        cad_domain::Revision(revision_before.0 + 1),
        "Copy + commit is one transaction"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert_eq!(
        endpoints(&core, other),
        (other_start, other_end),
        "an unselected entity is untouched"
    );
    assert!(!core.grip_session_active(), "the commit ends the session");

    // One Undo removes the copy and leaves the source exactly in place.
    core.command(CommandId::Undo, CommandPayload::None)
        .expect("the copy transaction is undoable");
    assert_eq!(
        endpoints(&core, line),
        (start, end),
        "Undo leaves the retained source untouched"
    );
    assert_eq!(
        model_entity_ids(&core),
        ids_before,
        "Undo removes only the copy"
    );
}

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
