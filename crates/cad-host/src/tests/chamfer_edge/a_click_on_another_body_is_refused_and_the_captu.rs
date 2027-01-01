#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_click_on_another_body_is_refused_and_the_capture_stays_armed() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0), box_body(BODY_B, 30.0)]);
    // A perspective view of the first box; the second is far to the right, still
    // projected by the same camera.
    let mut controller = core.controller.borrow_mut();
    let id = controller.viewport_id;
    let viewport = controller
        .application
        .workspace
        .viewports
        .get_mut(&id)
        .unwrap();
    viewport.camera = Camera::top_view_2d();
    viewport.camera.projection = Projection::Orthographic { scale: 1.0 };
    viewport.logical_size = [800.0, 600.0];
    drop(controller);
    // Select A **through a face ref**: the collapse rule must accept it.
    select_body(
        &core,
        BODY_A,
        Some(SubElementId {
            source_key: "face-0".into(),
            topology_revision: Revision(0),
        }),
    );
    start_chamfer_edge(&core);

    let other_pixel = screen_of(&core, p3(35.0, 5.0, 10.0));
    let error = click_logical(&core, other_pixel).expect_err("that is the other body");
    let CadError::InvalidInput(text) = error else {
        panic!("expected an InvalidInput refusal, got {error:?}");
    };
    assert!(
        text.starts_with("chamferedge.pick_not_selected_body:"),
        "{text}"
    );
    assert!(
        captured_points(&core).is_empty(),
        "a refused pick consumes no capture step"
    );

    let own_pixel = screen_of(&core, p3(5.0, 5.0, 10.0));
    click_logical(&core, own_pixel).expect("the selected body is picked");
    assert_eq!(captured_points(&core).len(), 1);
}
#[test]
pub(crate) fn a_click_on_empty_space_is_pick_missed_and_changes_nothing() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    perspective_view(&core);
    select_body(&core, BODY_A, None);
    start_chamfer_edge(&core);

    let error = click_logical(&core, [5.0, 5.0]).expect_err("the top-left corner is empty sky");
    let CadError::InvalidInput(text) = error else {
        panic!("expected an InvalidInput refusal, got {error:?}");
    };
    assert!(text.starts_with("chamferedge.pick_missed:"), "{text}");
    assert!(captured_points(&core).is_empty());
}
#[test]
pub(crate) fn a_second_click_is_another_edge_pick_and_an_empty_click_consumes_nothing() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    perspective_view(&core);
    select_body(&core, BODY_A, None);
    start_chamfer_edge(&core);

    let pixel = screen_of(&core, p3(5.0, 0.0, 10.0));
    click_logical(&core, pixel).expect("the first pick captures the seed");

    // Round 61: after the first edge the capture is still an entity-pick step
    // (multi-edge), so an empty-space click is the ordinary `pick_missed`
    // refusal, not a "ready" refusal, and it stores no second seed.
    let error = click_logical(&core, [5.0, 5.0]).expect_err("empty sky hits no edge seed");
    let CadError::InvalidInput(text) = error else {
        panic!("expected the pick-missed refusal, got {error:?}");
    };
    assert!(
        text.starts_with("chamferedge.pick_missed:"),
        "the miss names the missing pick: {text}"
    );
    assert!(
        core.controller.borrow().session.draw_accepts_entity_pick(),
        "the capture still accepts further edge picks after the first"
    );
    assert_eq!(
        captured_points(&core).len(),
        1,
        "the missed click changes no capture state"
    );

    // A second click on the selected body IS another edge pick, in order.
    let second = p3(5.0, 5.0, 10.0);
    click_logical(&core, screen_of(&core, second)).expect("the second edge pick is captured");
    let points = captured_points(&core);
    assert_eq!(points.len(), 2, "both edges are in the capture");
    assert!(
        (points[1].x - second.x).abs() < 1e-6
            && (points[1].y - second.y).abs() < 1e-6
            && (points[1].z - second.z).abs() < 1e-6,
        "the second seed is its pixel hit point, got {:?}",
        points[1]
    );
}

