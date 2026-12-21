//! The status `view` / `theme` / `navigation` projections.
//!
//! `view` is host truth from the authoritative viewport camera: a 2D plan view
//! reports its real orthographic basis, a 3D orbit view its perspective basis, and
//! a session with no document reports `null` — never a fabricated orientation.

use super::super::super::*;
use super::super::test_support::*;

fn viewport_camera(session: &CadSession) -> (cad_app::Camera, cad_app::ProjectionKind) {
    let controller = session.core.controller.borrow();
    let viewport = &controller.application.workspace.viewports[&controller.viewport_id];
    (viewport.camera, viewport.view_mode.kind())
}

#[test]
fn a_2d_plan_view_reports_its_real_orthographic_basis() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (camera, kind) = viewport_camera(&session);
    assert_eq!(kind, cad_app::ProjectionKind::TwoD);
    let view = session
        .snapshot(None, None, 0)
        .view
        .expect("a 2D plan view has a real camera basis");
    assert_eq!(view.mode, "2d");
    assert_eq!(view.projection, "orthographic");
    assert_eq!(view.eye, [camera.eye.x, camera.eye.y, camera.eye.z]);
    assert_eq!(
        view.target,
        [camera.target.x, camera.target.y, camera.target.z]
    );
    assert_eq!(view.up, [camera.up.x, camera.up.y, camera.up.z]);
    assert!(view
        .eye
        .iter()
        .chain(view.target.iter())
        .all(|v| v.is_finite()));
    assert!(view.up.iter().all(|v| v.is_finite()));
}

#[test]
fn a_3d_orbit_view_reports_its_perspective_basis() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session
        .command("SWITCH2D3D")
        .expect("SWITCH2D3D is admitted");
    let (camera, kind) = viewport_camera(&session);
    assert_eq!(kind, cad_app::ProjectionKind::ThreeD);
    let view = session
        .snapshot(None, None, 0)
        .view
        .expect("a 3D view has a real camera basis");
    assert_eq!(view.mode, "3d");
    assert_eq!(view.projection, "perspective");
    assert_eq!(view.eye, [camera.eye.x, camera.eye.y, camera.eye.z]);
    assert!(view
        .eye
        .iter()
        .chain(view.target.iter())
        .chain(view.up.iter())
        .all(|component| component.is_finite()));
}

#[test]
fn a_closed_document_reports_no_view() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session.command("CLOSE").expect("CLOSE is admitted");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.document_label, None);
    assert_eq!(
        status.view, None,
        "no authoritative document means no trustworthy orientation"
    );
    // The host preferences are still real and present.
    assert_eq!(status.theme, "dark");
    assert_eq!(status.navigation, CadNavigation::default());
}

#[test]
fn the_theme_and_navigation_switches_are_host_truth() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    assert_eq!(session.snapshot(None, None, 0).theme, "dark");
    session
        .apply_setting(
            CadSettingKey::Theme,
            CadSettingValue::Text("light".to_string()),
        )
        .expect("the theme write is accepted");
    session
        .apply_setting(CadSettingKey::NavbarVisible, CadSettingValue::Bool(false))
        .expect("the navbar write is accepted");
    session
        .apply_setting(CadSettingKey::NavvcubeDisplay, CadSettingValue::Number(2))
        .expect("the mask write is accepted");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.theme, "light");
    assert_eq!(
        status.navigation,
        CadNavigation {
            navbar_visible: false,
            view_cube_display: 2,
            view_cube_in_2d: true,
            view_cube_in_3d: true,
            orbit_sensitivity_percent: 100.0,
            pinch_pan_deadzone_px: 8,
            pinch_zoom_deadzone_px: 8,
            pinch_switch_channel: false,
        }
    );
    // The orbit sensitivity is part of the navigation block: a write is reported
    // verbatim (the same percentage `cad_settings` publishes).
    session
        .apply_setting(
            CadSettingKey::OrbitSensitivityPercent,
            CadSettingValue::Real(150.0),
        )
        .expect("an in-range sensitivity write is accepted");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.navigation.orbit_sensitivity_percent, 150.0);
    let wire = serde_json::to_value(status.navigation).expect("navigation serializes");
    assert_eq!(
        wire["orbitSensitivityPercent"],
        serde_json::json!(150.0),
        "the navigation block must publish the camelCase percentage: {wire}"
    );
    // The two-finger gesture policy is part of the same block, so the chrome's
    // pointer binding can read it without a second settings poll.
    session
        .apply_setting(
            CadSettingKey::PinchPanDeadzonePx,
            CadSettingValue::Number(24),
        )
        .expect("an in-range pan deadzone is accepted");
    session
        .apply_setting(
            CadSettingKey::PinchZoomDeadzonePx,
            CadSettingValue::Number(12),
        )
        .expect("an in-range zoom deadzone is accepted");
    session
        .apply_setting(
            CadSettingKey::PinchSwitchChannel,
            CadSettingValue::Bool(true),
        )
        .expect("the switch flag is accepted");
    let status = session.snapshot(None, None, 0);
    assert_eq!(status.navigation.pinch_pan_deadzone_px, 24);
    assert_eq!(status.navigation.pinch_zoom_deadzone_px, 12);
    assert!(status.navigation.pinch_switch_channel);
    let wire = serde_json::to_value(status.navigation).expect("navigation serializes");
    assert_eq!(wire["pinchPanDeadzonePx"], serde_json::json!(24));
    assert_eq!(wire["pinchZoomDeadzonePx"], serde_json::json!(12));
    assert_eq!(wire["pinchSwitchChannel"], serde_json::json!(true));
}

