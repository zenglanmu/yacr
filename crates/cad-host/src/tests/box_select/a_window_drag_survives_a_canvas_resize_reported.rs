#![allow(unused_imports, unused_macros)]
use super::*;

/// A window drag whose *press* is reported in the same batch as the canvas
/// resize must still select.
///
/// This is the regression for the real GUI run: the first pointer event after
/// a layout change reports the new `.native-input` rect **and** the press
/// together, so the host applies the new canvas metrics in the same tick that
/// already admitted the press. That metrics change used to clear the just-made
/// press, and the following move then degenerated to a zero-area gesture: the
/// drag dispatched no `SelectInBox` at all (WINDOW read 0 on a rectangle that
/// fully contains the drawing). The canvas-local anchor is still a valid corner
/// after a resize, so the stationary press must survive it.
#[test]
pub(crate) fn a_window_drag_survives_a_canvas_resize_reported_with_the_press() {
    let size = std::rc::Rc::new(std::cell::Cell::new(OLD_CANVAS));
    let core = resize_core(size.clone());
    let initial_revision = core.request_context().metrics_revision.unwrap();
    assert_eq!(
        core.controller.borrow().application.workspace.viewports
            [&core.controller.borrow().viewport_id]
            .logical_size,
        OLD_CANVAS
    );

    // The resize and the press arrive together: 2% -> 98% of the new rect.
    size.set(NEW_CANVAS);
    let down = mouse(
        1,
        cad_app::interaction::PointerPhase::Down,
        [18.52, 6.82],
        initial_revision,
    );
    EngineClient::submit(
        &core,
        core.request_context(),
        EngineRequest::Interaction(down),
    )
    .unwrap();
    core.pump().unwrap();
    // The host tick then applies the reported canvas metrics.
    core.tick().unwrap();
    let revision = core.request_context().metrics_revision.unwrap();
    assert!(
        revision > initial_revision,
        "the resize advances the metrics revision"
    );

    let moved = mouse(
        1,
        cad_app::interaction::PointerPhase::Move,
        [907.48, 334.18],
        revision,
    );
    EngineClient::submit(
        &core,
        core.request_context(),
        EngineRequest::Interaction(moved),
    )
    .unwrap();
    core.pump().unwrap();
    assert!(
        core.navigation.box_gesture.borrow().is_some(),
        "the press survives the resize, so the move starts the box gesture"
    );

    let up = mouse(
        1,
        cad_app::interaction::PointerPhase::Up,
        [907.48, 334.18],
        revision,
    );
    EngineClient::submit(
        &core,
        core.request_context(),
        EngineRequest::Interaction(up),
    )
    .unwrap();
    core.pump().unwrap();

    assert_eq!(
        core.controller.borrow().session.selection.len(),
        4,
        "a near-full-canvas WINDOW must select the four lines it contains"
    );
}

// --- pen: mouse semantics ---------------------------------------------------
/// A single-contact pointer phase with an explicit device kind.
pub(crate) fn kinded_press(
    core: &HostCore,
    kind: cad_app::interaction::PointerKind,
    phase: cad_app::interaction::PointerPhase,
    position: [f64; 2],
) {
    dispatch_pointer(
        core,
        InteractionRequest::Pointer {
            id: PointerId(1),
            kind,
            phase,
            button: Some(PointerButton::Primary),
            position: PointInput::CanvasLocal {
                logical_position: position,
                metrics_revision: core.request_context().metrics_revision.unwrap(),
            },
            modifiers: cad_app::interaction::Modifiers::default(),
        },
    );
}
#[test]
pub(crate) fn a_pen_primary_drag_boxes_like_a_mouse() {
    let core = core();
    let fixture = box_fixture(&core);
    let camera_before = active_camera(&core);
    let anchor = corner(&core, BOX_MIN);
    let current = corner(&core, BOX_MAX);
    let pen = cad_app::interaction::PointerKind::Pen;

    kinded_press(&core, pen, cad_app::interaction::PointerPhase::Down, anchor);
    kinded_press(
        &core,
        pen,
        cad_app::interaction::PointerPhase::Move,
        current,
    );
    assert!(
        core.navigation.box_gesture.borrow().is_some(),
        "pen follows mouse semantics: a 2D primary drag is a box, not a pan"
    );
    assert_eq!(
        active_camera(&core),
        camera_before,
        "a pen box drag must not move the camera"
    );

    kinded_press(&core, pen, cad_app::interaction::PointerPhase::Up, current);
    let inside = cad_app::selection::model_ref(fixture.document, fixture.inside);
    assert!(
        selected_refs(&core).contains(&inside),
        "the pen WINDOW selection commits exactly like a mouse one"
    );
}
#[test]
pub(crate) fn the_left_drag_pans_preference_turns_a_mouse_primary_drag_into_a_pan() {
    let core = core();
    core.apply_setting(CadSettingKey::LeftDragPans, CadSettingValue::Bool(true))
        .expect("the input scheme is a writable setting");
    let _fixture = box_fixture(&core);
    let camera_before = active_camera(&core);
    let anchor = corner(&core, BOX_MIN);
    let current = corner(&core, BOX_MAX);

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
        core.navigation.box_gesture.borrow().is_none(),
        "the preference wins over the box rule: no rubber band starts"
    );
    assert!(
        core.render.overlays().selection_box.is_none(),
        "no box preview is published"
    );

    press(
        &core,
        cad_app::interaction::PointerPhase::Up,
        PointerButton::Primary,
        current,
        false,
    );
    assert_ne!(
        active_camera(&core),
        camera_before,
        "with `leftDragPans` on a mouse primary drag pans"
    );
    assert!(
        selected_refs(&core).is_empty(),
        "a pan gesture never runs a box selection"
    );
}
