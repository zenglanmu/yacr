//! Multi-hot grip session contracts (`Shift`-click hot set, markers, multi-hot
//! `Stretch`/`Move`, and the named refusal of multi-hot
//! `Rotate`/`Scale`/`Mirror`).
//!
//! These drive the real `HostCore` pointer sequence and read back the
//! authoritative `cad-db` rows, history, selection, session state and overlay
//! inputs afterwards. Synthetic contracts only: no window, GPU or pixel evidence.
#![allow(unused_imports, unused_macros)]
use super::*;

use cad_app::grips::{
    GripId, GripKind, GripMode, REASON_GRIP_COPY_PENDING, REASON_GRIP_MULTI_MODE_PENDING,
};
use cad_domain::{EntityId, Point3, Revision};

fn revision_now(core: &HostCore) -> u64 {
    core.request_context()
        .metrics_revision
        .expect("the host always reports a metrics revision")
}

fn primary(core: &HostCore, phase: cad_app::interaction::PointerPhase, position: [f64; 2]) {
    dispatch_pointer(core, mouse(1, phase, position, revision_now(core)));
}

/// The same primary pointer sequence with `Shift` held.
fn shift_pointer(core: &HostCore, phase: cad_app::interaction::PointerPhase, position: [f64; 2]) {
    let mut request = mouse(1, phase, position, revision_now(core));
    if let InteractionRequest::Pointer { modifiers, .. } = &mut request {
        modifiers.shift = true;
    }
    dispatch_pointer(core, request);
}

fn pointer_up(core: &HostCore, position: [f64; 2]) -> InteractionRequest {
    mouse(
        1,
        cad_app::interaction::PointerPhase::Up,
        position,
        revision_now(core),
    )
}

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

fn click_on_grip(core: &HostCore, pixel: [f64; 2]) {
    primary(core, cad_app::interaction::PointerPhase::Down, pixel);
    primary(core, cad_app::interaction::PointerPhase::Up, pixel);
    click_select_at(core, pixel);
}

fn shift_click_on_grip(core: &HostCore, pixel: [f64; 2]) {
    shift_pointer(core, cad_app::interaction::PointerPhase::Down, pixel);
    assert!(
        core.grip_drag_active(),
        "a Shift press on a grip of the open session arms the drag"
    );
    shift_pointer(core, cad_app::interaction::PointerPhase::Up, pixel);
    assert!(
        !core.grip_drag_active(),
        "the Shift release consumes the drag"
    );
    click_select_at(core, pixel);
}

fn drag(core: &HostCore, press: [f64; 2], release: [f64; 2]) {
    primary(core, cad_app::interaction::PointerPhase::Down, press);
    primary(core, cad_app::interaction::PointerPhase::Move, release);
    primary(core, cad_app::interaction::PointerPhase::Up, release);
}

fn mouse_up_expecting_error(core: &HostCore, release: [f64; 2]) -> String {
    let result =
        EngineClient::dispatch(core, EngineRequest::Interaction(pointer_up(core, release)));
    let error = result.expect_err("the refused grip commit must not silently succeed");
    format!("{error:?}")
}

fn disable_drafting(core: &HostCore) {
    let mut controller = core.controller.borrow_mut();
    controller.set_snap_enabled(false);
    controller.set_snap_grid_enabled(false);
    controller.set_ortho_enabled(false);
}

fn select_entities(core: &HostCore, ids: &[EntityId]) {
    let document = core.controller.borrow().document_id;
    let refs = ids
        .iter()
        .map(|id| cad_app::selection::model_ref(document, *id))
        .collect();
    core.controller
        .borrow_mut()
        .set_selection(refs)
        .expect("the selection is valid");
}

fn selected_refs(core: &HostCore) -> Vec<cad_domain::SelectionRef> {
    core.controller.borrow().session.selection.refs().to_vec()
}

