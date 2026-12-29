
#[test]
fn standard_hidden_still_refused_and_unknown_keeps_unsupported() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    for rotate in [None, Some(30.0)] {
        let error = run_hidden(&mut app, &mut session, "STANDARD", 1.0, rotate)
            .expect_err("STANDARD HIDDEN stays refused");
        assert!(
            format!("{error}").contains("drawing.view_hidden"),
            "{error}"
        );
        assert_zero_write(&app, revision_before, 1, layers_before);
        assert!(app.drawing_view_rotations.is_empty());
    }
    let error = run_hidden(&mut app, &mut session, "SIDE", 1.0, None)
        .expect_err("unknown direction keeps the old unsupported code");
    assert!(
        format!("{error}").contains("drawing.view_unsupported"),
        "{error}"
    );
    assert_zero_write(&app, revision_before, 1, layers_before);
}

#[test]
fn iso_hidden_empty_and_budget_refusals_write_nothing() {
    let (mut app, mut session) = sheet_app(vec![entity(
        1,
        "AcDbEntity",
        SemanticGeometry::Point(point3(1.0, 2.0, 0.0)),
        1,
    )]);
    make_sheet(&mut app, &mut session);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "ISO", 1.0, None)
        .expect_err("point-only ISO HIDDEN is empty");
    assert!(format!("{error}").contains("drawing.view_empty"), "{error}");
    assert_zero_write(&app, revision_before, 1, layers_before);

    // A line along the ISO sight direction projects to one paper point and
    // yields no visible or hidden run, like the old degenerate orthographic
    // projection.
    let (mut app, mut session) = sheet_app(vec![entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (10.0, 10.0, 10.0)),
        1,
    )]);
    make_sheet(&mut app, &mut session);
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "ISO", 1.0, None)
        .expect_err("sight-aligned ISO HIDDEN is degenerate");
    assert!(format!("{error}").contains("drawing.view_empty"), "{error}");
    assert_zero_write(&app, revision_before, 1, layers_before);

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
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden(&mut app, &mut session, "ISO", 1.0, None)
        .expect_err("over-budget ISO HIDDEN is refused");
    let message = format!("{error}");
    assert!(message.contains("drawing.view_hlr_budget"), "{message}");
    assert!(message.contains("2001 edge segments"), "{message}");
    assert_zero_write(&app, revision_before, 1, layers_before);
}

