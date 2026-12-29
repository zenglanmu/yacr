
#[test]
fn model_items_deduplicates_identical_projected_curves_across_types() {
    let entities = vec![
        circle(10, (20.0, 20.0), (0.0, 0.0, 1.0), 5.0),
        circle(11, (20.0, 20.0), (0.0, 0.0, 1.0), 5.0),
        arc(
            12,
            (60.0, 20.0),
            (0.0, 0.0, 1.0),
            8.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
        arc(
            13,
            (60.0, 20.0),
            (0.0, 0.0, 1.0),
            8.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
        ellipse(
            14,
            (40.0, 60.0),
            (0.0, 0.0, 1.0),
            (10.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        ),
        ellipse(
            15,
            (40.0, 60.0),
            (0.0, 0.0, 1.0),
            (10.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        ),
    ];
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("DRAWMODELITEMS on duplicate curves");
    assert_eq!(
        outcome.objects.len(),
        6,
        "three deduplicated curves x two paper entities"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 6
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let mut texts = Vec::new();
    for object in &outcome.objects {
        if let SemanticGeometry::Text { text, .. } =
            &drawing.entity(EntityId(object.0)).expect("object").geometry
        {
            texts.push(text.clone());
        }
    }
    assert_eq!(texts, vec!["Ø10.00", "R8.00", "Ø20.00"]);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 3 dimension(s)"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn model_items_skips_a_curve_whose_centre_is_outside_the_view_and_writes_nothing() {
    let (mut app, mut session) =
        manual_sheet_app(vec![circle(10, (200.0, 200.0), (0.0, 0.0, 1.0), 10.0)]);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("an out-of-view circle leaves no dimension to write");
    assert!(format!("{error}").contains("drawitem.nothing"), "{error}");
    assert!(
        format!("{error}").contains("no visible model geometry to dimension"),
        "{error}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn model_items_skips_off_plane_outside_and_degenerate_curves_but_keeps_the_line() {
    let p = |x: f64, y: f64| p3(x, y, 0.0);
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p(10.0, 10.0),
                end: p(20.0, 10.0),
            },
            10,
        ),
        // Off-plane circle: normal is parallel to X, not ±Z.
        circle(11, (50.0, 50.0), (1.0, 0.0, 0.0), 10.0),
        // Degenerate arc: zero radius.
        arc(
            12,
            (70.0, 20.0),
            (0.0, 0.0, 1.0),
            0.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
        // Ellipse whose centre is inside but positive major endpoint is outside.
        ellipse(
            13,
            (50.0, 50.0),
            (0.0, 0.0, 1.0),
            (60.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        ),
    ];
    let (mut app, mut session) = manual_sheet_app(entities);
    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("the visible line still yields one dimension");
    assert_eq!(outcome.objects.len(), 4, "one linear dimension");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let texts: Vec<String> = outcome
        .objects
        .iter()
        .filter_map(|object| {
            match &drawing
                .entity(EntityId(object.0))
                .expect("the outcome object exists")
                .geometry
            {
                SemanticGeometry::Text { text, .. } => Some(text.clone()),
                _ => None,
            }
        })
        .collect();
    assert_eq!(texts, vec!["10.00"]);
    let paper = paper_texts(&app);
    assert!(!paper.iter().any(|text| text.starts_with('Ø')), "{paper:?}");
    assert!(!paper.iter().any(|text| text.starts_with('R')), "{paper:?}");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 dimension(s)"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn model_items_skips_circles_on_hidden_layers_and_keeps_viewport_frozen_layers() {
    // Hidden layer: layer 1 is invisible, so only the layer-0 line is annotated.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "HIDDEN".into(),
            visible: false,
        })
        .unwrap();
    builder
        .insert_entity(ent(
            10,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(100.0, 0.0, 0.0),
            },
            10,
        ))
        .unwrap();
    let mut hidden = circle(20, (50.0, 30.0), (0.0, 0.0, 1.0), 5.0);
    hidden.layer = LayerId(1);
    builder.insert_entity(hidden).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_hidden = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("DRAWMODELITEMS ignores a hidden-layer circle");
    assert_eq!(outcome.objects.len(), 4, "only the line dimension");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_hidden + 4
    );
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "100.00"), "{texts:?}");
    assert!(!texts.iter().any(|text| text == "Ø10.00"), "{texts:?}");

    // Viewport-frozen model layer: layer 1 stays visible in the layer table,
    // and a viewport freeze only controls sheet display. Model-source
    // visibility ignores it, so the circle is still annotated.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(1), "1")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_entity(ent(
            10,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(100.0, 0.0, 0.0),
            },
            10,
        ))
        .unwrap();
    let mut frozen_circle = circle(20, (50.0, 30.0), (0.0, 0.0, 1.0), 5.0);
    frozen_circle.layer = LayerId(1);
    builder.insert_entity(frozen_circle).unwrap();
    let (mut app, mut session, _) = app_from_builder(builder);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_with(
        &mut app,
        &mut session,
        CommandId::LayVpi,
        CommandPayload::Layout(Box::new(crate::LayoutPayload::FreezeViewportLayersIn {
            layers: vec!["1".into()],
            viewport: 0,
        })),
    )
    .expect("LAYVPI freezes the viewport layer");
    let before_frozen = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("DRAWMODELITEMS keeps a viewport-frozen model layer");
    assert_eq!(outcome.objects.len(), 6, "line (4) + circle (2)");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_frozen + 6
    );
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "100.00"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Ø10.00"), "{texts:?}");
}

#[test]
fn model_items_refuses_more_than_sixty_four_visible_curve_items_without_writing() {
    let entities: Vec<DbEntity> = (0..65)
        .map(|index| {
            circle(
                100 + index as u128,
                (index as f64 * 20.0, 0.0),
                (0.0, 0.0, 1.0),
                5.0,
            )
        })
        .collect();
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("sixty-five visible circles exceed MODEL_ITEM_CAP");
    assert!(format!("{error}").contains("drawitem.cap"), "{error}");
    assert!(
        format!("{error}").contains("more than 64 visible model items"),
        "{error}"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision,
        "the cap refusal writes nothing"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn pure_line_model_items_keep_the_linear_dimension_diagnostic_verbatim() {
    let p = |x: f64, y: f64| p3(x, y, 0.0);
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(100.0, 0.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Line {
                start: p(100.0, 0.0),
                end: p(100.0, 60.0),
            },
            11,
        ),
    ];
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let SpaceId::Paper(layout) = session.active_space else {
        panic!("MAKEDRAWING must activate a paper sheet");
    };
    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("DRAWMODELITEMS on two lines");
    assert_eq!(outcome.objects.len(), 8, "two lines x four paper entities");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert_eq!(
        diagnostic.message,
        format!(
            "DRAWMODELITEMS: wrote 2 linear dimension(s) on layout {} from the visible model \
             lines (static annotations; associative model items are NOT IMPLEMENTED)",
            layout.0
        )
    );
}