fn drawing_revision(core: &HostCore) -> Revision {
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

fn world_of(core: &HostCore, pixel: [f64; 2]) -> Point3 {
    let c = core.controller.borrow();
    let viewport = &c.application.workspace.viewports[&c.viewport_id];
    viewport
        .screen_to_world(pixel, viewport.logical_size)
        .expect("the pixel resolves onto the work plane")
}

fn assert_close(actual: Point3, expected: Point3, what: &str) {
    for (axis, (actual, expected)) in [
        ("x", (actual.x, expected.x)),
        ("y", (actual.y, expected.y)),
        ("z", (actual.z, expected.z)),
    ] {
        assert!(
            (actual - expected).abs() < 1e-9,
            "{what}: {axis} is {actual} but expected {expected}"
        );
    }
}

fn fixture() -> (HostCore, EntityId, EntityId) {
    let core = core();
    let (line, other) = add_two_lines(&core);
    core.controller
        .borrow_mut()
        .fit()
        .expect("the new lines fit");
    disable_drafting(&core);
    (core, line, other)
}

fn endpoint(entity: EntityId, index: u8) -> GripId {
    GripId {
        entity,
        kind: GripKind::Endpoint,
        index,
    }
}

fn cycle_to(core: &HostCore, mode: GripMode) {
    while core.grip_session().expect("hot").mode() != mode {
        dispatch_pointer(core, InteractionRequest::Confirm);
    }
}

/// Open a two-hot session on the start endpoint of each selected line.
fn two_hot_line_starts(core: &HostCore, line: EntityId, other: EntityId) -> (Point3, Point3) {
    select_entities(core, &[line, other]);
    let (line_start, _) = line_endpoints(core, line);
    let (other_start, _) = line_endpoints(core, other);
    click_on_grip(core, screen_of(core, line_start));
    shift_click_on_grip(core, screen_of(core, other_start));
    let session = core.grip_session().expect("the multi-hot session is open");
    assert_eq!(session.hot_count(), 2);
    assert!(session.contains(endpoint(line, 0)));
    assert!(session.contains(endpoint(other, 0)));
    assert!(session.hot().iter().any(|hot| hot.id == endpoint(line, 0)));
    assert!(session.hot().iter().any(|hot| hot.id == endpoint(other, 0)));
    assert_eq!(session.primary().map(|hot| hot.id), Some(endpoint(line, 0)));
    (line_start, other_start)
}

#[test]
fn shift_click_adds_and_removes_hot_handles_and_hot_markers_show_every_hot() {
    let (core, line, other) = fixture();
    select_entities(&core, &[line, other]);
    let (line_start, _) = line_endpoints(&core, line);
    let (other_start, _) = line_endpoints(&core, other);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let selection_before = selected_refs(&core);

    click_on_grip(&core, screen_of(&core, line_start));
    assert_eq!(core.grip_session().expect("hot").hot_count(), 1);
    core.sync_render().expect("the overlay syncs");
    assert_eq!(
        core.render.overlays().hot_grip_markers,
        vec![line_start],
        "the single hot handle has a hot marker"
    );

    // Shift+click the other line's start: a second hot handle on another entity.
    shift_click_on_grip(&core, screen_of(&core, other_start));
    let session = core.grip_session().expect("still hot");
    assert_eq!(session.hot_count(), 2);
    assert!(session.hot().iter().any(|hot| hot.id == endpoint(line, 0)));
    assert!(session.hot().iter().any(|hot| hot.id == endpoint(other, 0)));
    core.sync_render().expect("the overlay syncs");
    let overlays = core.render.overlays();
    assert_eq!(
        overlays.grip_markers.len(),
        6,
        "every grip of both selected lines still has its normal marker"
    );
    assert_eq!(
        overlays.hot_grip_markers.len(),
        2,
        "both hot handles have hot markers"
    );
    for hot in [line_start, other_start] {
        assert!(
            overlays
                .hot_grip_markers
                .iter()
                .any(|marker| (marker.x - hot.x).abs() < 1e-9 && (marker.y - hot.y).abs() < 1e-9),
            "the hot marker list must include {hot:?}, got {:?}",
            overlays.hot_grip_markers
        );
    }
    assert_eq!(
        selected_refs(&core),
        selection_before,
        "a Shift click on a handle never changes the selection"
    );
    assert_eq!(drawing_revision(&core), revision_before, "no write");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");

    // The mode survives a hot-set toggle: cycle to Move, then toggle another
    // handle in and out.
    cycle_to(&core, GripMode::Move);
    shift_click_on_grip(&core, screen_of(&core, other_start));
    let session = core.grip_session().expect("still hot");
    assert_eq!(session.hot_count(), 1);
    assert_eq!(session.mode(), GripMode::Move, "mode survives the toggle");
    assert!(session.hot().iter().any(|hot| hot.id == endpoint(line, 0)));
    core.sync_render().expect("the overlay syncs");
    assert_eq!(
        core.render.overlays().hot_grip_markers.len(),
        1,
        "the removed handle leaves the hot marker list"
    );

    // Removing the last hot handle ends the session and clears the hot markers.
    shift_click_on_grip(&core, screen_of(&core, line_start));
    assert!(
        !core.grip_session_active(),
        "the last toggle ends the session"
    );
    core.sync_render().expect("the overlay syncs");
    assert!(
        core.render.overlays().hot_grip_markers.is_empty(),
        "no open session has no hot markers"
    );
    assert_eq!(drawing_revision(&core), revision_before, "still no write");
    assert_eq!(undo_depth(&core), undo_before, "still no undo entry");
}

#[test]
fn shift_click_with_no_session_keeps_selection_semantics_and_opens_nothing() {
    let (core, line, other) = fixture();
    select_entities(&core, &[line]);
    let (start, _) = line_endpoints(&core, line);
    let pixel = screen_of(&core, start);

    // Shift + press on a grip with no session open does not arm a grip drag and
    // the release opens no session.
    shift_pointer(&core, cad_app::interaction::PointerPhase::Down, pixel);
    assert!(
        !core.grip_drag_active(),
        "Shift with no session never arms a grip drag"
    );
    shift_pointer(&core, cad_app::interaction::PointerPhase::Up, pixel);
    assert!(
        !core.grip_session_active(),
        "Shift + click with no session opens no hot session"
    );

    // The ordinary Shift selection click runs unchanged (Add).
    let other_mid = Point3 {
        x: 0.5,
        y: 10.0,
        z: 0.0,
    };
    dispatch_pointer(
        &core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: screen_of(&core, other_mid),
                metrics_revision: revision_now(&core),
            },
            mode: SelectionMode::Add,
        },
    );
    let selected: Vec<EntityId> = selected_refs(&core)
        .iter()
        .map(|reference| reference.entity)
        .collect();
    assert!(selected.contains(&line));
    assert!(
        selected.contains(&other),
        "the Shift Add selected the other line"
    );
}