// ---- fail-fast at tool start ---------------------------------------------
#[test]
pub(crate) fn a_carrier_without_a_modeler_refuses_at_tool_start_without_a_click() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    select_body(&core, BODY_A, None);

    let error = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::ChamferEdge)),
    )
    .expect_err("no modeler on this carrier");
    match error {
        RequestError::Execution(CadError::Unsupported(reason)) => {
            assert_eq!(reason, "unsupported-runtime: solid-modeler");
        }
        other => panic!("expected the named modeler refusal, got {other:?}"),
    }
    assert_eq!(
        core.controller.borrow().session.draw_kind(),
        None,
        "a refused start arms no capture"
    );
}
#[test]
pub(crate) fn an_empty_selection_refuses_at_tool_start_even_with_a_modeler_slot_checked_first() {
    // The selection half of the tool-start gate is shared with the command
    // (`cad_app::chamfer_edge_target`); here the no-modeler gate fires first on
    // this synthetic carrier, so the selection rule itself is pinned in
    // `cad-app`'s contracts. This test only proves the gate runs before the
    // session owns the pointer.
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    let before = core.controller.borrow().session.selection.refs().to_vec();
    assert!(before.is_empty());
    let _ = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::ChamferEdge)),
    );
    assert_eq!(core.controller.borrow().session.draw_kind(), None);
    assert!(matches!(
        core.controller.borrow().session.tool,
        cad_app::ToolState::Idle
    ));
}
#[test]
pub(crate) fn the_chamfer_edge_kind_is_work_only_so_a_viewer_tool_start_is_refused() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    // A modeler exists and the selection **is** a valid exact solid, so the only
    // possible refusal is the Work-only authorization — the same
    // `PermissionDenied` a typed `CHAMFEREDGE` gets from the command path.
    inject_fake_modeler(&core);
    select_body(&core, BODY_A, None);
    core.controller
        .borrow_mut()
        .session
        .switch_mode(AppMode::Viewer)
        .expect("Viewer is legal");
    let error = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::ChamferEdge)),
    )
    .expect_err("a Viewer cannot chamfer");
    match error {
        RequestError::Execution(CadError::PermissionDenied) => {}
        other => panic!("expected PermissionDenied, got {other:?}"),
    }
    assert_eq!(core.controller.borrow().session.draw_kind(), None);

    // The authorization comes **first**, so an invalid selection cannot change
    // the refusal code: the tool start and the command path agree on
    // `PermissionDenied` even when the selection would otherwise be
    // `chamferedge.selection_changed`.
    select_body(&core, BODY_B, None);
    let error = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::ChamferEdge)),
    )
    .expect_err("still permission, not the selection code");
    match error {
        RequestError::Execution(CadError::PermissionDenied) => {}
        other => panic!("expected PermissionDenied before the selection check, got {other:?}"),
    }
    assert_eq!(core.controller.borrow().session.draw_kind(), None);
}

// ---- PRESSPULL: the same one-pick shape -----------------------------------
//
// PRESSPULL reuses the CHAMFEREDGE capture shape (a pixel pick as the kernel's
// face seed over the selected exact body), so it is pinned here against the same
// perspective fixture: the route must not fall back to the work-plane projection,
// and a pick on another body must be refused without consuming the capture.
pub(crate) fn start_press_pull(core: &HostCore) {
    core.controller
        .borrow_mut()
        .session
        .begin_draw(DrawToolKind::PressPull)
        .expect("the session starts the one-pick capture");
}
#[test]
pub(crate) fn press_pull_captures_the_pixel_hit_point_and_refuses_another_body() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0), box_body(BODY_B, 20.0)]);
    perspective_view(&core);
    select_body(&core, BODY_A, None);
    start_press_pull(&core);

    // A click on the other body is no pick for this capture: named refusal, and
    // the capture stays armed with zero points.
    let other = screen_of(&core, p3(25.0, 5.0, 10.0));
    let error = click_logical(&core, other).expect_err("another body is not the target");
    let text = match error {
        CadError::InvalidInput(text) => text,
        other => panic!("expected a named refusal, got {other:?}"),
    };
    assert!(
        text.starts_with("presspull.pick_not_selected_body:"),
        "{text}"
    );
    assert!(captured_points(&core).is_empty());

    // The selected body's top face centre is captured as the hit point itself.
    let top = p3(5.0, 5.0, 10.0);
    click_logical(&core, screen_of(&core, top)).expect("the selected body's face is picked");
    let points = captured_points(&core);
    assert_eq!(points.len(), 1);
    assert!(
        (points[0].x - top.x).abs() < 1e-6
            && (points[0].y - top.y).abs() < 1e-6
            && (points[0].z - top.z).abs() < 1e-6,
        "the seed is the pixel hit point, got {:?}",
        points[0]
    );
}
#[test]
pub(crate) fn press_pull_starts_on_a_mesh_face_without_a_solid_modeler() {
    let core = core();
    install_bodies(&core, vec![mesh_body(MESH_BODY)]);
    perspective_view(&core);
    select_body(
        &core,
        MESH_BODY,
        Some(SubElementId {
            source_key: "top".into(),
            topology_revision: Revision(0),
        }),
    );
    // No exact-solid modeler is installed: a mesh face edit is kernel-free.
    EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::PressPull)),
    )
    .expect("a mesh face starts the kernel-free capture");
    assert_eq!(
        core.controller.borrow().session.draw_kind(),
        Some(DrawToolKind::PressPull)
    );
    let top = p3(5.0, 5.0, 10.0);
    click_logical(&core, screen_of(&core, top)).expect("the mesh face is picked");
    let points = captured_points(&core);
    assert_eq!(points.len(), 1);
    assert!((points[0].z - top.z).abs() < 1e-6);
}
#[test]
pub(crate) fn press_pull_start_refuses_a_carrier_without_a_modeler_by_name() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    select_body(&core, BODY_A, None);
    let error = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::PressPull)),
    )
    .expect_err("no modeler means no face move");
    match error {
        RequestError::Execution(CadError::Unsupported(text)) => {
            assert!(text.contains("solid-modeler"), "{text}")
        }
        other => panic!("expected the named capability refusal, got {other:?}"),
    }
    assert_eq!(core.controller.borrow().session.draw_kind(), None);
}

