#![allow(unused_imports, unused_macros)]
//! 3DALIGN interactive capture and host wiring contracts (Round 62).
//!
//! The capture is six free picks in ALIGN's interleaved source/destination
//! order; the host regroups them into the three-sources-then-three-destinations
//! `Points` payload on the extended `ThreeDAlign` command. The 3D points are
//! real Point3 values (captured from the current drawing plane in the GUI, or
//! handed over by an API caller), so the transform is a full 3D proper motion.

use super::*;

fn p3(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

#[test]
pub(crate) fn align3d_capture_takes_six_picks_and_builds_the_grouped_points_payload() {
    let mut controller = fixture();
    controller
        .set_selection(vec![reference(&controller, 201)])
        .unwrap();
    let revision_before = controller.drawing().unwrap().revision();
    let undo_before = undo_depth(&controller);
    controller.begin_draw_tool(DrawToolKind::Align3D).unwrap();
    assert_eq!(
        controller
            .session
            .draw_preview()
            .unwrap()
            .remaining_points(),
        Some(6),
        "3DALIGN captures three source/destination point pairs"
    );

    // The pairs are a proper 90°-about-X ∘ 90°-about-Z rotation plus the
    // translation (10,20,30): (x, y, z) -> (10 - y, 20 - z, 30 + x).
    controller.capture_tool_point(p3(0.0, 0.0, 0.0)).unwrap();
    controller.capture_tool_point(p3(10.0, 20.0, 30.0)).unwrap();
    assert!(
        !controller.session.draw_preview().unwrap().can_confirm(),
        "two picks are not a complete 3D alignment"
    );
    for point in [
        p3(1.0, 0.0, 0.0),
        p3(10.0, 20.0, 31.0),
        p3(0.0, 1.0, 0.0),
        p3(9.0, 20.0, 30.0),
    ] {
        controller.capture_tool_point(point).unwrap();
    }
    assert!(controller.session.draw_preview().unwrap().can_confirm());
    let error = controller
        .capture_tool_point(p3(99.0, 99.0, 99.0))
        .expect_err("a seventh point is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");

    let intent = controller.session.draw_intent().unwrap();
    assert_eq!(
        intent,
        DrawIntent::Align3D {
            sources: [p3(0.0, 0.0, 0.0), p3(1.0, 0.0, 0.0), p3(0.0, 1.0, 0.0)],
            dests: [
                p3(10.0, 20.0, 30.0),
                p3(10.0, 20.0, 31.0),
                p3(9.0, 20.0, 30.0)
            ],
        }
    );
    let selection = controller
        .session
        .draw_selection_snapshot()
        .unwrap()
        .to_vec();
    let command = controller
        .command_for_draw_intent(intent, &selection)
        .unwrap();
    assert_eq!(
        command.id,
        crate::CommandId::Extended(crate::ExtendedCommandId::ThreeDAlign)
    );
    match command.payload {
        CommandPayload::Points(points) => assert_eq!(
            points,
            vec![
                p3(0.0, 0.0, 0.0),
                p3(1.0, 0.0, 0.0),
                p3(0.0, 1.0, 0.0),
                p3(10.0, 20.0, 30.0),
                p3(10.0, 20.0, 31.0),
                p3(9.0, 20.0, 30.0),
            ],
            "the six-point payload groups the three sources then the three destinations"
        ),
        _ => panic!("3DALIGN uses the typed Points payload"),
    }

    let outcome = controller.confirm_draw().unwrap();
    assert_eq!(outcome.objects.len(), 0, "3DALIGN transforms in place");
    assert_eq!(
        controller.drawing().unwrap().revision(),
        Revision(revision_before.0 + 1),
        "exactly one database transaction"
    );
    assert_eq!(undo_depth(&controller), undo_before + 1, "one undo step");
    let (start, end) = match &controller
        .drawing()
        .unwrap()
        .entity(EntityId(201))
        .unwrap()
        .geometry
    {
        SemanticGeometry::Line { start, end } => (*start, *end),
        other => panic!("expected a LINE, got {other:?}"),
    };
    assert!(
        (start.x - 10.0).abs() < 1e-9
            && (start.y - 20.0).abs() < 1e-9
            && (start.z - 30.0).abs() < 1e-9,
        "{start:?}"
    );
    assert!(
        (end.x - 10.0).abs() < 1e-9 && (end.y - 20.0).abs() < 1e-9 && (end.z - 31.0).abs() < 1e-9,
        "{end:?}"
    );
}

#[test]
pub(crate) fn align3d_is_work_only_and_refused_in_viewer() {
    let mut controller = fixture();
    controller.set_mode(AppMode::Viewer).unwrap();
    let error = controller
        .begin_draw_tool(DrawToolKind::Align3D)
        .expect_err("3DALIGN is Work-only");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
}
