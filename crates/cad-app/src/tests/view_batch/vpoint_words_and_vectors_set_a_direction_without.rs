#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn vpoint_words_and_vectors_set_a_direction_without_touching_the_model() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    let before = revision(&app);
    let model_camera = viewport(&app, 1).camera;

    // TOP is the 2D plan: no 3D camera.
    let outcome = app
        .execute(
            &mut session,
            command(
                CommandId::VPoint,
                CommandPayload::VPoint(VPointInput::Standard(StandardView::Top)),
            ),
        )
        .unwrap();
    assert_eq!(codes(&outcome), ["vpoint.standard"]);
    assert_eq!(viewport(&app, 1).view_mode.kind(), ProjectionKind::TwoD);
    assert_eq!(viewport(&app, 1).camera, model_camera);

    // FRONT enters the standard 3D observation.
    app.execute(
        &mut session,
        command(
            CommandId::VPoint,
            CommandPayload::VPoint(VPointInput::Standard(StandardView::Front)),
        ),
    )
    .unwrap();
    assert_eq!(viewport(&app, 1).view_mode.kind(), ProjectionKind::ThreeD);
    let direction = camera::normalize3(camera::sub(
        viewport(&app, 1).camera.eye,
        viewport(&app, 1).camera.target,
    ))
    .unwrap();
    assert!((direction.y + 1.0).abs() < 1e-9, "FRONT looks from -Y");

    // A vector is an explicit 3D direction.
    app.execute(
        &mut session,
        command(
            CommandId::VPoint,
            CommandPayload::VPoint(VPointInput::Vector(Point3 {
                x: 1.0,
                y: 1.0,
                z: 1.0,
            })),
        ),
    )
    .unwrap();
    assert_eq!(viewport(&app, 1).view_mode.kind(), ProjectionKind::ThreeD);
    let direction = camera::normalize3(camera::sub(
        viewport(&app, 1).camera.eye,
        viewport(&app, 1).camera.target,
    ))
    .unwrap();
    let k = 1.0 / 3.0f64.sqrt();
    assert!((direction.x - k).abs() < 1e-9);
    assert!((direction.y - k).abs() < 1e-9);
    assert!((direction.z - k).abs() < 1e-9);
    assert_view_only(&app, before);

    // Zero and non-finite vectors are refused by name before any change.
    let camera_before = viewport(&app, 1).camera;
    let history_before = viewport(&app, 1).zoom_history_len();
    for bad in [
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: f64::NAN,
            y: 1.0,
            z: 0.0,
        },
    ] {
        let error = app
            .execute(
                &mut session,
                command(
                    CommandId::VPoint,
                    CommandPayload::VPoint(VPointInput::Vector(bad)),
                ),
            )
            .unwrap_err();
        assert!(format!("{error:?}").contains("vpoint.invalid_vector"));
    }
    assert_eq!(viewport(&app, 1).camera, camera_before);
    assert_eq!(viewport(&app, 1).zoom_history_len(), history_before);
    assert_view_only(&app, before);
}
#[test]
pub(crate) fn newview_window_stores_a_framed_view_without_moving_the_camera() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    let before = revision(&app);
    let camera = viewport(&app, 1).camera;

    let outcome = run_view(
        &mut app,
        &mut session,
        ViewCommand::Window {
            name: "Window View".into(),
            first: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            second: Point3 {
                x: 400.0,
                y: 300.0,
                z: 0.0,
            },
        },
    );
    assert_eq!(codes(&outcome), ["view.saved_window"]);
    assert_eq!(
        viewport(&app, 1).camera,
        camera,
        "NEWVIEW defines a view; it does not move the display"
    );
    assert_eq!(revision(&app).0, before.0 + 1, "one table revision");
    assert!(app.can_undo(&DocumentId(1)));

    let stored = app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("window view")
        .expect("the window view is stored");
    assert_eq!(stored.camera.target.x, 200.0);
    assert_eq!(stored.camera.target.y, 150.0);
    match stored.camera.projection {
        cad_domain::ViewProjection::Orthographic { scale } => {
            assert!((scale - 0.5).abs() < 1e-12, "scale {scale} != 0.5");
        }
        other => panic!("a plan window is orthographic, got {other:?}"),
    }
    assert!(!stored.is_3d);

    // The stored view restores like any other named view.
    let saved_camera = camera;
    zoom_by(&mut app, &mut session, 2.0);
    assert_ne!(viewport(&app, 1).camera, saved_camera);
    let outcome = view_go(&mut app, &mut session, "Window View");
    assert_eq!(codes(&outcome), ["view.restored"]);
    let restored = viewport(&app, 1).camera;
    assert_eq!(restored.target.x, 200.0);
    assert_eq!(restored.target.y, 150.0);
}
#[test]
pub(crate) fn newview_window_refuses_3d_and_degenerate_rectangles_without_writing() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    run_view(&mut app, &mut session, ViewCommand::Save("Anchor".into()));
    let before = revision(&app);

    let error = app
        .execute(
            &mut session,
            command(
                CommandId::View,
                CommandPayload::View(ViewCommand::Window {
                    name: "Degenerate".into(),
                    first: Point3 {
                        x: 1.0,
                        y: 1.0,
                        z: 0.0,
                    },
                    second: Point3 {
                        x: 1.0,
                        y: 1.0,
                        z: 0.0,
                    },
                }),
            ),
        )
        .unwrap_err();
    assert!(format!("{error:?}").contains("newview.window.degenerate_rect"));
    assert_eq!(revision(&app), before);
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("Degenerate")
        .is_none());

    // Enter the 3D observation; a window is a plan-only construct.
    app.execute(
        &mut session,
        command(
            CommandId::VPoint,
            CommandPayload::VPoint(VPointInput::Standard(StandardView::Front)),
        ),
    )
    .unwrap();
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::View,
                CommandPayload::View(ViewCommand::Window {
                    name: "ThreeD".into(),
                    first: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    second: Point3 {
                        x: 100.0,
                        y: 100.0,
                        z: 0.0,
                    },
                }),
            ),
        )
        .unwrap_err();
    assert!(format!("{error:?}").contains("newview.window.requires_2d"));
    assert_eq!(revision(&app), before);
}
#[test]
pub(crate) fn view_save_and_delete_are_work_only_while_restore_and_list_stay_viewer_legal() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    run_view(&mut app, &mut session, ViewCommand::Save("A".into()));
    let before = revision(&app);
    let camera = viewport(&app, 1).camera;

    session.switch_mode(AppMode::Viewer).unwrap();
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::View,
                CommandPayload::View(ViewCommand::Save("B".into())),
            ),
        )
        .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied));
    assert_eq!(revision(&app), before, "a refused save writes nothing");
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("B")
        .is_none());

    let error = app
        .execute(
            &mut session,
            command(
                CommandId::View,
                CommandPayload::View(ViewCommand::Window {
                    name: "W".into(),
                    first: Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: 0.0,
                    },
                    second: Point3 {
                        x: 10.0,
                        y: 10.0,
                        z: 0.0,
                    },
                }),
            ),
        )
        .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied));
    assert_eq!(revision(&app), before);

    let outcome = run_view(&mut app, &mut session, ViewCommand::List);
    assert_eq!(codes(&outcome), ["view.list"]);
    let outcome = run_view(&mut app, &mut session, ViewCommand::Restore("A".into()));
    assert_eq!(codes(&outcome), ["view.restored"]);
    assert_eq!(viewport(&app, 1).camera, camera);

    let error = app
        .execute(
            &mut session,
            command(
                CommandId::View,
                CommandPayload::View(ViewCommand::Delete("A".into())),
            ),
        )
        .unwrap_err();
    assert!(matches!(error, CadError::PermissionDenied));
    assert!(app.workspace.documents[&DocumentId(1)]
        .drawing
        .named_views()
        .resolve("A")
        .is_some());
}
#[test]
pub(crate) fn view_commands_refuse_a_caller_payload_where_none_is_allowed() {
    let (mut app, mut session) = app_with_extent_and_second_viewport();
    for id in [
        CommandId::Redraw,
        CommandId::RedrawAll,
        CommandId::Regen,
        CommandId::RegenAll,
        CommandId::ViewBack,
        CommandId::ViewForward,
    ] {
        let error = app
            .execute(
                &mut session,
                command(id, CommandPayload::Points(Vec::new())),
            )
            .unwrap_err();
        assert!(format!("{error:?}").contains("needs no payload"), "{id:?}");
    }
}
