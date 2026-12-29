
#[test]
fn detailview_on_a3_uses_the_larger_right_column() {
    let left_max = a3_left_max();
    let right_min = left_max + 10.0;
    let mut entities = rectangle_entities();
    for (id, a, b) in [
        (14u128, (60.0, 40.0), (90.0, 40.0)),
        (15, (75.0, 30.0), (75.0, 50.0)),
    ] {
        entities.push(ent(
            id,
            SemanticGeometry::Line {
                start: p3(a.0, a.1, 0.0),
                end: p3(b.0, b.1, 0.0),
            },
            id as i64,
        ));
    }

    let detail = |app: &mut Application, session: &mut SessionState| {
        run(
            app,
            session,
            CommandId::DetailView,
            CommandPayload::DetailView(crate::DetailViewInput::Circle {
                center: [75.0, 40.0],
                radius: 18.0,
                scale: None,
            }),
        )
        .expect("DETAILVIEW A3");
    };

    // Single view: the detail fills the whole right band.
    let (mut app, mut session) = sheet_app(entities.clone());
    make_sheet(&mut app, &mut session, Some(crate::SheetFormat::A3));
    detail(&mut app, &mut session);
    let layout = only_layout(&app);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layout(layout).expect("sheet");
    assert_eq!(sheet.viewports.len(), 2);
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((30.0, 60.0), (left_max, 277.0))
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((right_min, 60.0), (400.0, 277.0))
    );
    let label = drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } if text == "DETAIL A" => Some(*position),
            _ => None,
        })
        .expect("detail label");
    assert_close(label.x, left_max + 14.0, "detail label x");
    assert_close(label.y, 52.0, "detail label y");

    // A second view keeps the larger upper band; the detail takes the lower one.
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session, Some(crate::SheetFormat::A3));
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("side view A3");
    detail(&mut app, &mut session);
    let layout = only_layout(&app);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layout(layout).expect("sheet");
    assert_eq!(sheet.viewports.len(), 3);
    let second_bottom = 60.0 + 217.0 * 60.0 / 130.0;
    let second_top = 60.0 + 217.0 * 68.0 / 130.0;
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((right_min, second_top), (400.0, 277.0)),
        "the existing second view keeps the larger upper band"
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[2].clip),
        ((right_min, 60.0), (400.0, second_bottom)),
        "the detail takes the larger lower band"
    );
}

#[test]
fn smart_dim_and_model_items_on_a3_accept_projected_lines_outside_the_a4_region() {
    let (mut app, mut session) = sheet_app(rectangle_entities());
    make_sheet(&mut app, &mut session, Some(crate::SheetFormat::A3));
    // On A3 the 100 mm model spans roughly 325 mm of paper, so the bottom line
    // projects past the old A4 right edge (x = 277). The stored A3 viewport
    // bounds accept it, while a stale A4 constant would refuse it.
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(10),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
    )
    .expect("DRAWSMARTDIM on A3");
    assert_eq!(outcome.objects.len(), 4, "dimension line, two ticks, text");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let paper_numeric = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(only_layout(&app)))
        .filter(|entity| {
            matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text.parse::<f64>().is_ok())
        })
        .count();
    assert_eq!(paper_numeric, 1);

    session.selection.replace(Vec::new());
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawModelItems,
        CommandPayload::None,
    )
    .expect("DRAWMODELITEMS on A3");
    assert_eq!(outcome.objects.len(), 16, "four lines x four rows");
    let layout = only_layout(&app);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let paper_numeric = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        .filter(|entity| {
            matches!(&entity.geometry, SemanticGeometry::Text { text, .. } if text.parse::<f64>().is_ok())
        })
        .count();
    assert_eq!(paper_numeric, 5, "one smart dim + four model items");
    let max_paper_x = drawing
        .entities()
        .filter(|entity| entity.space == SpaceId::Paper(layout))
        // Title-block/view-frame rows use orders 0..=16; the two dimension
        // commands start their paper rows at 100.
        .filter(|entity| entity.draw_order >= 100)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some(start.x.max(end.x)),
            _ => None,
        })
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        max_paper_x > 297.0 && max_paper_x <= 420.0,
        "a model item dimension sits on the A3 sheet beyond the old A4 width: {max_paper_x}"
    );
}

#[test]
fn a_frame_less_manual_layout_falls_back_to_a4_sheet_size_and_region() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in box_wireframe() {
        builder.insert_entity(entity).unwrap();
    }
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Manual".into(),
            viewports: vec![PaperViewport {
                clip: vec![
                    p3(0.0, 0.0, 0.0),
                    p3(100.0, 0.0, 0.0),
                    p3(100.0, 100.0, 0.0),
                    p3(0.0, 100.0, 0.0),
                ],
                model_to_paper: Transform3::identity(),
                completeness: Completeness::Complete,
                layer_overrides: std::collections::BTreeMap::new(),
                frame: None,
                source_handle: None,
                locked: false,
                hide_plot: false,
                off: false,
            }],
        })
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LayoutId(1));
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(
        crate::app_drawing_sheet::sheet_size(&drawing, LayoutId(1)),
        (297.0, 210.0),
        "no frame falls back to the A4 sheet size"
    );
    assert_eq!(
        crate::app_drawing_sheet::view_region(297.0, 210.0),
        ((30.0, 60.0), (277.0, 190.0)),
        "and to the A4 view region"
    );
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW on a frame-less layout");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let sheet = drawing.layout(LayoutId(1)).expect("sheet");
    assert_eq!(sheet.viewports.len(), 2);
    assert_eq!(
        clip_bounds(&sheet.viewports[0].clip),
        ((30.0, 60.0), (150.0, 190.0)),
        "fallback viewports use the A4 left band"
    );
    assert_eq!(
        clip_bounds(&sheet.viewports[1].clip),
        ((160.0, 60.0), (277.0, 190.0)),
        "fallback viewports use the A4 right band"
    );
}
