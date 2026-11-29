#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_candidate_on_the_dragged_entity_itself_is_used_like_the_capture_path() {
    let core = core();
    // Only the dragged LINE exists, so the only candidates near the pointer are
    // its own handles.
    let scene = scene(&core, None);
    switches(&core, true, false, false, 10.0);
    // Just beyond the dragged start handle (x < 0), so the segment's
    // perpendicular foot is rejected and the own endpoint is the nearest
    // candidate.
    let move_pixel = screen_of(&core, point(-0.02, 0.02, 0.0));
    let raw = world_of(&core, move_pixel);
    assert!(
        raw.x < scene.grip.x,
        "the fixture's raw pointer must be beyond the handle: {raw:?}"
    );
    assert!(
        dist(raw, scene.grip) < aperture(&core),
        "the own handle must be inside the aperture: {} vs {}",
        dist(raw, scene.grip),
        aperture(&core)
    );

    // The shared rule, named directly: the capture path's resolver has **no**
    // self-exclusion (the candidate generator walks every model-space entity),
    // so the dragged entity's own endpoint is a normal candidate — and the drag
    // must agree with it rather than inventing a grip-only exclusion.
    let resolved = core
        .controller
        .borrow()
        .resolve_snap(raw)
        .expect("the snap query resolves")
        .expect("the own handle resolves as a candidate");
    assert_eq!(
        resolved.source.entity, scene.dragged,
        "the candidate comes from the dragged entity itself"
    );
    assert_eq!(resolved.kind.as_str(), "endpoint");
    assert_eq!(resolved.point, scene.grip);

    let revision_before = drawing_revision(&core);
    let preview = drag_to(&core, &scene, move_pixel);
    assert_eq!(
        preview, scene.grip,
        "the drag target snaps onto the dragged handle's own position"
    );
    release_at(&core, move_pixel);
    let (committed, other) = line_endpoints(&core, scene.dragged);
    assert_eq!(
        committed, scene.grip,
        "a drag in place is the model's zero-displacement no-op"
    );
    assert_eq!(other, point(10.0, 0.0, 0.0));
    assert_eq!(
        drawing_revision(&core),
        revision_before,
        "a drag that lands back on its own handle dispatches no command at all"
    );
}

// --- 6. a snapping drag still owns the pointer like any other drag ----------
#[test]
pub(crate) fn a_snapping_drag_still_does_not_navigate_and_still_swallows_the_click() {
    let core = core();
    let scene = scene(&core, Some((point(20.0, 4.0, 0.0), point(20.0, 12.0, 0.0))));
    switches(&core, true, false, false, 10.0);
    let move_pixel = screen_of(&core, point(20.1, 3.9, 0.0));
    // The post-release click lands on the **second** entity's rim: without the
    // swallow it would replace the selection, so the assertion below is a real
    // one (not a click that would have missed anyway).
    let click_pixel = screen_of(&core, point(20.0, 8.0, 0.0));
    let camera_before = active_camera(&core);
    let revision_before = drawing_revision(&core);
    let selection_before = selected_refs(&core);
    // Drain the setup's published deltas so "overlay-only" below is about the
    // drag itself.
    EngineClient::take_updates(&core).expect("the setup state is publishable");

    primary(&core, cad_app::interaction::PointerPhase::Down, scene.press);
    assert!(core.grip_drag_active());
    assert!(
        core.navigation.box_gesture.borrow().is_none(),
        "the grip wins the press: no box gesture starts"
    );
    primary(&core, cad_app::interaction::PointerPhase::Move, move_pixel);
    let updates = EngineClient::take_updates(&core).expect("the drag state is publishable");
    assert!(
        updates.navigation.is_none(),
        "a snapping grip drag must not publish a navigation delta"
    );
    assert!(
        updates.full.is_none(),
        "a snapping grip drag is overlay-only, not a full state change"
    );

    primary(&core, cad_app::interaction::PointerPhase::Up, move_pixel);
    assert!(!core.grip_drag_active());
    assert_eq!(
        active_camera(&core),
        camera_before,
        "committing a snapping drag never moves the camera"
    );
    assert_eq!(
        drawing_revision(&core),
        cad_domain::Revision(revision_before.0 + 1),
        "the snapping drag is one committed transaction"
    );

    // The click the session emits right after the release is swallowed.
    dispatch_pointer(
        &core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: click_pixel,
                metrics_revision: revision_now(&core),
            },
            mode: SelectionMode::Replace,
        },
    );
    assert_eq!(
        selected_refs(&core),
        selection_before,
        "the post-release click must not change the selection"
    );

    // ... and the same pixel really is a live pick: the latch is one-shot, so the
    // very next click on the second entity's rim replaces the selection. Without
    // this, the assertion above could pass on a click that would have missed.
    dispatch_pointer(
        &core,
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position: click_pixel,
                metrics_revision: revision_now(&core),
            },
            mode: SelectionMode::Replace,
        },
    );
    let document = core.controller.borrow().document_id;
    assert_eq!(
        selected_refs(&core),
        vec![cad_app::selection::model_ref(
            document,
            scene.target.expect("the scene has a target entity")
        )],
        "the swallowed pixel is a real pick on the second entity"
    );
}
