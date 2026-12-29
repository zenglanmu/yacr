#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn screen_center_maps_to_camera_target_and_corners_are_symmetric() {
    let mut viewport = Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]);
    viewport.camera.target = Point3 {
        x: 100.0,
        y: 50.0,
        z: 0.0,
    };
    viewport.camera.projection = Projection::Orthographic { scale: 2.0 };

    let center = viewport.screen_to_world([400.0, 300.0], [800.0, 600.0]);
    assert_eq!(
        center,
        Some(Point3 {
            x: 100.0,
            y: 50.0,
            z: 0.0
        })
    );

    // Top-left is left of and above the centre; world y flips relative to
    // the downward-growing screen y.
    let top_left = viewport
        .screen_to_world([0.0, 0.0], [800.0, 600.0])
        .unwrap();
    assert!((top_left.x - (100.0 - 400.0 * 2.0)).abs() < 1e-9);
    assert!((top_left.y - (50.0 + 300.0 * 2.0)).abs() < 1e-9);
}
#[test]
pub(crate) fn screen_to_world_rejects_degenerate_input() {
    let viewport = Viewport::new(ViewportId(1), DocumentId(1), [800.0, 600.0]);
    assert!(viewport
        .screen_to_world([f64::NAN, 0.0], [800.0, 600.0])
        .is_none());
    assert!(viewport.screen_to_world([0.0, 0.0], [0.0, 600.0]).is_none());
    assert!(viewport
        .screen_to_world([0.0, 0.0], [800.0, -1.0])
        .is_none());
}
#[test]
pub(crate) fn switch_2d3d_and_orbit_are_real_transitions() {
    let (mut app, mut session) = application_with_document();
    // Start in 2D orthographic.
    let before = app.workspace.viewports[&ViewportId(1)].camera;
    assert!(before.projection.is_orthographic());

    // Switch to 3D: perspective, still 3D mode.
    app.execute(
        &mut session,
        command(CommandId::Switch2d3d, CommandPayload::None),
    )
    .unwrap();
    let vp = &app.workspace.viewports[&ViewportId(1)];
    assert!(!vp.camera.projection.is_orthographic());
    assert_eq!(vp.view_mode.kind(), ProjectionKind::ThreeD);

    // Orbit in 3D succeeds and preserves the eye-target distance.
    let d = app.workspace.viewports[&ViewportId(1)].camera.distance();
    app.execute(
        &mut session,
        command(
            CommandId::Orbit,
            CommandPayload::Orbit {
                yaw: 0.3,
                pitch: 0.2,
                pole: crate::OrbitPoleMode::Clamp,
            },
        ),
    )
    .unwrap();
    let after_orbit = app.workspace.viewports[&ViewportId(1)].camera.distance();
    assert!((after_orbit - d).abs() < 1e-9);

    // Switch back restores the exact 2D camera.
    app.execute(
        &mut session,
        command(CommandId::Switch2d3d, CommandPayload::None),
    )
    .unwrap();
    let vp = &app.workspace.viewports[&ViewportId(1)];
    assert_eq!(vp.camera, before);
    assert_eq!(vp.view_mode.kind(), ProjectionKind::TwoD);
}
#[test]
pub(crate) fn orbit_outside_3d_is_rejected_without_changing_the_camera() {
    let (mut app, mut session) = application_with_document();
    let before = app.workspace.viewports[&ViewportId(1)].camera;
    let result = app.execute(
        &mut session,
        command(
            CommandId::Orbit,
            CommandPayload::Orbit {
                yaw: 0.1,
                pitch: 0.1,
                pole: crate::OrbitPoleMode::Clamp,
            },
        ),
    );
    assert!(matches!(result, Err(CadError::InvalidInput(_))));
    assert_eq!(app.workspace.viewports[&ViewportId(1)].camera, before);
}
#[test]
pub(crate) fn orbit_without_payload_is_rejected() {
    let (mut app, mut session) = application_with_document();
    assert!(matches!(
        app.execute(
            &mut session,
            command(CommandId::Orbit, CommandPayload::None)
        ),
        Err(CadError::InvalidInput(_))
    ));
}
#[test]
pub(crate) fn standard_view_is_a_real_projection_and_plan_returns_to_2d() {
    let (mut app, mut session) = application_with_document();
    let saved_2d = app.workspace.viewports[&ViewportId(1)].camera;
    app.execute(
        &mut session,
        command(
            CommandId::StandardView,
            CommandPayload::StandardView(StandardView::Front),
        ),
    )
    .unwrap();
    let vp = &app.workspace.viewports[&ViewportId(1)];
    assert_eq!(vp.view_mode.kind(), ProjectionKind::ThreeD);
    assert!(
        matches!(vp.camera.projection, Projection::Perspective { .. }),
        "a non-plan standard view is a perspective 3D observation"
    );
    // The eye sits on the standard direction and at a finite, positive distance:
    // entering 3D from the plan derives it from the bounds, never from the plan
    // camera's fixed 1000-unit eye height.
    let distance = vp.camera.distance();
    assert!(distance.is_finite() && distance > 0.0, "{distance}");
    let offset = StandardView::Front.eye_offset();
    for (axis, expected) in [
        (vp.camera.eye.x - vp.camera.target.x, offset.x),
        (vp.camera.eye.y - vp.camera.target.y, offset.y),
        (vp.camera.eye.z - vp.camera.target.z, offset.z),
    ] {
        assert!((axis / distance - expected).abs() < 1e-9);
    }
    let basis = vp.camera.view_basis().unwrap();
    assert!(basis.is_orthonormal(1e-9));

    // Top (plan) returns to 2D orthographic with the saved 2D camera.
    app.execute(
        &mut session,
        command(
            CommandId::StandardView,
            CommandPayload::StandardView(StandardView::Top),
        ),
    )
    .unwrap();
    let vp = &app.workspace.viewports[&ViewportId(1)];
    assert_eq!(vp.view_mode.kind(), ProjectionKind::TwoD);
    assert!(vp.camera.projection.is_orthographic());
    assert_eq!(
        vp.camera, saved_2d,
        "the plan view restores the 2D camera saved when 3D was entered"
    );
}
#[test]
pub(crate) fn zoom_at_anchors_the_cursor_in_2d() {
    let (mut app, mut session) = application_with_document();
    let cursor = [200.0, 150.0];
    let size = [800.0, 600.0];
    let world_before = app.workspace.viewports[&ViewportId(1)]
        .camera
        .screen_to_plan_world(cursor, size)
        .unwrap();
    app.execute(
        &mut session,
        command(
            CommandId::Zoom,
            CommandPayload::ZoomAt {
                factor: 2.0,
                cursor,
            },
        ),
    )
    .unwrap();
    let world_after = app.workspace.viewports[&ViewportId(1)]
        .camera
        .screen_to_plan_world(cursor, size)
        .unwrap();
    assert!((world_before.x - world_after.x).abs() < 1e-9);
    assert!((world_before.y - world_after.y).abs() < 1e-9);
    // The scale actually changed.
    assert!(app.workspace.viewports[&ViewportId(1)].world_per_px() < 1.0);
}
#[test]
pub(crate) fn work_plane_is_right_handed_and_orthonormal() {
    let plane = cam_xy_work_plane(0.0);
    assert!((cad_app_len(plane.u) - 1.0).abs() < 1e-12);
    assert!((cad_app_len(plane.v) - 1.0).abs() < 1e-12);
    assert!(cad_app_dot(plane.u, plane.v).abs() < 1e-12);
    let n = camera::cross(plane.u, plane.v);
    assert!(n.z > 0.0, "normal points +Z in the plan view");
}

