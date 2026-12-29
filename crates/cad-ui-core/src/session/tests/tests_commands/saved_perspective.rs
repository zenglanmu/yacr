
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
