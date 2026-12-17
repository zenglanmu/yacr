//! UCS command/session contracts: active plane, named table, history, PLAN and
//! the UCS-aware planar creation path.

use super::*;

fn view_plane(app: &Application) -> WorkPlane {
    app.workspace.viewports[&ViewportId(1)].work_plane
}

fn ucs_command(payload: CommandPayload) -> Command {
    command(CommandId::Extended(ExtendedCommandId::Ucs), payload)
}

#[test]
fn ucs_origin_rotate_save_restore_delete_and_previous_work_without_drawing_writes() {
    let (mut app, mut session) = application_with_document();
    let revision_before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    assert!(view_plane(&app).is_world_xy());
    assert_eq!(session.ucs.current_name(), "World");

    app.execute(
        &mut session,
        ucs_command(CommandPayload::Ucs(UcsCommand::Origin(Point3 {
            x: 10.0,
            y: 20.0,
            z: 0.0,
        }))),
    )
    .expect("UCS ORIGIN is admitted");
    let plane = view_plane(&app);
    assert_eq!(
        plane.origin,
        Point3 {
            x: 10.0,
            y: 20.0,
            z: 0.0
        }
    );
    assert_eq!(session.ucs.current_name(), "*UNNAMED*");

    app.execute(
        &mut session,
        ucs_command(CommandPayload::Ucs(UcsCommand::Rotate {
            axis: WorldAxis::Z,
            degrees: 90.0,
        })),
    )
    .expect("UCS Z 90 is admitted");
    let plane = view_plane(&app);
    assert!(plane.u.x.abs() < 1e-12 && (plane.u.y - 1.0).abs() < 1e-12);
    assert!((plane.v.x + 1.0).abs() < 1e-12 && plane.v.y.abs() < 1e-12);

    app.execute(
        &mut session,
        ucs_command(CommandPayload::Ucs(UcsCommand::Save("Wall".into()))),
    )
    .expect("UCS SAVE saves");
    assert_eq!(session.ucs.current_name(), "Wall");
    assert_eq!(session.ucs.named().len(), 1);

    app.execute(
        &mut session,
        ucs_command(CommandPayload::Ucs(UcsCommand::World)),
    )
    .expect("UCS WORLD restores world");
    assert!(view_plane(&app).is_world_xy());
    assert_eq!(session.ucs.current_name(), "World");

    app.execute(
        &mut session,
        ucs_command(CommandPayload::Ucs(UcsCommand::Previous)),
    )
    .expect("UCS PREVIOUS pops the pre-world plane");
    assert_eq!(session.ucs.current_name(), "Wall");
    assert!(view_plane(&app).u.y > 0.999);

    app.execute(
        &mut session,
        ucs_command(CommandPayload::Ucs(UcsCommand::Restore("WALL".into()))),
    )
    .expect("named restore is case-insensitive");
    assert_eq!(session.ucs.current_name(), "Wall");

    let outcome = app
        .execute(
            &mut session,
            ucs_command(CommandPayload::Ucs(UcsCommand::Delete("wall".into()))),
        )
        .expect("delete is admitted");
    assert!(outcome.diagnostics.iter().any(|d| d.code == "ucs.deleted"));
    assert!(session.ucs.named().is_empty());

    // The recorded history is bounded: popping each step eventually reports
    // the empty-stack diagnostic instead of looping or fabricating a plane.
    let mut saw_empty = false;
    for _ in 0..8 {
        let outcome = app
            .execute(
                &mut session,
                ucs_command(CommandPayload::Ucs(UcsCommand::Previous)),
            )
            .expect("previous is admitted");
        if outcome
            .diagnostics
            .iter()
            .any(|d| d.code == "ucs.previous_empty")
        {
            saw_empty = true;
            break;
        }
    }
    assert!(
        saw_empty,
        "UCS Previous must eventually report an empty stack"
    );

    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        revision_before,
        "UCS commands are session/view state only"
    );
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn ucs_three_point_sets_an_oriented_plane_and_rejects_degenerate_input() {
    let (mut app, mut session) = application_with_document();
    app.execute(
        &mut session,
        ucs_command(CommandPayload::Ucs(UcsCommand::ThreePoint {
            origin: Point3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            },
            x_point: Point3 {
                x: 1.0,
                y: 2.0,
                z: 4.0,
            },
            y_point: Point3 {
                x: 2.0,
                y: 2.0,
                z: 3.0,
            },
        })),
    )
    .expect("valid 3-point UCS");
    let plane = view_plane(&app);
    assert!((plane.u.z - 1.0).abs() < 1e-12);
    assert!((plane.v.x - 1.0).abs() < 1e-12);
    let normal = plane.normal().unwrap();
    assert!((normal.y - 1.0).abs() < 1e-12);

    let before = plane;
    let error = app
        .execute(
            &mut session,
            ucs_command(CommandPayload::Ucs(UcsCommand::ThreePoint {
                origin: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                x_point: Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                y_point: Point3 {
                    x: 2.0,
                    y: 0.0,
                    z: 0.0,
                },
            })),
        )
        .expect_err("a Y point on the X axis is refused");
    assert!(error.to_string().contains("ucs.degenerate"), "{error}");
    assert_eq!(view_plane(&app), before, "a refused UCS changes nothing");
}