// --- 3D entry framing -------------------------------------------------------
/// Replace the open document's drawing with one polyline spanning `min..max`,
/// so the document has a known 3D extent to frame.
pub(crate) fn set_document_extent(app: &mut Application, min: Point3, max: Point3) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(cad_db::DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(1),
            type_key: "AcDbPolyline".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Polyline {
            points: vec![min, max],
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        draw_order: 0,
    })
    .unwrap();
    let drawing = b.finish().unwrap();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
}
pub(crate) fn fov_of(camera: &Camera) -> f64 {
    match camera.projection {
        Projection::Perspective {
            vertical_fov_radians,
        } => vertical_fov_radians,
        Projection::Orthographic { .. } => panic!("expected a perspective camera"),
    }
}
#[test]
pub(crate) fn switch_2d3d_frames_the_document_beyond_the_near_plane() {
    let (mut app, mut session) = application_with_document();
    // A cube spanning [-1, 1]^3, the shape the live defect clipped away.
    let min = Point3 {
        x: -1.0,
        y: -1.0,
        z: -1.0,
    };
    let max = Point3 {
        x: 1.0,
        y: 1.0,
        z: 1.0,
    };
    set_document_extent(&mut app, min, max);
    // Reproduce the measured 2D state: the plan eye sits one unit above the
    // target. `FitDrawing` preserves `eye.z`, so the fit keeps that offset.
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .camera
        .eye
        .z = 1.0;
    app.execute(
        &mut session,
        command(CommandId::FitDrawing, CommandPayload::None),
    )
    .unwrap();
    // The plan camera keeps its one-unit eye offset; entering 3D used to inherit
    // exactly that distance, putting the eye on the cube's top face.
    let plan = app.workspace.viewports[&ViewportId(1)].camera;
    assert!(plan.projection.is_orthographic());
    assert!((plan.distance() - 1.0).abs() < 1e-12);

    app.execute(
        &mut session,
        command(CommandId::Switch2d3d, CommandPayload::None),
    )
    .unwrap();
    let vp = &app.workspace.viewports[&ViewportId(1)];
    let camera = vp.camera;
    assert_eq!(vp.view_mode.kind(), ProjectionKind::ThreeD);

    // Target is the bounds centre, z included.
    assert!((camera.target.x - 0.0).abs() < 1e-12);
    assert!((camera.target.y - 0.0).abs() < 1e-12);
    assert!((camera.target.z - 0.0).abs() < 1e-12);

    // The eye is outside the model bounds (above the top face), not on it.
    assert!(camera.eye.z > max.z);

    // Leaving the plan tilts to the standard isometric observation instead of
    // keeping the plan's straight-down direction. A preserved top-down view
    // makes every vertical edge project to zero length and a real 3D model look
    // exactly like its flat plan (the user-visible "3D switch still shows 2D"
    // defect); the isometric offset is the same one `StandardView::Isometric`
    // uses.
    let distance = camera.distance();
    let offset_x = camera.eye.x - camera.target.x;
    let offset_y = camera.eye.y - camera.target.y;
    let offset_z = camera.eye.z - camera.target.z;
    let k = 1.0 / 3.0f64.sqrt() * distance;
    assert!((offset_x - k).abs() < 1e-9);
    assert!((offset_y + k).abs() < 1e-9);
    assert!((offset_z - k).abs() < 1e-9);
    assert!(offset_x.abs() > 1e-9, "the 3D view is not top-down");
    assert_eq!(
        vp.view_mode.saved_2d_camera(),
        plan,
        "saved plan camera stays bit-for-bit"
    );

    // The whole diagonal fits in the visible height at the target, with margin.
    let fov = fov_of(&camera);
    let radius = 0.5 * (12.0f64).sqrt(); // half the cube's diagonal
    let extent = 2.0 * radius;
    let visible_height = 2.0 * distance * (fov * 0.5).tan();
    assert!(
        visible_height >= extent,
        "visible height {visible_height} must cover the extent {extent}"
    );

    // Near/far planes bracket the whole model: nothing is clipped.
    let params = camera.camera3d_params().unwrap();
    assert!(params.near < distance - radius);
    assert!(params.far > distance + radius);
    assert!(params.near > 0.0);
}
#[test]
pub(crate) fn switch_projection_frames_the_document_on_the_way_into_3d() {
    let (mut app, mut session) = application_with_document();
    let min = Point3 {
        x: -2.0,
        y: -1.0,
        z: -3.0,
    };
    let max = Point3 {
        x: 2.0,
        y: 1.0,
        z: 3.0,
    };
    set_document_extent(&mut app, min, max);
    app.workspace
        .viewports
        .get_mut(&ViewportId(1))
        .unwrap()
        .camera
        .eye
        .z = 1.0;
    app.execute(
        &mut session,
        command(CommandId::FitDrawing, CommandPayload::None),
    )
    .unwrap();

    app.execute(
        &mut session,
        command(CommandId::SwitchProjection, CommandPayload::None),
    )
    .unwrap();
    let vp = &app.workspace.viewports[&ViewportId(1)];
    assert_eq!(vp.view_mode.kind(), ProjectionKind::ThreeD);
    let camera = vp.camera;
    // Target is the bounds centre including z; the eye is outside the box.
    assert!((camera.target.z - 0.0).abs() < 1e-12);
    let distance = camera.distance();
    let radius = 0.5 * (16.0f64 + 4.0 + 36.0).sqrt();
    assert!(camera.eye.z > max.z);
    // Leaving the plan tilts to the isometric direction (not top-down), while
    // the saved 2D camera is still restored exactly on the way back.
    assert!((camera.eye.x - camera.target.x).abs() > 1e-9);
    assert!((camera.eye.y - camera.target.y).abs() > 1e-9);
    assert!(distance > radius);
    let visible_height = 2.0 * distance * (fov_of(&camera) * 0.5).tan();
    assert!(visible_height >= 2.0 * radius);
    assert!(camera.camera3d_params().unwrap().near < distance - radius);

    // Returning to 2D restores the snapshot exactly.
    let saved = vp.view_mode.saved_2d_camera();
    app.execute(
        &mut session,
        command(CommandId::SwitchProjection, CommandPayload::None),
    )
    .unwrap();
    assert_eq!(app.workspace.viewports[&ViewportId(1)].camera, saved);
}

