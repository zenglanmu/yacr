//! SLICE cutting-plane options at the host intent→command boundary: the
//! non-default `DrawIntent::SlicePlane` canonicalises into the same
//! `CommandPayload::Points([p1, p2, p3])` the default three-point intent
//! travels as, and `View` resolves the live viewport camera's forward
//! direction. No command or kernel path is added or changed.

use super::*;
use crate::{CommandId, CommandPayload, DrawIntent, ExtendedCommandId, SlicePlane};

fn pt(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn close(a: Point3, b: Point3) -> bool {
    (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9 && (a.z - b.z).abs() < 1e-9
}

fn payload_points(command: Command) -> Vec<Point3> {
    assert_eq!(
        command.id,
        CommandId::Extended(ExtendedCommandId::Slice),
        "every SLICE option stays the existing SLICE command"
    );
    match command.payload {
        CommandPayload::Points(points) => points,
        _ => panic!("a SLICE option must canonicalise to the three-point Points payload"),
    }
}

fn normal(points: &[Point3]) -> Point3 {
    assert_eq!(points.len(), 3);
    let u = pt(
        points[1].x - points[0].x,
        points[1].y - points[0].y,
        points[1].z - points[0].z,
    );
    let v = pt(
        points[2].x - points[0].x,
        points[2].y - points[0].y,
        points[2].z - points[0].z,
    );
    let n = pt(
        u.y * v.z - u.z * v.y,
        u.z * v.x - u.x * v.z,
        u.x * v.y - u.y * v.x,
    );
    let length = n.x.hypot(n.y).hypot(n.z);
    assert!(length > 1e-12, "canonical SLICE points must define a plane");
    pt(n.x / length, n.y / length, n.z / length)
}

#[test]
fn slice_option_intents_canonicalise_to_the_existing_three_point_payload() {
    let controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let cases: [(SlicePlane, Vec<Point3>, Point3); 4] = [
        (SlicePlane::Xy, vec![pt(0.0, 0.0, 5.0)], pt(0.0, 0.0, 1.0)),
        (SlicePlane::Yz, vec![pt(5.0, 0.0, 0.0)], pt(1.0, 0.0, 0.0)),
        (SlicePlane::Zx, vec![pt(0.0, 5.0, 0.0)], pt(0.0, 1.0, 0.0)),
        (
            SlicePlane::ZAxis,
            vec![pt(0.0, 0.0, 5.0), pt(1.0, 0.0, 5.0)],
            pt(1.0, 0.0, 0.0),
        ),
    ];
    for (plane, captured, expected_normal) in cases {
        let command = controller
            .command_for_draw_intent(
                DrawIntent::SlicePlane {
                    plane,
                    points: captured.clone(),
                },
                &[],
            )
            .unwrap_or_else(|error| panic!("{plane:?}: {error}"));
        let points = payload_points(command);
        assert!(
            close(points[0], captured[0]),
            "{plane:?}: plane origin kept"
        );
        assert!(close(normal(&points), expected_normal), "{plane:?}");
    }

    // The default three-point intent still travels exactly as clicked.
    let (a, b, c) = (pt(0.0, 0.0, 5.0), pt(1.0, 0.0, 5.0), pt(0.0, 1.0, 5.0));
    let legacy = controller
        .command_for_draw_intent(
            DrawIntent::Slice {
                first: a,
                second: b,
                third: c,
            },
            &[],
        )
        .unwrap();
    assert_eq!(payload_points(legacy), vec![a, b, c]);
}

#[test]
fn slice_view_option_uses_the_current_viewport_view_plane() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    {
        let viewport = controller
            .application
            .workspace
            .viewports
            .get_mut(&controller.viewport_id)
            .expect("demo viewport exists");
        // Looking straight down: forward = target - eye = (0, 0, -1).
        viewport.camera.eye = pt(0.0, 0.0, 10.0);
        viewport.camera.target = pt(0.0, 0.0, 0.0);
        viewport.camera.up = pt(0.0, 1.0, 0.0);
    }
    let plane_point = pt(1.0, 2.0, 3.0);
    let command = controller
        .command_for_draw_intent(
            DrawIntent::SlicePlane {
                plane: SlicePlane::View,
                points: vec![plane_point],
            },
            &[],
        )
        .expect("View resolves the current camera forward");
    let points = payload_points(command);
    assert!(close(points[0], plane_point));
    assert!(close(normal(&points), pt(0.0, 0.0, -1.0)));

    // A side view: forward = (1, 0, 0).
    {
        let viewport = controller
            .application
            .workspace
            .viewports
            .get_mut(&controller.viewport_id)
            .expect("demo viewport exists");
        viewport.camera.eye = pt(-10.0, 0.0, 0.0);
        viewport.camera.target = pt(0.0, 0.0, 0.0);
        viewport.camera.up = pt(0.0, 0.0, 1.0);
    }
    let command = controller
        .command_for_draw_intent(
            DrawIntent::SlicePlane {
                plane: SlicePlane::View,
                points: vec![plane_point],
            },
            &[],
        )
        .expect("View follows the camera");
    let points = payload_points(command);
    assert!(close(normal(&points), pt(1.0, 0.0, 0.0)));
}

#[test]
fn slice_option_degenerate_planes_refuse_before_a_command_exists() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();

    // Zaxis with coincident base/axis points.
    let error = match controller.command_for_draw_intent(
        DrawIntent::SlicePlane {
            plane: SlicePlane::ZAxis,
            points: vec![pt(1.0, 2.0, 3.0), pt(1.0, 2.0, 3.0)],
        },
        &[],
    ) {
        Ok(_) => panic!("coincident Zaxis points must be refused"),
        Err(error) => error,
    };
    assert!(
        error.to_string().contains("slice.plane_degenerate"),
        "{error}"
    );

    // A degenerate camera (eye == target) cannot define the view plane.
    {
        let viewport = controller
            .application
            .workspace
            .viewports
            .get_mut(&controller.viewport_id)
            .expect("demo viewport exists");
        viewport.camera.target = viewport.camera.eye;
    }
    let error = match controller.command_for_draw_intent(
        DrawIntent::SlicePlane {
            plane: SlicePlane::View,
            points: vec![pt(0.0, 0.0, 0.0)],
        },
        &[],
    ) {
        Ok(_) => panic!("a degenerate camera must not define the view plane"),
        Err(error) => error,
    };
    assert!(
        error.to_string().contains("slice.view_unavailable"),
        "{error}"
    );
}
