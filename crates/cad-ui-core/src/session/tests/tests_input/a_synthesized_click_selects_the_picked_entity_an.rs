#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_synthesized_click_selects_the_picked_entity_and_feeds_the_overlay_flags_path() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let pixel = screen_of(&session, demo_circle_rim(&session));
    // The pick the host will run at that pixel: the click must select exactly
    // this object (never an invented one).
    let expected = {
        let c = session.core.controller.borrow();
        let drawing = c.drawing().expect("the demo document");
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        cad_app::picking::pick_at_screen(
            &drawing,
            c.document_id,
            &viewport.camera,
            pixel,
            viewport.logical_size,
            &cad_domain::TolerancePolicy::default(),
            cad_app::BackFacePolicy::Cull,
        )
        .expect("the demo circle rim is pickable")
        .hit
        .expect("the demo circle rim is pickable")
        .source
    };
    let camera_before = viewport_camera(&session);

    session
        .handle_input(&pointer_at(InputKind::PointerDown, 1, pixel, None))
        .expect("the press is admitted");
    session
        .handle_input(&pointer_at(InputKind::PointerUp, 2, pixel, None))
        .expect("the release is admitted");
    assert_eq!(
        session.snapshot(None, None, 0).error,
        None,
        "a click must complete without a business error"
    );

    let selected = session
        .core
        .controller
        .borrow()
        .session
        .selection
        .refs()
        .to_vec();
    assert_eq!(
        selected,
        vec![expected.clone()],
        "a click replaces the selection with the real pick result"
    );
    assert_eq!(
        viewport_camera(&session),
        camera_before,
        "a click must not pan the view"
    );
    // The selection reaches the overlay inputs that produce FLAG_SELECTED.
    assert!(
        session.core.render.overlays().selection.contains(&expected),
        "the picked ref must reach the entity-flags input"
    );

    // And the frozen status block describes it honestly.
    let selection = session.snapshot(None, None, 0).selection;
    assert_eq!(selection.count, 1);
    assert!(!selection.empty);
    assert!(selection.mixed_keys.is_empty());
    let id_row = selection
        .rows
        .iter()
        .find(|row| row.key == "id")
        .expect("a single selection reports its identity rows");
    assert_eq!(id_row.value, Some(expected.entity.0.to_string()));
}
#[test]
pub(crate) fn a_primary_drag_is_a_box_selection_and_never_pans() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let camera_before = viewport_camera(&session);
    let start = screen_of(&session, demo_circle_rim(&session));
    let end = [
        start[0] + DRAG_THRESHOLD_LOGICAL_PX + 20.0,
        start[1] + DRAG_THRESHOLD_LOGICAL_PX + 20.0,
    ];

    session
        .handle_input(&pointer_at(InputKind::PointerDown, 1, start, None))
        .unwrap();
    session
        .handle_input(&pointer_at(InputKind::PointerMove, 2, end, None))
        .unwrap();
    session
        .handle_input(&pointer_at(InputKind::PointerUp, 3, end, None))
        .unwrap();

    // The single winner for a 2D primary drag is box selection (ADR 0014 B.2):
    // the view must not pan, even though the gesture crossed the drag threshold.
    assert_eq!(
        viewport_camera(&session),
        camera_before,
        "a 2D primary drag is a box selection, not a pan (ADR 0014 B.2)"
    );
    // Whatever the box gesture resolved, the status block mirrors the session's
    // real selection; it never fabricates one.
    assert_eq!(
        session.snapshot(None, None, 0).selection.count as usize,
        session.core.controller.borrow().session.selection.len(),
        "the status selection block stays honest about what the box selected"
    );
}
#[test]
pub(crate) fn a_middle_drag_pans_without_selecting() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let camera_before = viewport_camera(&session);
    let start = screen_of(&session, demo_circle_rim(&session));
    let end = [start[0], start[1] + 40.0];

    session
        .handle_input(&pointer_at(
            InputKind::PointerDown,
            1,
            start,
            Some(BUTTON_MIDDLE),
        ))
        .unwrap();
    session
        .handle_input(&pointer_at(InputKind::PointerMove, 2, end, None))
        .unwrap();
    session
        .handle_input(&pointer_at(
            InputKind::PointerUp,
            3,
            end,
            Some(BUTTON_MIDDLE),
        ))
        .unwrap();

    assert!(
        session
            .core
            .controller
            .borrow()
            .session
            .selection
            .is_empty(),
        "the middle button is a pan gesture, never a selection"
    );
    assert_ne!(
        viewport_camera(&session),
        camera_before,
        "a middle drag pans the view"
    );
}
#[test]
pub(crate) fn device_maps_to_the_pointer_kind_and_absent_means_mouse() {
    assert_eq!(pointer_kind(None), PointerKind::Mouse);
    assert_eq!(pointer_kind(Some(ProbeDevice::Mouse)), PointerKind::Mouse);
    assert_eq!(pointer_kind(Some(ProbeDevice::Touch)), PointerKind::Touch);
    assert_eq!(pointer_kind(Some(ProbeDevice::Pen)), PointerKind::Pen);

    // The mapping reaches every pointer phase's typed request, so the host can
    // arbitrate by device. `pen` is deliberately its own kind (the host treats it
    // as mouse-like); an absent report is exactly mouse.
    for (device, expected) in [
        (None, PointerKind::Mouse),
        (Some(ProbeDevice::Mouse), PointerKind::Mouse),
        (Some(ProbeDevice::Touch), PointerKind::Touch),
        (Some(ProbeDevice::Pen), PointerKind::Pen),
    ] {
        let mut down = pointer_at(InputKind::PointerDown, 1, [10.0, 20.0], None);
        down.device = device;
        let (requests, _) = plan_input(None, &down, 7, ClickIntent::SelectReplace).unwrap();
        match &requests[0] {
            InteractionRequest::Pointer { kind, .. } => {
                assert_eq!(*kind, expected, "device {device:?} maps to {expected:?}");
            }
            other => panic!("unexpected request: {other:?}"),
        }
    }
}
#[test]
pub(crate) fn pinch_maps_to_a_typed_pinch_with_pointer_pan_signs() {
    let mut pinch = probe(InputKind::Pinch);
    pinch.x = Some(100.0);
    pinch.y = Some(50.0);
    pinch.dx = Some(5.0);
    pinch.dy = Some(-4.0);
    pinch.scale = Some(1.5);
    let (requests, next) = plan_input(None, &pinch, 7, ClickIntent::SelectReplace).unwrap();
    assert!(next.is_none(), "a pinch starts no press");
    match &requests[0] {
        InteractionRequest::Pinch {
            position:
                PointInput::CanvasLocal {
                    logical_position,
                    metrics_revision,
                },
            delta_logical,
            scale,
            phase,
        } => {
            assert_eq!(*logical_position, [100.0, 50.0]);
            assert_eq!(*metrics_revision, 7);
            assert_eq!(
                *delta_logical,
                [5.0, -4.0],
                "the midpoint delta keeps the pointer/pan sign (y down), not the wheel's inverted dy"
            );
            assert_eq!(*scale, 1.5, "the incremental multiplier travels unchanged");
            assert_eq!(
                *phase, None,
                "an omitted wire phase keeps the legacy stateless pinch"
            );
        }
        other => panic!("expected a Pinch request: {other:?}"),
    }
    // The stateless mapping agrees with the planned one.
    assert!(matches!(
        interaction_request(&pinch, 7).unwrap(),
        InteractionRequest::Pinch { .. }
    ));
}
#[test]
pub(crate) fn pinch_refuses_a_non_positive_scale_a_missing_midpoint_and_a_bad_delta() {
    for scale in [0.0f32, -0.5, f32::NAN, f32::INFINITY] {
        let mut pinch = probe(InputKind::Pinch);
        pinch.x = Some(10.0);
        pinch.y = Some(10.0);
        pinch.scale = Some(scale);
        let error = plan_input(None, &pinch, 0, ClickIntent::SelectReplace).unwrap_err();
        assert!(error.contains("pinch scale"), "scale {scale}: {error}");
        assert!(interaction_request(&pinch, 0).is_err());
    }

    // The midpoint is mandatory (a zoom anchor cannot be invented).
    let mut missing = probe(InputKind::Pinch);
    missing.scale = Some(1.0);
    assert!(plan_input(None, &missing, 0, ClickIntent::SelectReplace).is_err());

    // A non-finite midpoint delta is refused too.
    let mut bad_delta = probe(InputKind::Pinch);
    bad_delta.x = Some(10.0);
    bad_delta.y = Some(10.0);
    bad_delta.dx = Some(f32::NAN);
    let error = plan_input(None, &bad_delta, 0, ClickIntent::SelectReplace).unwrap_err();
    assert!(error.contains("pinch midpoint delta"), "{error}");
}
#[test]
pub(crate) fn a_touch_tap_still_selects_the_picked_entity() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let pixel = screen_of(&session, demo_circle_rim(&session));
    let expected = {
        let c = session.core.controller.borrow();
        let drawing = c.drawing().expect("the demo document");
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        cad_app::picking::pick_at_screen(
            &drawing,
            c.document_id,
            &viewport.camera,
            pixel,
            viewport.logical_size,
            &cad_domain::TolerancePolicy::default(),
            cad_app::BackFacePolicy::Cull,
        )
        .expect("the demo circle rim is pickable")
        .hit
        .expect("the demo circle rim is pickable")
        .source
    };
    let camera_before = viewport_camera(&session);

    // One finger: down/up with no movement is still a tap → select, never pan.
    let mut down = pointer_at(InputKind::PointerDown, 1, pixel, None);
    down.device = Some(ProbeDevice::Touch);
    session
        .handle_input(&down)
        .expect("the touch press is admitted");
    let mut up = pointer_at(InputKind::PointerUp, 2, pixel, None);
    up.device = Some(ProbeDevice::Touch);
    session
        .handle_input(&up)
        .expect("the touch release is admitted");
    assert_eq!(session.snapshot(None, None, 0).error, None);

    assert_eq!(
        session
            .core
            .controller
            .borrow()
            .session
            .selection
            .refs()
            .to_vec(),
        vec![expected],
        "a touch tap selects exactly the real pick"
    );
    assert_eq!(
        viewport_camera(&session),
        camera_before,
        "a touch tap must not pan the view"
    );
}
#[test]
pub(crate) fn a_touch_drag_carries_its_device_kind_to_the_host_on_every_phase() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    // The session is the only place the wire `device` becomes `PointerKind`; a
    // drag must keep it on the press, the move and the release, so the host can
    // arbitrate a one-finger pan on all three.
    let start = [100.0, 100.0];
    let end = [160.0, 140.0];
    let camera_before = viewport_camera(&session);
    for (sequence, kind, position) in [
        (1, InputKind::PointerDown, start),
        (2, InputKind::PointerMove, end),
        (3, InputKind::PointerUp, end),
    ] {
        let mut input = pointer_at(kind, sequence, position, None);
        input.device = Some(ProbeDevice::Touch);
        session
            .handle_input(&input)
            .unwrap_or_else(|error| panic!("{kind:?} refused: {error}"));
    }
    assert_eq!(session.snapshot(None, None, 0).error, None);
    assert!(
        session
            .core
            .controller
            .borrow()
            .session
            .selection
            .is_empty(),
        "a one-finger drag pans; it must never box-select"
    );
    assert_ne!(
        viewport_camera(&session),
        camera_before,
        "a one-finger touch drag pans the view"
    );
}
