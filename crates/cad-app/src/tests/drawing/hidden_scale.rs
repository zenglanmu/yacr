
#[test]
fn hidden_scale_changes_only_the_new_side_viewport_and_rotate_is_accepted() {
    let (mut app1, mut session1) = sheet_app(hidden_fixture());
    make_sheet(&mut app1, &mut session1);
    run_hidden(&mut app1, &mut session1, "FRONT", 1.0, None).expect("scale 1");

    let (mut app2, mut session2) = sheet_app(hidden_fixture());
    make_sheet(&mut app2, &mut session2);
    run_hidden(&mut app2, &mut session2, "FRONT", 2.0, None).expect("scale 2");

    let sheet1 = sheet(&app1);
    let sheet2 = sheet(&app2);
    let matrix1 = sheet1.viewports[1].model_to_paper.matrix;
    let matrix2 = sheet2.viewports[1].model_to_paper.matrix;
    assert!(
        close(matrix2[0][0], matrix1[0][0] / 2.0),
        "SCALE 2 halves model_per_paper"
    );
    assert!(close(matrix2[1][1], matrix1[1][1] / 2.0), "uniform scale");
    assert!(close(
        sheet1.viewports[0].model_to_paper.matrix[0][0],
        sheet2.viewports[0].model_to_paper.matrix[0][0]
    ));

    // HIDDEN + ROTATE is accepted for projected shows: the paired layers
    // rotate about their combined bounds centre and record it under the
    // visible layer; ROTATE 0 records nothing.
    for rotate in [Some(90.0), Some(0.0)] {
        let (mut app, mut session) = sheet_app(hidden_fixture());
        make_sheet(&mut app, &mut session);
        let outcome = run_hidden(&mut app, &mut session, "FRONT", 1.0, rotate)
            .unwrap_or_else(|error| panic!("FRONT HIDDEN ROTATE {rotate:?}: {error}"));
        assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
        assert!(layer_named(&app, "VIEW_FRONT"));
        assert!(layer_named(&app, "VIEW_HIDDEN_FRONT"));
        let layout = active_layout(&app);
        let visible = layer_id(&app, "VIEW_FRONT");
        let record = app
            .drawing_view_rotations
            .get(&(DocumentId(1), layout, visible))
            .copied();
        match rotate {
            Some(deg) if deg != 0.0 => assert_eq!(record, Some((90.0, (5.0, 5.0)))),
            _ => assert_eq!(record, None),
        }
    }
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    let revision = drawing(&app).revision();
    let layers = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "STANDARD", 1.0, None).unwrap_err();
    assert!(
        format!("{error}").contains("drawing.view_hidden"),
        "STANDARD HIDDEN must be refused by drawing.view_hidden: {error}"
    );
    assert_zero_write(&app, revision, 1, layers);
    let error = run_hidden(&mut app, &mut session, "SIDE", 1.0, None).unwrap_err();
    assert!(
        format!("{error}").contains("drawing.view_unsupported"),
        "an unknown direction keeps the old unsupported code: {error}"
    );
    assert_zero_write(&app, revision, 1, layers);

    // The axonometric directions now accept HIDDEN through the same paired
    // visible/hidden layers and second viewport as the orthographic views.
    for direction in ["ISO", "DIMETRIC", "TRIMETRIC"] {
        let (mut app, mut session) = sheet_app(hidden_fixture());
        make_sheet(&mut app, &mut session);
        let outcome = run_hidden(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} HIDDEN: {error}"));
        assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
        assert!(
            outcome.diagnostics[0]
                .message
                .contains(&format!("DRAWVIEW {direction} HIDDEN")),
            "{}",
            outcome.diagnostics[0].message
        );
        assert!(layer_named(&app, &format!("VIEW_{direction}")));
        assert!(layer_named(&app, &format!("VIEW_HIDDEN_{direction}")));
        assert_eq!(sheet(&app).viewports.len(), 2);
    }
}