/// Switching the projection of an **existing 3D observation** keeps its view
/// direction: only a leave-the-plan switch tilts to the isometric observation.
#[test]
pub(crate) fn switch_projection_from_a_3d_orthographic_observation_keeps_the_direction() {
    let (mut app, mut session) = application_with_document();
    let min = Point3 {
        x: -2.0,
        y: -1.0,
        z: -3.0,
    };
    let max = Point3 {
        x: 2.0,
        y: 1.0,
        z: 3.0,
    };
    set_document_extent(&mut app, min, max);
    // A saved 3D observation whose camera is an oblique orthographic view.
    let saved_2d = Camera::top_view_2d();
    let direction = Point3 {
        x: 3.0,
        y: -2.0,
        z: 4.0,
    };
    let base = app.workspace.viewports[&ViewportId(1)].camera;
    let eye = Point3 {
        x: base.target.x + direction.x,
        y: base.target.y + direction.y,
        z: base.target.z + direction.z,
    };
    let oblique = Camera {
        eye,
        target: base.target,
        up: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        projection: Projection::orthographic(1.0).unwrap(),
    };
    {
        let viewport = app.workspace.viewports.get_mut(&ViewportId(1)).unwrap();
        viewport.camera = oblique;
        viewport.view_mode = crate::ViewMode2d3d::ThreeD { saved_2d };
    }

    app.execute(
        &mut session,
        command(CommandId::SwitchProjection, CommandPayload::None),
    )
    .unwrap();
    let vp = &app.workspace.viewports[&ViewportId(1)];
    assert_eq!(vp.view_mode.kind(), ProjectionKind::ThreeD);
    assert!(!vp.camera.projection.is_orthographic());
    assert_eq!(vp.view_mode.saved_2d_camera(), saved_2d);
    // Same eye-target direction: the existing 3D observation was not re-tilted.
    let before = Point3 {
        x: oblique.eye.x - oblique.target.x,
        y: oblique.eye.y - oblique.target.y,
        z: oblique.eye.z - oblique.target.z,
    };
    let after = Point3 {
        x: vp.camera.eye.x - vp.camera.target.x,
        y: vp.camera.eye.y - vp.camera.target.y,
        z: vp.camera.eye.z - vp.camera.target.z,
    };
    let before_len = (before.x * before.x + before.y * before.y + before.z * before.z).sqrt();
    let after_len = (after.x * after.x + after.y * after.y + after.z * after.z).sqrt();
    assert!((before.x / before_len - after.x / after_len).abs() < 1e-9);
    assert!((before.y / before_len - after.y / after_len).abs() < 1e-9);
    assert!((before.z / before_len - after.z / after_len).abs() < 1e-9);
}