#[test]
fn axonometric_hidden_pair_selection_maps_to_iso_viewport_and_rotation() {
    let (mut app, mut session) = sheet_app(hidden_fixture());
    make_sheet(&mut app, &mut session);
    run_hidden(&mut app, &mut session, "ISO", 1.0, None).expect("ISO HIDDEN");
    let transform = viewport_transform(&app, &session, 1);
    let visible = layer_entities(drawing(&app), "VIEW_ISO");
    let hidden = layer_entities(drawing(&app), "VIEW_HIDDEN_ISO");
    let visible_line = visible
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .expect("visible ISO line")
        .id
        .0;
    let hidden_line = hidden
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .expect("hidden ISO line")
        .id
        .0;

    let p0 = projected("ISO", point3(20.0, 0.0, 0.0));
    let p1 = projected("ISO", point3(30.0, 0.0, 10.0));
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line(&transform, point3(p0.0, p0.1, 0.0), point3(p1.0, p1.1, 0.0));
    for ids in [
        vec![visible_line],
        vec![hidden_line],
        vec![visible_line, hidden_line],
    ] {
        let before_count = entity_count(&app);
        let before_revision = revision(&app);
        select(&mut session, &ids);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawModelItems,
            CommandPayload::None,
        )
        .expect("DRAWMODELITEMS on the ISO HIDDEN pair");
        assert_eq!(outcome.objects.len(), 4, "one 4-row linear dimension");
        assert_eq!(entity_count(&app), before_count + 4);
        assert_eq!(revision(&app), Revision(before_revision.0 + 1));
        let written = written_entities(&app, &outcome);
        assert_has_line(&written, (ax, ay), (bx, by), "ISO HIDDEN DRAWMODELITEMS");
        assert_has_text(&written, "14.14", (tx, ty), "ISO HIDDEN DRAWMODELITEMS");
        assert_inside(&written, &transform, "ISO HIDDEN DRAWMODELITEMS");
        assert_eq!(outcome.diagnostics[0].code, "drawing.model_items");
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(entity_count(&app), before_count);
    }

    // DRAWSMARTDIM on one copy line from either layer uses the same pair
    // viewport and measures the copy's geometry.
    for (layer_name, rows) in [("VIEW_ISO", &visible), ("VIEW_HIDDEN_ISO", &hidden)] {
        let (entity_id, expected_text) = rows
            .iter()
            .find_map(|entity| match &entity.geometry {
                SemanticGeometry::Line { start, end } => {
                    let length = (end.x - start.x).hypot(end.y - start.y);
                    Some((entity.id.0, format!("{length:.2}")))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{layer_name}: line copy"));
        let before_count = entity_count(&app);
        select(&mut session, &[entity_id]);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawSmartDim,
            CommandPayload::None,
        )
        .unwrap_or_else(|error| panic!("DRAWSMARTDIM {layer_name}: {error}"));
        assert_eq!(outcome.objects.len(), 4, "{layer_name}: dimension rows");
        assert_eq!(entity_count(&app), before_count + 4);
        let written = written_entities(&app, &outcome);
        let texts = paper_texts(&written);
        assert!(
            texts.iter().any(|text| text == &expected_text),
            "{layer_name}: expected {expected_text} in {texts:?}"
        );
        assert_inside(&written, &transform, &format!("DRAWSMARTDIM {layer_name}"));
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo");
        assert_eq!(entity_count(&app), before_count);
    }

    // CENTERLINE across a parallel visible/hidden pair writes one paper LINE.
    let (visible_id, hidden_id) = parallel_pair(&visible, &hidden);
    let layout = active_layout(&session);
    let before_count = entity_count(&app);
    let before_revision = revision(&app);
    select(&mut session, &[visible_id, hidden_id]);
    let outcome = center_line(&mut app, &mut session)
        .unwrap_or_else(|error| panic!("CENTERLINE ISO HIDDEN pair: {error}"));
    assert_eq!(outcome.objects.len(), 1, "one paper LINE");
    assert_eq!(entity_count(&app), before_count + 1);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let written = written_entities(&app, &outcome);
    assert_eq!(written[0].layer, LayerId(0));
    assert_eq!(written[0].space, SpaceId::Paper(layout));
    assert_eq!(written[0].draw_order, 805);
    let SemanticGeometry::Line { start, end } = &written[0].geometry else {
        panic!("CENTERLINE writes a LINE");
    };
    assert!(close(start.z, 0.0) && close(end.z, 0.0), "paper z=0");
    assert_inside(&written, &transform, "CENTERLINE ISO HIDDEN pair");
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(entity_count(&app), before_count);

    // DRAWMODELITEMS on a rotated ISO HIDDEN pair applies the visible-layer
    // record before the viewport map.
    let (mut rot_app, mut rot_session) = sheet_app(hidden_fixture());
    make_sheet(&mut rot_app, &mut rot_session);
    run_hidden(&mut rot_app, &mut rot_session, "ISO", 1.0, Some(90.0))
        .expect("ISO HIDDEN ROTATE 90");
    let center = fixture_center("ISO");
    let rot_layout = active_layout(&rot_session);
    let rot_visible = layer_id(&rot_app, "VIEW_ISO");
    assert_record(
        &rot_app,
        DocumentId(1),
        rot_layout,
        rot_visible,
        (90.0, center),
    );
    let rot_hidden_line = layer_entities(drawing(&rot_app), "VIEW_HIDDEN_ISO")
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
        .expect("rotated hidden ISO line")
        .id
        .0;
    let rot_transform = viewport_transform(&rot_app, &rot_session, 1);
    let r0 = rotate_about(projected("ISO", point3(20.0, 0.0, 0.0)), 90.0, center);
    let r1 = rotate_about(projected("ISO", point3(30.0, 0.0, 10.0)), 90.0, center);
    let ((rax, ray), (rbx, rby), (rtx, rty)) = expected_dimension_line(
        &rot_transform,
        point3(r0.0, r0.1, 0.0),
        point3(r1.0, r1.1, 0.0),
    );
    select(&mut rot_session, &[rot_hidden_line]);
    let outcome = run(
        &mut rot_app,
        &mut rot_session,
        CommandId::DrawModelItems,
        CommandPayload::None,
    )
    .expect("DRAWMODELITEMS on the rotated ISO HIDDEN pair");
    assert_eq!(outcome.objects.len(), 4);
    let written = written_entities(&rot_app, &outcome);
    assert_has_line(
        &written,
        (rax, ray),
        (rbx, rby),
        "rotated ISO DRAWMODELITEMS",
    );
    assert_has_text(&written, "14.14", (rtx, rty), "rotated ISO DRAWMODELITEMS");
    assert_inside(&written, &rot_transform, "rotated ISO DRAWMODELITEMS");
}

#[test]
fn iso_hidden_view_survives_snapshot_and_reinstall() {
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in hidden_fixture() {
        builder.insert_entity(entity).unwrap();
    }
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = std::sync::Arc::new(builder.finish().unwrap());
    let viewport = source.viewport_id;
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::MakeDrawing,
                document,
                viewport,
                payload: CommandPayload::None,
            },
        )
        .expect("drawing");
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::DrawView,
                document,
                viewport,
                payload: hidden_payload("ISO", 1.0, Some(90.0)),
            },
        )
        .expect("ISO HIDDEN");
    let layout = active_layout(&source.session);
    let center = fixture_center("ISO");
    let drawing_ref = source.drawing().expect("drawing");
    let visible_layer = drawing_ref
        .layers()
        .find(|layer| layer.name == "VIEW_ISO")
        .expect("VIEW_ISO")
        .id;
    let hidden_layer = drawing_ref
        .layers()
        .find(|layer| layer.name == "VIEW_HIDDEN_ISO")
        .expect("VIEW_HIDDEN_ISO")
        .id;
    let visible_count = drawing_ref
        .entities()
        .filter(|entity| entity.layer == visible_layer)
        .count();
    let hidden_count = drawing_ref
        .entities()
        .filter(|entity| entity.layer == hidden_layer)
        .count();
    assert!(visible_count > 0 && hidden_count > 0);
    assert_record(
        &source.application,
        document,
        layout,
        visible_layer,
        (90.0, center),
    );
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank reopened");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("drawview-hidden-iso.ymodel".into()),
        )
        .expect("install");
    let reopened_drawing = reopened.drawing().expect("reopened drawing");
    let reopened_visible = reopened_drawing
        .layers()
        .find(|layer| layer.name == "VIEW_ISO")
        .expect("reopened VIEW_ISO")
        .id;
    let reopened_hidden = reopened_drawing
        .layers()
        .find(|layer| layer.name == "VIEW_HIDDEN_ISO")
        .expect("reopened VIEW_HIDDEN_ISO")
        .id;
    assert_eq!(
        reopened_drawing
            .entities()
            .filter(|entity| entity.layer == reopened_visible)
            .count(),
        visible_count
    );
    assert_eq!(
        reopened_drawing
            .entities()
            .filter(|entity| entity.layer == reopened_hidden)
            .count(),
        hidden_count
    );
    assert_eq!(
        reopened_drawing.layer_attributes(reopened_hidden).linetype,
        "DASHED"
    );
    let reopened_layout = reopened_drawing.layout(layout).expect("reopened sheet");
    assert_eq!(reopened_layout.viewports.len(), 2);
    assert!(frozen(&reopened_layout.viewports[0], reopened_visible));
    assert!(frozen(&reopened_layout.viewports[0], reopened_hidden));
    assert!(!frozen(&reopened_layout.viewports[1], reopened_visible));
    assert!(!frozen(&reopened_layout.viewports[1], reopened_hidden));
    assert_record(
        &reopened.application,
        reopened.document_id,
        layout,
        reopened_visible,
        (90.0, center),
    );
}
