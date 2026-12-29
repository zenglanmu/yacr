
#[test]
fn drawview_standard_projects_a_spline_onto_three_layers() {
    let points = vec![
        point3(10.0, 20.0, 3.0),
        point3(12.0, 22.0, 5.0),
        point3(14.0, 20.0, 3.0),
    ];
    let knots = cad_geometry::clamped_uniform_knots(3, 2);
    let source = spline_raw(2, knots.clone(), points.clone(), vec![1.0; 3], false);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbSpline", source, 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("STANDARD"),
    )
    .expect("DRAWVIEW STANDARD");
    let drawing_ref = drawing(&app);
    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 3);

    for (direction, layer) in [
        ("TOP", "VIEW_TOP"),
        ("FRONT", "VIEW_FRONT"),
        ("RIGHT", "VIEW_RIGHT"),
    ] {
        let rows = layer_entities(drawing_ref, layer);
        assert_eq!(rows.len(), 1, "{direction}: one spline copy");
        assert_eq!(rows[0].object.type_key, "AcDbSpline", "{direction}");
        assert_spline(
            &rows[0].geometry,
            2,
            &knots,
            &flattened_projection(direction, &points),
            &[1.0; 3],
            false,
            direction,
        );
    }
    // Top control hull: x 10..14, y 20..22. Front (x,z): x 10..14, y 3..5.
    // Right (y,z): x 20..22, y 3..5.
    assert_view_centered(
        &layout.viewports[0],
        (12.0, 21.0),
        "spline standard top fit",
    );
    assert_view_centered(
        &layout.viewports[1],
        (12.0, 4.0),
        "spline standard front fit",
    );
    assert_view_centered(
        &layout.viewports[2],
        (21.0, 4.0),
        "spline standard right fit",
    );
}

#[test]
fn drawview_refuses_malformed_spline_copies_through_geometry_validation() {
    let knots = cad_geometry::clamped_uniform_knots(3, 2);
    let points = vec![
        point3(0.0, 0.0, 0.0),
        point3(2.0, 4.0, 0.0),
        point3(4.0, 0.0, 0.0),
    ];
    let cases = vec![
        (
            "one control point",
            spline_raw(
                2,
                vec![0.0, 0.0, 0.0, 1.0],
                vec![point3(3.0, 4.0, 0.0)],
                vec![1.0],
                false,
            ),
        ),
        (
            "empty control points",
            spline_raw(2, vec![0.0, 0.0, 0.0], Vec::new(), Vec::new(), false),
        ),
        (
            "mismatched weights",
            spline_raw(2, knots.clone(), points.clone(), vec![1.0, 2.0], false),
        ),
    ];
    for (label, geometry) in cases {
        let (mut app, mut session) = sheet_app(vec![
            entity(
                1,
                "AcDbLine",
                line_geometry((0.0, 0.0, 0.0), (1.0, 0.0, 0.0)),
                1,
            ),
            entity(2, "AcDbSpline", geometry, 2),
        ]);
        make_sheet(&mut app, &mut session);
        let before = drawing(&app).entities().count();
        let error = run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview("FRONT"),
        )
        .expect_err("a malformed projected spline copy is refused");
        let text = format!("{error:?}");
        assert!(
            text.contains("invalid entity geometry") && text.contains("spline"),
            "{label}: {text}"
        );
        let after = drawing(&app);
        assert!(
            !after.layers().any(|layer| layer.name.starts_with("VIEW_")),
            "{label}: no projected view layer is written"
        );
        assert_eq!(
            after.entities().count(),
            before,
            "{label}: no projected copy is written"
        );
    }
}

#[test]
fn projected_spline_copies_survive_save_and_reinstall() {
    use crate::host::HostController;
    use crate::PersistenceState;
    let points = vec![
        point3(0.0, 0.0, 0.0),
        point3(2.0, 4.0, 3.0),
        point3(4.0, 0.0, 0.0),
    ];
    let weights = vec![1.0, 2.0, 1.0];
    let knots = cad_geometry::clamped_uniform_knots(3, 2);
    let source = spline_raw(2, knots.clone(), points.clone(), weights.clone(), false);
    let mut source_host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source_host.document_id;
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(entity(1, "AcDbSpline", source, 1)).unwrap();
    source_host
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = std::sync::Arc::new(b.finish().unwrap());
    let viewport = source_host.viewport_id;
    source_host
        .application
        .execute(
            &mut source_host.session,
            Command {
                schema_version: 1,
                id: CommandId::MakeDrawing,
                document,
                viewport,
                payload: CommandPayload::None,
            },
        )
        .expect("drawing");
    source_host
        .application
        .execute(
            &mut source_host.session,
            Command {
                schema_version: 1,
                id: CommandId::DrawView,
                document,
                viewport,
                payload: drawview("FRONT"),
            },
        )
        .expect("drawview");
    let snapshot = source_host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("drawview-spline-source".into()),
        )
        .expect("install");
    let drawing_ref = reopened.drawing().expect("drawing");
    let top = layer_entities(&drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1, "reopened VIEW_TOP row");
    assert_eq!(top[0].object.type_key, "AcDbSpline");
    assert_spline(
        &top[0].geometry,
        2,
        &knots,
        &flattened_projection("TOP", &points),
        &weights,
        false,
        "reopened top spline",
    );
    let front = layer_entities(&drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1, "reopened VIEW_FRONT row");
    assert_eq!(front[0].object.type_key, "AcDbSpline");
    assert_spline(
        &front[0].geometry,
        2,
        &knots,
        &flattened_projection("FRONT", &points),
        &weights,
        false,
        "reopened front spline",
    );
}
