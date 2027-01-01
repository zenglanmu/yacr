#![allow(unused_imports, unused_macros)]
use super::*;

/// The one pick captures `PickHit.point` — not a work-plane projection — and the
/// session hands Enter the `FilletEdge { body, seeds }` intent (a one-element
/// seed list) that the host maps to `CommandPayload::SolidEdgeSeed { body, seed }`.
#[test]
pub(crate) fn fillet_edge_records_the_pixel_hit_point_as_the_body_and_seed_payload() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0)]);
    perspective_view(&core);
    inject_fake_modeler(&core);
    select_body(&core, BODY_A, None);
    start_fillet_edge(&core);

    // The middle of the top-front edge (`y = 0`, `z = 10`): FILLETEDGE's seed
    // names the edge, but the wire point is the raw pixel hit.
    let edge = p3(5.0, 0.0, 10.0);
    let pixel = screen_of(&core, edge);
    click_logical(&core, pixel).expect("the selected body's edge is picked");

    let points = captured_points(&core);
    assert_eq!(points.len(), 1, "one step, one captured seed");
    let seed = points[0];
    for (got, want, axis) in [
        (seed.x, edge.x, "x"),
        (seed.y, edge.y, "y"),
        (seed.z, edge.z, "z"),
    ] {
        assert!(
            (got - want).abs() < 1e-6,
            "the seed {axis} must be the pixel hit point ({want}), got {got}"
        );
    }

    let (work_plane_z, has_no_work_plane_point) = {
        let c = core.controller.borrow();
        let viewport = &c.application.workspace.viewports[&c.viewport_id];
        (
            viewport.work_plane.origin.z,
            viewport
                .camera
                .screen_to_plan_world(pixel, viewport.logical_size)
                .is_none(),
        )
    };
    assert!(
        (seed.z - work_plane_z).abs() > 1.0,
        "the seed z must not be the work plane's fabricated z (work plane z = \
         {work_plane_z}, seed z = {})",
        seed.z
    );
    assert!(
        has_no_work_plane_point,
        "a perspective view has no work-plane point, so the old projection route \
         cannot explain this seed"
    );

    // The capture is complete: Enter maps it to exactly one FILLETEDGE command.
    let document = core.controller.borrow().document_id;
    let command = core
        .controller
        .borrow()
        .session
        .draw_command()
        .expect("the capture names its command");
    assert_eq!(
        command,
        CommandId::Extended(ExtendedCommandId::FilletEdge),
        "the one-pick round stays FILLETEDGE, not a typed line"
    );

    let intent = core
        .controller
        .borrow()
        .session
        .draw_intent()
        .expect("the completed capture produces its intent");
    match intent {
        DrawIntent::FilletEdge { body, seeds } => {
            assert_eq!(
                seeds.len(),
                1,
                "a one-click capture carries exactly one seed"
            );
            let captured = seeds[0];
            assert_eq!(body.document, document);
            assert_eq!(body.entity, EntityId(BODY_A));
            assert!(
                body.instance.0.is_empty(),
                "the payload body is normalised to the row, not a block instance"
            );
            assert!(
                body.sub_element.is_none(),
                "the payload body drops the picked face sub-element"
            );
            for (got, want, axis) in [
                (captured.x, seed.x, "x"),
                (captured.y, seed.y, "y"),
                (captured.z, seed.z, "z"),
            ] {
                assert!(
                    (got - want).abs() < 1e-6,
                    "the intent seed {axis} must be the captured pixel hit ({want}), got {got}"
                );
            }
        }
        other => panic!("expected the FILLETEDGE body+seed intent, got {other:?}"),
    }
}

/// A click on a different body is refused by name and consumes no capture step,
/// so the armed capture survives and the selected body can still be picked.
#[test]
pub(crate) fn a_click_on_another_body_is_refused_and_the_capture_stays_armed() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0), box_body(BODY_B, 30.0)]);
    top_view(&core);
    inject_fake_modeler(&core);
    // Select A **through a face ref**: the collapse rule must accept it.
    select_body(
        &core,
        BODY_A,
        Some(SubElementId {
            source_key: "face-0".into(),
            topology_revision: Revision(0),
        }),
    );
    start_fillet_edge(&core);

    let error = click_logical(&core, screen_of(&core, p3(35.0, 5.0, 10.0)))
        .expect_err("that is the other body");
    let CadError::InvalidInput(text) = error else {
        panic!("expected an InvalidInput refusal, got {error:?}");
    };
    assert!(
        text.starts_with("filletedge.pick_not_selected_body:"),
        "{text}"
    );
    assert!(
        captured_points(&core).is_empty(),
        "a refused pick consumes no capture step"
    );
    assert_eq!(
        core.controller.borrow().session.draw_kind(),
        Some(DrawToolKind::FilletEdge),
        "the refused pick leaves the capture armed"
    );

    let own = p3(5.0, 5.0, 10.0);
    click_logical(&core, screen_of(&core, own)).expect("the selected body is picked");
    let points = captured_points(&core);
    assert_eq!(points.len(), 1);
    assert!(
        (points[0].x - own.x).abs() < 1e-6
            && (points[0].y - own.y).abs() < 1e-6
            && (points[0].z - own.z).abs() < 1e-6,
        "the seed is the pixel hit point, got {:?}",
        points[0]
    );
}