#[test]
fn the_current_properties_view_extent_projects_the_real_2d_camera_and_logical_size() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let (camera, kind) = viewport_camera(&session);
    assert_eq!(kind, cad_app::ProjectionKind::TwoD);
    let params = camera
        .camera2d_params()
        .expect("the demo plan camera is renderable 2D");
    let logical = canvas_logical_size(&session);
    let status = session.snapshot(None, None, 0);
    let properties = status
        .current_properties
        .expect("a document projects currentProperties");
    let extent = properties
        .view_extent
        .expect("a 2D viewport projects its real visible extent");
    assert_eq!(extent.center_x, params.center.x);
    assert_eq!(extent.center_y, params.center.y);
    assert_eq!(extent.center_z, params.center.z);
    assert!(extent.width > 0.0 && extent.height > 0.0);
    assert!(
        (extent.width - logical[0] * params.world_per_px).abs() < 1e-9,
        "width is the logical width times world-per-pixel"
    );
    assert!(
        (extent.height - logical[1] * params.world_per_px).abs() < 1e-9,
        "height is the logical height times world-per-pixel"
    );
    let wire = serde_json::to_value(&properties).expect("currentProperties serializes");
    let extent_wire = &wire["viewExtent"];
    assert_eq!(extent_wire["centerX"].as_f64(), Some(params.center.x));
    assert_eq!(extent_wire["centerY"].as_f64(), Some(params.center.y));
    assert_eq!(extent_wire["centerZ"].as_f64(), Some(params.center.z));
    assert_eq!(
        extent_wire["width"].as_f64(),
        Some(logical[0] * params.world_per_px)
    );
    assert_eq!(
        extent_wire["height"].as_f64(),
        Some(logical[1] * params.world_per_px)
    );
}

#[test]
fn the_view_extent_tracks_a_real_zoom_and_is_omitted_in_a_3d_view() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let before = session
        .snapshot(None, None, 0)
        .current_properties
        .expect("document projection")
        .view_extent
        .expect("2D extent");
    session.command("ZOOM 2").expect("ZOOM 2 is admitted");
    let after = session
        .snapshot(None, None, 0)
        .current_properties
        .expect("document projection")
        .view_extent
        .expect("still a 2D extent");
    assert!((after.width - before.width / 2.0).abs() < 1e-9);
    assert!((after.height - before.height / 2.0).abs() < 1e-9);
    assert_eq!(after.center_x, before.center_x);
    assert_eq!(after.center_y, before.center_y);
    assert_eq!(after.center_z, before.center_z);

    // The 3D orbit view is perspective, so there is no 2D extent to report:
    // the optional block is omitted instead of keeping the stale 2D numbers.
    session
        .command("SWITCH2D3D")
        .expect("SWITCH2D3D is admitted");
    let properties = session
        .snapshot(None, None, 0)
        .current_properties
        .expect("the document is still open");
    assert_eq!(
        properties.view_extent, None,
        "a 3D perspective view never fabricates a 2D extent"
    );
    let wire = serde_json::to_value(&properties).expect("currentProperties serializes");
    assert!(
        wire.get("viewExtent").is_none(),
        "an absent extent is omitted from the wire: {wire}"
    );
}