#[test]
fn hidden_zero_occlusion_degenerate_empty_and_budget_are_explicit() {
    // Zero occlusion: one line source, no triangles -> one visible run, no
    // hidden run, and the hidden layer is still created with zero rows.
    let (mut app, mut session) = sheet_app(vec![entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
        1,
    )]);
    make_sheet(&mut app, &mut session);
    let outcome = run_hidden(&mut app, &mut session, "FRONT", 1.0, None).expect("zero occlusion");
    let diag = diagnostic(&outcome, "drawing.view_hidden_created");
    assert!(diag.message.contains("1 visible + 0 hidden rows"));
    assert_eq!(layer_entities(drawing(&app), "VIEW_FRONT").len(), 1);
    assert_eq!(layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT").len(), 0);
    assert!(layer_named(&app, "VIEW_HIDDEN_FRONT"));

    // Degenerate projection: a Y line collapses to a point in FRONT and the
    // HLR pass produces no visible or hidden run.
    let (mut app, mut session) = sheet_app(vec![entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (0.0, 10.0, 0.0)),
        1,
    )]);
    make_sheet(&mut app, &mut session);
    let revision = drawing(&app).revision();
    let layers = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "FRONT", 1.0, None).unwrap_err();
    assert!(format!("{error}").contains("drawing.view_empty"), "{error}");
    assert_zero_write(&app, revision, 1, layers);

    // No usable HLR geometry: a Point-only drawing is non-empty for the sheet
    // but yields no candidate edge or triangle.
    let (mut app, mut session) = sheet_app(vec![entity(
        1,
        "AcDbEntity",
        SemanticGeometry::Point(point3(1.0, 2.0, 0.0)),
        1,
    )]);
    make_sheet(&mut app, &mut session);
    let revision = drawing(&app).revision();
    let layers = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "FRONT", 1.0, None).unwrap_err();
    assert!(format!("{error}").contains("drawing.view_empty"), "{error}");
    assert_zero_write(&app, revision, 1, layers);

    // Over the candidate-edge budget: 2001 distinct lines are refused before
    // classification and before any layer/viewport/entity is written.
    let many: Vec<DbEntity> = (0..=crate::app_drawing_view_hlr::MAX_HIDDEN_EDGES)
        .map(|index| {
            let x = index as f64;
            entity(
                index as u128 + 1,
                "AcDbLine",
                line_geometry((x, 0.0, 0.0), (x + 0.5, 0.0, 0.0)),
                index as i64,
            )
        })
        .collect();
    let (mut app, mut session) = sheet_app(many);
    make_sheet(&mut app, &mut session);
    let revision = drawing(&app).revision();
    let layers = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "FRONT", 1.0, None).unwrap_err();
    let message = format!("{error}");
    assert!(message.contains("drawing.view_hlr_budget"), "{message}");
    assert!(message.contains("2001 edge segments"), "{message}");
    assert_zero_write(&app, revision, 1, layers);
}

