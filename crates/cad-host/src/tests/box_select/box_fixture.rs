#![allow(unused_imports, unused_macros)]
use super::*;

/// Two synthetic entities plus the document, positioned so one is fully inside
/// the test rectangle and the other only crosses its border.
pub(crate) struct BoxFixture {
    pub(crate) document: cad_domain::DocumentId,
    pub(crate) inside: cad_domain::EntityId,
    pub(crate) crossing: cad_domain::EntityId,
}
/// A line fully inside the `(-40,-20)..(-12,-10)` world rectangle.
pub(crate) const INSIDE_LINE: [[f64; 2]; 2] = [[-30.0, -15.0], [-15.0, -15.0]];
/// A vertical line that only crosses the rectangle's lower/upper border.
pub(crate) const CROSSING_LINE: [[f64; 2]; 2] = [[-20.0, -25.0], [-20.0, 5.0]];
/// The world rectangle both directions drag over.
pub(crate) const BOX_MIN: (f64, f64) = (-40.0, -20.0);
pub(crate) const BOX_MAX: (f64, f64) = (-12.0, -10.0);
pub(crate) fn box_fixture(core: &HostCore) -> BoxFixture {
    let mut controller = core.controller.borrow_mut();
    let document = controller.document_id;
    let inside = controller
        .create_line(
            p(INSIDE_LINE[0][0], INSIDE_LINE[0][1]),
            p(INSIDE_LINE[1][0], INSIDE_LINE[1][1]),
        )
        .unwrap();
    let crossing = controller
        .create_line(
            p(CROSSING_LINE[0][0], CROSSING_LINE[0][1]),
            p(CROSSING_LINE[1][0], CROSSING_LINE[1][1]),
        )
        .unwrap();
    BoxFixture {
        document,
        inside: cad_domain::EntityId(inside.objects[0].0),
        crossing: cad_domain::EntityId(crossing.objects[0].0),
    }
}
pub(crate) fn modifiers(shift: bool) -> cad_app::interaction::Modifiers {
    cad_app::interaction::Modifiers {
        shift,
        ..cad_app::interaction::Modifiers::default()
    }
}
pub(crate) fn pointer_request(
    core: &HostCore,
    phase: cad_app::interaction::PointerPhase,
    button: PointerButton,
    position: [f64; 2],
    shift: bool,
) -> InteractionRequest {
    InteractionRequest::Pointer {
        id: PointerId(1),
        kind: cad_app::interaction::PointerKind::Mouse,
        phase,
        button: Some(button),
        position: PointInput::CanvasLocal {
            logical_position: position,
            metrics_revision: core.request_context().metrics_revision.unwrap(),
        },
        modifiers: modifiers(shift),
    }
}
pub(crate) fn press(
    core: &HostCore,
    phase: cad_app::interaction::PointerPhase,
    button: PointerButton,
    position: [f64; 2],
    shift: bool,
) {
    dispatch_pointer(core, pointer_request(core, phase, button, position, shift));
}
/// The screen corner for a world rectangle corner.
pub(crate) fn corner(core: &HostCore, world: (f64, f64)) -> [f64; 2] {
    screen_of(core, p(world.0, world.1))
}
pub(crate) fn selected_refs(core: &HostCore) -> Vec<cad_domain::SelectionRef> {
    core.controller.borrow().session.selection.refs().to_vec()
}
pub(crate) fn drawing_revision(core: &HostCore) -> cad_domain::Revision {
    core.controller.borrow().drawing().unwrap().revision()
}
pub(crate) fn set_three_d(core: &HostCore) {
    let (viewport_id, camera) = {
        let c = core.controller.borrow();
        (
            c.viewport_id,
            c.application.workspace.viewports[&c.viewport_id].camera,
        )
    };
    core.controller
        .borrow_mut()
        .application
        .workspace
        .viewports
        .get_mut(&viewport_id)
        .unwrap()
        .view_mode = cad_app::ViewMode2d3d::ThreeD { saved_2d: camera };
}