#[test]
fn a_closed_document_has_no_current_properties_or_view_extent() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session.command("CLOSE").expect("CLOSE is admitted");
    let status = session.snapshot(None, None, 0);
    assert!(status.current_properties.is_none());
    let wire = serde_json::to_value(&status).expect("status serializes");
    assert!(wire.get("currentProperties").is_none());
    assert!(wire.get("viewExtent").is_none());
}

#[test]
fn the_view_extent_constructor_refuses_non_finite_or_non_positive_inputs() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    let base = session
        .snapshot(None, None, 0)
        .current_properties
        .expect("document projection");
    let point = cad_domain::Point3 {
        x: 1.0,
        y: 2.0,
        z: 3.0,
    };
    let valid = cad_app::Camera2dParams {
        center: point,
        world_per_px: 2.0,
    };
    let extent = base
        .clone()
        .with_view_extent(Some(valid), [800.0, 600.0])
        .view_extent
        .expect("a valid camera and logical size project an extent");
    assert_eq!(extent.center_x, 1.0);
    assert_eq!(extent.center_y, 2.0);
    assert_eq!(extent.center_z, 3.0);
    assert_eq!(extent.width, 1600.0);
    assert_eq!(extent.height, 1200.0);
    for (params, size) in [
        (
            cad_app::Camera2dParams {
                center: cad_domain::Point3 {
                    x: f64::NAN,
                    y: 2.0,
                    z: 3.0,
                },
                world_per_px: 2.0,
            },
            [800.0, 600.0],
        ),
        (
            cad_app::Camera2dParams {
                center: point,
                world_per_px: 0.0,
            },
            [800.0, 600.0],
        ),
        (valid, [0.0, 600.0]),
        (valid, [800.0, -1.0]),
        (valid, [f64::INFINITY, 600.0]),
    ] {
        assert_eq!(
            base.clone()
                .with_view_extent(Some(params), size)
                .view_extent,
            None,
            "invalid camera/size input never projects an extent"
        );
    }
}

fn stored_named_view(session: &CadSession, name: &str) -> cad_domain::NamedView {
    let c = session.core.controller.borrow();
    c.application.workspace.documents[&c.document_id]
        .drawing
        .named_views()
        .resolve(name)
        .cloned()
        .expect("the view is stored in the drawing")
}

fn point_array(point: cad_domain::Point3) -> [f64; 3] {
    [point.x, point.y, point.z]
}

#[test]
fn saved_orthographic_view_status_projects_camera_and_work_plane() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session
        .command("NEWVIEW Plan")
        .expect("NEWVIEW stores the current display");

    let status = session.snapshot(None, None, 0);
    let row = status
        .views
        .iter()
        .find(|view| view.name == "Plan")
        .expect("the stored view is projected");
    assert!(!row.is_3d);
    assert_eq!(row.space, "model");
    let stored = stored_named_view(&session, "Plan");

    let camera = row.camera.as_ref().expect("the stored camera is projected");
    assert_eq!(camera.eye, point_array(stored.camera.eye));
    assert_eq!(camera.target, point_array(stored.camera.target));
    assert_eq!(camera.up, point_array(stored.camera.up));
    assert_eq!(camera.projection, "orthographic");
    match stored.camera.projection {
        cad_domain::view::ViewProjection::Orthographic { scale } => {
            assert_eq!(camera.ortho_scale, Some(scale));
        }
        other => panic!("a 2D view stores an orthographic camera, found {other:?}"),
    }
    assert_eq!(
        camera.perspective_fov_radians, None,
        "an orthographic camera has no perspective FOV to project"
    );
    assert_eq!(
        row.work_plane,
        Some(CadViewWorkPlaneStatus {
            origin: point_array(stored.work_plane.origin),
            u: point_array(stored.work_plane.u),
            v: point_array(stored.work_plane.v),
        })
    );
    assert_eq!(
        row.view_range, None,
        "no stored range means no projected range"
    );

    let wire = serde_json::to_value(&status).expect("the status serializes");
    let wire_row = wire["views"]
        .as_array()
        .expect("views is an array")
        .iter()
        .find(|view| view["name"] == "Plan")
        .expect("the wire row exists");
    assert_eq!(wire_row["camera"]["eye"], serde_json::json!(camera.eye));
    assert_eq!(
        wire_row["camera"]["target"],
        serde_json::json!(camera.target)
    );
    assert_eq!(wire_row["camera"]["up"], serde_json::json!(camera.up));
    assert_eq!(wire_row["camera"]["projection"], "orthographic");
    assert!(wire_row["camera"]["orthoScale"].is_number());
    assert!(
        wire_row["camera"].get("perspectiveFovRadians").is_none(),
        "the orthographic wire row omits the FOV key: {wire_row}"
    );
    assert!(wire_row["workPlane"]["origin"].is_array());
    assert!(
        wire_row.get("viewRange").is_none(),
        "a stored view without a range omits the key: {wire_row}"
    );
}