#[test]
fn hidden_directions_match_the_projected_axes_and_layer_names() {
    let cases = [
        (
            "FRONT",
            "VIEW_FRONT",
            "VIEW_HIDDEN_FRONT",
            ((0.0, 0.0), (10.0, 10.0)),
        ),
        (
            "RIGHT",
            "VIEW_RIGHT",
            "VIEW_HIDDEN_RIGHT",
            ((0.0, 0.0), (10.0, 10.0)),
        ),
        (
            "LEFT",
            "VIEW_LEFT",
            "VIEW_HIDDEN_LEFT",
            ((-10.0, 0.0), (0.0, 10.0)),
        ),
        (
            "BACK",
            "VIEW_BACK",
            "VIEW_HIDDEN_BACK",
            ((-10.0, 0.0), (0.0, 10.0)),
        ),
        (
            "BOTTOM",
            "VIEW_BOTTOM",
            "VIEW_HIDDEN_BOTTOM",
            ((0.0, -10.0), (10.0, 0.0)),
        ),
    ];
    for (direction, visible_name, hidden_name, expected) in cases {
        let (mut app, mut session) = sheet_app(hidden_fixture());
        make_sheet(&mut app, &mut session);
        let outcome = run_hidden(&mut app, &mut session, direction, 1.0, None)
            .unwrap_or_else(|error| panic!("{direction} HIDDEN: {error}"));
        let diag = diagnostic(&outcome, "drawing.view_hidden_created");
        assert!(diag
            .message
            .contains(&format!("DRAWVIEW {direction} HIDDEN")));
        assert!(diag
            .message
            .contains(&format!("{visible_name}/{hidden_name}")));
        assert!(
            layer_named(&app, visible_name),
            "{direction}: {visible_name}"
        );
        assert!(layer_named(&app, hidden_name), "{direction}: {hidden_name}");
        let visible = layer_entities(drawing(&app), visible_name);
        let hidden = layer_entities(drawing(&app), hidden_name);
        assert_flat_lines(&visible, 4, visible_name);
        assert_flat_lines(&hidden, 4, hidden_name);
        assert_bounds(&visible, expected, &format!("{direction} visible"));
        assert_bounds(&hidden, expected, &format!("{direction} hidden"));
    }
}

#[test]
fn hidden_views_survive_snapshot_and_reinstall() {
    use crate::host::HostController;
    use crate::PersistenceState;
    let mut source_host = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source_host.document_id;
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(box_mesh_entity(10)).unwrap();
    b.insert_entity(marker_point(20)).unwrap();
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
                payload: hidden_input("FRONT", 1.0, None),
            },
        )
        .expect("hidden drawview");
    let snapshot = source_host.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("drawview-hidden".into()),
        )
        .expect("install");
    let drawing_ref = reopened.drawing().expect("drawing");
    let visible = layer_entities(&drawing_ref, "VIEW_FRONT");
    let hidden = layer_entities(&drawing_ref, "VIEW_HIDDEN_FRONT");
    assert_eq!(visible.len(), 4, "reopened visible rows");
    assert_eq!(hidden.len(), 4, "reopened hidden rows");
    assert_flat_lines(&visible, 4, "reopened VIEW_FRONT");
    assert_flat_lines(&hidden, 4, "reopened VIEW_HIDDEN_FRONT");
    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "reopened viewports");
    let layer_id_of = |name: &str| {
        drawing_ref
            .layers()
            .find(|layer| layer.name == name)
            .unwrap_or_else(|| panic!("missing layer {name}"))
            .id
    };
    let top_id = layer_id_of("VIEW_TOP");
    let front_id = layer_id_of("VIEW_FRONT");
    let hidden_id = layer_id_of("VIEW_HIDDEN_FRONT");
    let dashed: Vec<&cad_db::LineType> = drawing_ref
        .linetypes()
        .filter(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
        .collect();
    assert_eq!(
        dashed.len(),
        1,
        "the reopened drawing keeps the created DASHED row"
    );
    assert_eq!(dashed[0].name, "DASHED");
    assert_eq!(dashed[0].pattern.elements, vec![0.5, -0.25]);
    assert_eq!(dashed[0].pattern.cycle, 0.75);
    assert_eq!(
        drawing_ref.layer_attributes(hidden_id).linetype,
        "DASHED",
        "the reopened hidden layer still references DASHED"
    );
    let top_vp = &layout.viewports[0];
    assert!(!frozen(top_vp, top_id));
    assert!(frozen(top_vp, front_id));
    assert!(frozen(top_vp, hidden_id));
    let front_vp = &layout.viewports[1];
    assert!(frozen(front_vp, top_id));
    assert!(!frozen(front_vp, front_id));
    assert!(!frozen(front_vp, hidden_id));
}