// --- 2D primary drag: box selection ----------------------------------------
#[test]
pub(crate) fn two_d_primary_drag_left_to_right_is_a_window_selection() {
    let core = core();
    let fixture = box_fixture(&core);
    let revision = drawing_revision(&core);
    let camera_before = active_camera(&core);
    // Left edge first: left-to-right is WINDOW.
    let anchor = corner(&core, BOX_MIN);
    let current = corner(&core, BOX_MAX);
    assert!(anchor[0] < current[0], "the fixture drags left to right");

    press(
        &core,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Primary,
        anchor,
        false,
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Primary,
        current,
        false,
    );

    assert!(
        core.navigation.box_gesture.borrow().is_some(),
        "a 2D primary drag must start a box gesture, not a pan"
    );
    assert_eq!(
        active_camera(&core),
        camera_before,
        "the camera must not move during a box drag"
    );
    assert!(
        selected_refs(&core).is_empty(),
        "nothing is selected until the box is released"
    );
    let overlay = core
        .render
        .overlays()
        .selection_box
        .expect("the live rubber band reaches the overlay inputs");
    assert!(
        !overlay.crossing,
        "left-to-right is WINDOW (crossing false)"
    );
    assert_eq!(
        overlay.segments.len(),
        4,
        "a WINDOW rectangle is four solid edges"
    );

    press(
        &core,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Primary,
        current,
        false,
    );

    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "the gesture is cleared on release"
    );
    assert!(
        core.render.overlays().selection_box.is_none(),
        "no rubber band survives the release"
    );
    let refs = selected_refs(&core);
    let inside = cad_app::selection::model_ref(fixture.document, fixture.inside);
    let crossing = cad_app::selection::model_ref(fixture.document, fixture.crossing);
    assert!(
        refs.contains(&inside),
        "WINDOW selects an entity fully inside the rectangle"
    );
    assert!(
        !refs.contains(&crossing),
        "WINDOW ignores an entity that only crosses the border"
    );
    assert_eq!(
        drawing_revision(&core),
        revision,
        "a box selection is read-only: no ChangeSet, no revision, no history"
    );
}
#[test]
pub(crate) fn two_d_primary_drag_right_to_left_is_a_crossing_selection() {
    let core = core();
    let fixture = box_fixture(&core);
    let revision = drawing_revision(&core);
    // Right edge first: right-to-left is CROSSING.
    let anchor = corner(&core, BOX_MAX);
    let current = corner(&core, BOX_MIN);
    assert!(current[0] < anchor[0], "the fixture drags right to left");

    press(
        &core,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Primary,
        anchor,
        false,
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Primary,
        current,
        false,
    );

    let overlay = core
        .render
        .overlays()
        .selection_box
        .expect("the live rubber band reaches the overlay inputs");
    assert!(
        overlay.crossing,
        "right-to-left is CROSSING (crossing true)"
    );
    assert!(
        !overlay.segments.is_empty(),
        "a CROSSING rectangle is tessellated into dashes"
    );

    press(
        &core,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Primary,
        current,
        false,
    );

    let refs = selected_refs(&core);
    let inside = cad_app::selection::model_ref(fixture.document, fixture.inside);
    let crossing = cad_app::selection::model_ref(fixture.document, fixture.crossing);
    assert!(
        refs.contains(&inside),
        "CROSSING still selects a fully contained entity"
    );
    assert!(
        refs.contains(&crossing),
        "CROSSING selects an entity that crosses the border too"
    );
    assert_eq!(drawing_revision(&core), revision, "no ChangeSet/history");
}

// --- middle drag: pan, in 2D and 3D -----------------------------------------
#[test]
pub(crate) fn two_d_middle_drag_pans_and_dispatches_no_box() {
    let core = core();
    let _ = box_fixture(&core);
    let probe = [100.0, 100.0];
    let world_before = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(probe, viewport.logical_size)
            .unwrap()
    };

    press(
        &core,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Middle,
        probe,
        false,
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Middle,
        [160.0, 100.0],
        false,
    );
    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "a middle drag must never start a box"
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Middle,
        [160.0, 100.0],
        false,
    );

    let world_after = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        viewport
            .screen_to_world(probe, viewport.logical_size)
            .unwrap()
    };
    assert_ne!(
        world_before, world_after,
        "a middle drag pans the world point under the pointer"
    );
    assert!(selected_refs(&core).is_empty(), "a pan selects nothing");
    assert!(core.render.overlays().selection_box.is_none());
}
#[test]
pub(crate) fn three_d_middle_drag_pans_and_dispatches_no_box() {
    let core = core();
    let _ = box_fixture(&core);
    set_three_d(&core);
    let camera_before = active_camera(&core);

    press(
        &core,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Middle,
        [100.0, 100.0],
        false,
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Middle,
        [160.0, 100.0],
        false,
    );
    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "middle drag is a pan in 3D too, never a box"
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Middle,
        [160.0, 100.0],
        false,
    );

    let camera_after = active_camera(&core);
    assert_ne!(camera_after, camera_before, "the 3D middle drag pans");
    assert_ne!(
        camera_after.target, camera_before.target,
        "pan translates the camera target"
    );
    assert!(core.render.overlays().selection_box.is_none());
}

// --- 3D primary drag: still orbits, never boxes -----------------------------
#[test]
pub(crate) fn three_d_primary_drag_orbits_and_never_boxes() {
    let core = core();
    let _ = box_fixture(&core);
    set_three_d(&core);
    let camera_before = active_camera(&core);
    let distance_before = camera_before.distance();

    press(
        &core,
        cad_app::interaction::PointerPhase::Down,
        PointerButton::Primary,
        [100.0, 100.0],
        false,
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Move,
        PointerButton::Primary,
        [160.0, 120.0],
        false,
    );
    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "3D primary drag is an orbit, never a box"
    );
    press(
        &core,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Primary,
        [160.0, 120.0],
        false,
    );

    let camera_after = active_camera(&core);
    assert_ne!(camera_after, camera_before, "3D primary drag still orbits");
    assert_eq!(
        camera_after.target, camera_before.target,
        "orbit preserves the camera target (a pan would translate it)"
    );
    assert!(
        (camera_after.distance() - distance_before).abs() < 1e-9,
        "orbit preserves the eye-target distance"
    );
    assert!(
        selected_refs(&core).is_empty(),
        "a 3D orbit never selects a box"
    );
    assert!(core.render.overlays().selection_box.is_none());
}

// --- sub-threshold press+release: still a single pick -----------------------