#[test]
fn multi_hot_stretch_moves_every_hot_handle_by_the_drag_displacement_in_one_transaction() {
    let (core, line, other) = fixture();
    let (_line_start, line_end) = line_endpoints(&core, line);
    let (_other_start, other_end) = line_endpoints(&core, other);
    let (line_start, other_start) = two_hot_line_starts(&core, line, other);
    assert_eq!(line_start, line_endpoints(&core, line).0);
    assert_eq!(other_start, line_endpoints(&core, other).0);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let selection_before = selected_refs(&core);

    let press = screen_of(&core, line_start);
    let release = screen_of(
        &core,
        Point3 {
            x: line_start.x + 1.0,
            y: line_start.y + 0.5,
            z: line_start.z,
        },
    );
    drag(&core, press, release);
    let target = world_of(&core, release);
    let delta = Point3 {
        x: target.x - line_start.x,
        y: target.y - line_start.y,
        z: target.z - line_start.z,
    };

    let (new_line_start, new_line_end) = line_endpoints(&core, line);
    assert_close(new_line_start, target, "the dragged hot endpoint");
    assert_eq!(
        new_line_end, line_end,
        "the unselected endpoint of the same line is untouched"
    );
    let (new_other_start, new_other_end) = line_endpoints(&core, other);
    assert_close(
        new_other_start,
        Point3 {
            x: other_start.x + delta.x,
            y: other_start.y + delta.y,
            z: other_start.z + delta.z,
        },
        "the other hot entity's handle moves by the same displacement",
    );
    assert_eq!(
        new_other_end, other_end,
        "the other entity's unselected endpoint is untouched"
    );
    assert_eq!(
        drawing_revision(&core),
        Revision(revision_before.0 + 1),
        "one transaction for both handles"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert_eq!(
        selected_refs(&core),
        selection_before,
        "the selection is unchanged by the stretch"
    );
    assert!(
        !core.grip_session_active(),
        "the commit ends the multi-hot session"
    );

    core.command(CommandId::Undo, CommandPayload::None)
        .expect("the multi-hot stretch is one undo step");
    assert_eq!(line_endpoints(&core, line), (line_start, line_end));
    assert_eq!(line_endpoints(&core, other), (other_start, other_end));
    assert_eq!(undo_depth(&core), undo_before, "one Undo restored both");
}

#[test]
fn multi_hot_move_translates_the_whole_selection_by_base_to_target() {
    let (core, line, other) = fixture();
    let (line_start, line_end) = line_endpoints(&core, line);
    let (other_start, other_end) = line_endpoints(&core, other);
    let (base, _) = two_hot_line_starts(&core, line, other);
    cycle_to(&core, GripMode::Move);
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);

    let press = screen_of(&core, base);
    let release = screen_of(
        &core,
        Point3 {
            x: base.x - 0.75,
            y: base.y + 1.5,
            z: base.z,
        },
    );
    drag(&core, press, release);
    let target = world_of(&core, release);
    let delta = Point3 {
        x: target.x - base.x,
        y: target.y - base.y,
        z: target.z - base.z,
    };

    // Move is a whole-selection translation: both endpoints of both lines move.
    for (actual, expected, what) in [
        (
            line_endpoints(&core, line).0,
            Point3 {
                x: line_start.x + delta.x,
                y: line_start.y + delta.y,
                z: line_start.z + delta.z,
            },
            "line start",
        ),
        (
            line_endpoints(&core, line).1,
            Point3 {
                x: line_end.x + delta.x,
                y: line_end.y + delta.y,
                z: line_end.z + delta.z,
            },
            "line end",
        ),
        (
            line_endpoints(&core, other).0,
            Point3 {
                x: other_start.x + delta.x,
                y: other_start.y + delta.y,
                z: other_start.z + delta.z,
            },
            "other start",
        ),
        (
            line_endpoints(&core, other).1,
            Point3 {
                x: other_end.x + delta.x,
                y: other_end.y + delta.y,
                z: other_end.z + delta.z,
            },
            "other end",
        ),
    ] {
        assert_close(actual, expected, what);
    }
    assert_eq!(
        drawing_revision(&core),
        Revision(revision_before.0 + 1),
        "one transaction"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert!(!core.grip_session_active(), "the commit ends the session");
}

#[test]
fn multi_hot_rotate_scale_mirror_refuse_by_name_and_write_nothing() {
    for mode in [GripMode::Rotate, GripMode::Scale, GripMode::Mirror] {
        let (core, line, other) = fixture();
        let (line_start, line_end) = line_endpoints(&core, line);
        let (other_start, other_end) = line_endpoints(&core, other);
        let (base, _) = two_hot_line_starts(&core, line, other);
        cycle_to(&core, mode);
        let revision_before = drawing_revision(&core);
        let undo_before = undo_depth(&core);

        let press = screen_of(&core, base);
        let release = screen_of(
            &core,
            Point3 {
                x: base.x + 2.0,
                y: base.y + 1.0,
                z: base.z,
            },
        );
        primary(&core, cad_app::interaction::PointerPhase::Down, press);
        primary(&core, cad_app::interaction::PointerPhase::Move, release);
        assert!(
            core.grip_ghost_preview().is_none(),
            "{mode:?}: a refused multi-hot transform promises no ghost"
        );
        let text = mouse_up_expecting_error(&core, release);
        assert!(
            text.contains(REASON_GRIP_MULTI_MODE_PENDING),
            "{mode:?} with two hot handles must refuse by name, got {text}"
        );
        assert_eq!(line_endpoints(&core, line), (line_start, line_end));
        assert_eq!(line_endpoints(&core, other), (other_start, other_end));
        assert_eq!(drawing_revision(&core), revision_before, "no transaction");
        assert_eq!(undo_depth(&core), undo_before, "no undo entry");
        let session = core
            .grip_session()
            .expect("the refused commit keeps the session");
        assert_eq!(session.hot_count(), 2, "the hot set survives the refusal");
        assert_eq!(session.mode(), mode);
    }
}

#[test]
fn multi_hot_stretch_with_copy_refuses_by_name_and_writes_nothing() {
    let (core, line, other) = fixture();
    let (line_start, line_end) = line_endpoints(&core, line);
    let (other_start, other_end) = line_endpoints(&core, other);
    let (base, _) = two_hot_line_starts(&core, line, other);
    assert!(core.toggle_grip_copy().expect("Copy toggles"));
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let press = screen_of(&core, base);
    let release = screen_of(
        &core,
        Point3 {
            x: base.x + 1.0,
            y: base.y + 1.0,
            z: base.z,
        },
    );
    primary(&core, cad_app::interaction::PointerPhase::Down, press);
    primary(&core, cad_app::interaction::PointerPhase::Move, release);
    let text = mouse_up_expecting_error(&core, release);
    assert!(
        text.contains(REASON_GRIP_COPY_PENDING),
        "multi-hot Stretch + Copy must refuse by name, got {text}"
    );
    assert_eq!(line_endpoints(&core, line), (line_start, line_end));
    assert_eq!(line_endpoints(&core, other), (other_start, other_end));
    assert_eq!(drawing_revision(&core), revision_before, "no transaction");
    assert_eq!(undo_depth(&core), undo_before, "no undo entry");
    assert_eq!(
        core.grip_session().expect("hot").hot_count(),
        2,
        "the hot set survives the refusal"
    );
}

#[test]
fn multi_hot_move_with_copy_copies_the_whole_selection_in_one_transaction() {
    let (core, line, other) = fixture();
    let (line_start, line_end) = line_endpoints(&core, line);
    let (other_start, other_end) = line_endpoints(&core, other);
    let (base, _) = two_hot_line_starts(&core, line, other);
    cycle_to(&core, GripMode::Move);
    assert!(core.toggle_grip_copy().expect("Copy toggles"));
    let revision_before = drawing_revision(&core);
    let undo_before = undo_depth(&core);
    let ids_before: Vec<EntityId> = core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing")
        .model_space()
        .iter()
        .map(|entity| entity.id)
        .collect();

    let press = screen_of(&core, base);
    let release = screen_of(
        &core,
        Point3 {
            x: base.x + 3.0,
            y: base.y - 2.0,
            z: base.z,
        },
    );
    drag(&core, press, release);
    let target = world_of(&core, release);
    let delta = Point3 {
        x: target.x - base.x,
        y: target.y - base.y,
        z: target.z - base.z,
    };

    assert_eq!(
        line_endpoints(&core, line),
        (line_start, line_end),
        "Copy retains the source line"
    );
    assert_eq!(
        line_endpoints(&core, other),
        (other_start, other_end),
        "Copy retains the other source line"
    );
    let ids_after: Vec<EntityId> = core
        .controller
        .borrow()
        .drawing()
        .expect("a drawing")
        .model_space()
        .iter()
        .map(|entity| entity.id)
        .collect();
    assert_eq!(
        ids_after.len(),
        ids_before.len() + 2,
        "exactly one translated copy per selected line"
    );
    let copies: Vec<EntityId> = ids_after
        .into_iter()
        .filter(|id| !ids_before.contains(id))
        .collect();
    let mut copied_lines = 0;
    for id in copies {
        let (start, end) = line_endpoints(&core, id);
        let from_source = [(line_start, line_end), (other_start, other_end)]
            .into_iter()
            .find(|(source_start, source_end)| {
                (start.x - (source_start.x + delta.x)).abs() < 1e-9
                    && (start.y - (source_start.y + delta.y)).abs() < 1e-9
                    && (end.x - (source_end.x + delta.x)).abs() < 1e-9
                    && (end.y - (source_end.y + delta.y)).abs() < 1e-9
            });
        assert!(from_source.is_some(), "copy {id:?} is a translated source");
        copied_lines += 1;
    }
    assert_eq!(copied_lines, 2, "both selected lines were copied");
    assert_eq!(
        drawing_revision(&core),
        Revision(revision_before.0 + 1),
        "one transaction for both copies"
    );
    assert_eq!(undo_depth(&core), undo_before + 1, "one undo entry");
    assert!(!core.grip_session_active(), "the commit ends the session");
}