#[test]
fn saved_perspective_view_status_projects_fov_and_the_stored_range() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session
        .command("SWITCH2D3D")
        .expect("SWITCH2D3D enters the 3D observation view");
    {
        let mut controller = session.core.controller.borrow_mut();
        let viewport_id = controller.viewport_id;
        controller
            .application
            .workspace
            .viewports
            .get_mut(&viewport_id)
            .expect("the viewport")
            .view_range = Some(cad_domain::ViewRange {
            top: 3.0,
            cut: 1.5,
            bottom: 0.0,
            depth: -1.5,
            crop: Some(cad_domain::ViewCrop {
                min_x: -10.0,
                min_y: -5.0,
                max_x: 10.0,
                max_y: 5.0,
            }),
        });
    }
    session
        .command("NEWVIEW Iso")
        .expect("NEWVIEW stores the 3D observation view");

    let status = session.snapshot(None, None, 0);
    let row = status
        .views
        .iter()
        .find(|view| view.name == "Iso")
        .expect("the stored view is projected");
    assert!(row.is_3d, "the stored 3D flag is projected");
    let stored = stored_named_view(&session, "Iso");
    let camera = row.camera.as_ref().expect("the stored camera is projected");
    match stored.camera.projection {
        cad_domain::view::ViewProjection::Perspective {
            vertical_fov_radians,
        } => {
            assert_eq!(camera.projection, "perspective");
            assert_eq!(camera.perspective_fov_radians, Some(vertical_fov_radians));
        }
        other => panic!("a 3D view stores a perspective camera, found {other:?}"),
    }
    assert_eq!(
        camera.ortho_scale, None,
        "a perspective camera has no orthographic scale to project"
    );
    assert_eq!(
        row.view_range,
        Some(CadViewRange {
            top: 3.0,
            cut: 1.5,
            bottom: 0.0,
            depth: -1.5,
            crop: Some(CadViewCrop {
                min_x: -10.0,
                min_y: -5.0,
                max_x: 10.0,
                max_y: 5.0,
            }),
        })
    );

    let wire = serde_json::to_value(&status).expect("the status serializes");
    let wire_row = wire["views"]
        .as_array()
        .expect("views is an array")
        .iter()
        .find(|view| view["name"] == "Iso")
        .expect("the wire row exists");
    assert_eq!(wire_row["camera"]["projection"], "perspective");
    assert!(wire_row["camera"]["perspectiveFovRadians"].is_number());
    assert!(
        wire_row["camera"].get("orthoScale").is_none(),
        "the perspective wire row omits the scale key: {wire_row}"
    );
    assert_eq!(wire_row["viewRange"]["top"], serde_json::json!(3.0));
    assert_eq!(wire_row["viewRange"]["cut"], serde_json::json!(1.5));
    assert_eq!(wire_row["viewRange"]["bottom"], serde_json::json!(0.0));
    assert_eq!(wire_row["viewRange"]["depth"], serde_json::json!(-1.5));
    assert_eq!(
        wire_row["viewRange"]["crop"]["minX"],
        serde_json::json!(-10.0)
    );
    assert_eq!(
        wire_row["viewRange"]["crop"]["maxY"],
        serde_json::json!(5.0)
    );
}

#[test]
fn a_session_without_a_document_projects_no_named_views() {
    let session = session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }));
    session
        .command("NEWVIEW Plan")
        .expect("NEWVIEW is admitted");
    assert_eq!(session.snapshot(None, None, 0).views.len(), 1);
    session.command("CLOSE").expect("CLOSE is admitted");
    assert!(
        session.snapshot(None, None, 0).views.is_empty(),
        "no document means no named-view rows, never a fabricated camera"
    );
}