#[test]
fn planar_creations_use_the_active_ucs_plane() {
    let (mut app, mut session) = application_with_document();
    // Tilt the UCS 90° about its local X: local X = +X, local Y = +Z,
    // local Z/normal = -Y.
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .work_plane = WorkPlane::world_xy(0.0)
        .rotated_local(WorldAxis::X, std::f64::consts::FRAC_PI_2)
        .unwrap();

    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::CreateRectangle,
                CommandPayload::Points(vec![
                    Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    Point3 {
                        x: 10.0,
                        y: 0.0,
                        z: 5.0,
                    },
                ]),
            ),
        )
        .expect("RECTANG on a tilted UCS succeeds");
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("rectangle row");
    let SemanticGeometry::Polyline { points, .. } = &entity.geometry else {
        panic!("expected a polyline");
    };
    assert_eq!(points.len(), 4);
    for point in points {
        assert!(
            point.y.abs() < 1e-12,
            "rectangle lies on the UCS plane: {point:?}"
        );
    }
    assert!(points.iter().any(|p| (p.z - 5.0).abs() < 1e-12));
    assert!(points.iter().any(|p| (p.x - 10.0).abs() < 1e-12));

    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::CreateCircle,
                CommandPayload::Points(vec![
                    Point3 {
                        x: 1.0,
                        y: 0.0,
                        z: 2.0,
                    },
                    Point3 {
                        x: 4.0,
                        y: 0.0,
                        z: 2.0,
                    },
                ]),
            ),
        )
        .expect("CIRCLE on a tilted UCS succeeds");
    let entity = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("circle row");
    let SemanticGeometry::Circle {
        center,
        normal,
        radius,
    } = entity.geometry
    else {
        panic!("expected a circle");
    };
    assert!((center.x - 1.0).abs() < 1e-9);
    assert!(center.y.abs() < 1e-9);
    assert!((center.z - 2.0).abs() < 1e-9);
    assert!((radius - 3.0).abs() < 1e-9);
    assert!(
        (normal.y + 1.0).abs() < 1e-9,
        "normal follows the UCS: {normal:?}"
    );
}

#[test]
fn plan_current_on_a_tilted_ucs_aligns_the_camera_and_reports_the_perspective_fallback() {
    let (mut app, mut session) = application_with_document();
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .work_plane = WorkPlane::world_xy(0.0)
        .rotated_local(WorldAxis::X, std::f64::consts::FRAC_PI_2)
        .unwrap();
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::PlanView,
                CommandPayload::Plan(PlanCommand::Current),
            ),
        )
        .expect("PLAN CURRENT on a tilted UCS");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|d| d.code == "plan.perspective_fallback"));
    let viewport = &app.workspace.viewports[&ViewportId(1)];
    assert_eq!(viewport.view_mode.kind(), ProjectionKind::ThreeD);
    assert!((viewport.camera.up.z - 1.0).abs() < 1e-9);
    assert!(matches!(
        viewport.camera.projection,
        Projection::Perspective { .. }
    ));

    app.execute(
        &mut session,
        command(
            CommandId::PlanView,
            CommandPayload::Plan(PlanCommand::World),
        ),
    )
    .expect("PLAN WORLD returns to world XY");
    let viewport = &app.workspace.viewports[&ViewportId(1)];
    assert_eq!(viewport.view_mode.kind(), ProjectionKind::TwoD);
    assert!(viewport.camera.projection.is_orthographic());
}

#[test]
fn ucsicon_on_off_and_toggle_drive_the_session_flag() {
    let (mut app, mut session) = application_with_document();
    for (payload, expected) in [
        (CommandPayload::UcsIcon(UcsIconCommand::On), true),
        (CommandPayload::UcsIcon(UcsIconCommand::Off), false),
        (CommandPayload::UcsIcon(UcsIconCommand::Toggle), true),
        (CommandPayload::None, false),
    ] {
        app.execute(
            &mut session,
            command(CommandId::Extended(ExtendedCommandId::UcsIcon), payload),
        )
        .expect("UCSICON form is admitted");
        assert_eq!(session.drafting_extras.ucsicon(), expected);
    }
}