// ---- Push/Pull on a drawn profile -----------------------------------------
//
// SketchUp's first push/pull starts on a closed planar profile, not on a solid
// face: the tool must arm the **EXTRUDE** command (one transaction, the same
// named refusals) instead of the one-pick face capture. The profile row stays
// the durable input.
pub(crate) const PROFILE: u128 = 940;
pub(crate) fn closed_rect_profile(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            points: vec![
                p3(0.0, 0.0, 0.0),
                p3(4.0, 0.0, 0.0),
                p3(4.0, 3.0, 0.0),
                p3(0.0, 3.0, 0.0),
            ],
            bulges: vec![0.0; 4],
            closed: true,
            width: 0.0,
        },
        draw_order: id as i64,
    }
}
#[test]
pub(crate) fn press_pull_starts_the_extrusion_on_a_closed_profile_selection() {
    let core = core();
    install_bodies(&core, vec![closed_rect_profile(PROFILE)]);
    inject_fake_modeler(&core);
    select_body(&core, PROFILE, None);
    EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::PressPull)),
    )
    .expect("a closed profile starts Push/Pull");
    // No face to pick: the armed capture is the zero-point extrusion, so the
    // signed distance is the Measurements channel and Enter commits EXTRUDE.
    assert_eq!(
        core.controller.borrow().session.draw_kind(),
        Some(DrawToolKind::Extrude)
    );
    assert!(captured_points(&core).is_empty());
}
#[test]
pub(crate) fn press_pull_keeps_the_face_capture_for_a_body_selection() {
    let core = core();
    install_bodies(
        &core,
        vec![box_body(BODY_A, 0.0), closed_rect_profile(PROFILE)],
    );
    inject_fake_modeler(&core);
    // The profile is installed too: the route must be decided by the selection,
    // not by what happens to be in the drawing.
    select_body(&core, BODY_A, None);
    EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::PressPull)),
    )
    .expect("a body is still the one-pick face capture");
    assert_eq!(
        core.controller.borrow().session.draw_kind(),
        Some(DrawToolKind::PressPull)
    );
}
#[test]
pub(crate) fn confirming_push_pull_on_a_profile_asks_the_kernel_for_the_extrusion() {
    let core = core();
    install_bodies(&core, vec![closed_rect_profile(PROFILE)]);
    inject_fake_modeler(&core);
    select_body(&core, PROFILE, None);
    {
        let mut controller = core.controller.borrow_mut();
        controller
            .session
            .set_tool_parameter(
                cad_app::ToolParameter::ExtrudeDistance,
                cad_app::ToolValue::Number(2.0),
            )
            .unwrap();
    }
    // The real start path (not `session.begin_draw`, which would arm the face
    // capture): Push/Pull on a closed profile arms the zero-point extrusion.
    EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::PressPull)),
    )
    .expect("the profile starts Push/Pull");
    // Enter reaches the real command through the intent map; the fake modeler
    // names itself, so the refusal proves `ExtrudeProfile` is the request.
    let error = core
        .controller
        .borrow_mut()
        .confirm_draw()
        .expect_err("the test modeler never executes a real extrusion");
    match error {
        CadError::Unsupported(text) => {
            assert!(text.contains("test.modeler_not_called"), "{text}")
        }
        other => panic!("expected the modeler's own refusal, got {other:?}"),
    }
    assert_eq!(
        core.controller.borrow().drawing().unwrap().revision(),
        Revision(0)
    );
}
#[test]
pub(crate) fn a_carrier_without_a_modeler_refuses_push_pull_on_a_profile_first() {
    let core = core();
    install_bodies(&core, vec![closed_rect_profile(PROFILE)]);
    select_body(&core, PROFILE, None);
    let error = EngineClient::dispatch(
        &core,
        EngineRequest::Interaction(InteractionRequest::BeginDraw(DrawToolKind::PressPull)),
    )
    .expect_err("extruding a profile needs the kernel");
    match error {
        RequestError::Execution(CadError::Unsupported(text)) => {
            assert!(text.contains("solid-modeler"), "{text}")
        }
        other => panic!("expected the named capability refusal, got {other:?}"),
    }
    assert_eq!(core.controller.borrow().session.draw_kind(), None);
}
