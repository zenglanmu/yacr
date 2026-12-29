
const TAU: f64 = std::f64::consts::TAU;

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

/// A fixed 0..100 × 0..100 paper viewport with the identity model-to-paper
/// transform, for out-of-view and degenerate curve fixtures.
fn manual_sheet_app(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Sheet1".into(),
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
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(b);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    execute_with(app, session, id, CommandPayload::None)
}

fn execute_with(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        },
    )
}

fn paper_viewport(
    app: &Application,
    session: &SessionState,
) -> cad_representation::layout::ViewportTransform {
    let SpaceId::Paper(layout) = session.active_space else {
        panic!("the active space must be a paper sheet");
    };
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let row = drawing.layout(layout).expect("layout");
    let viewport = row.viewports.first().expect("viewport");
    match cad_representation::layout::viewport_transform(viewport) {
        cad_representation::layout::ViewportState::Supported(transform) => *transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("the fixture view must be supported: {}", reason.message)
        }
    }
}

fn paper_texts(app: &Application) -> Vec<String> {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn circle(id: u128, center: (f64, f64), normal: (f64, f64, f64), radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: p3(center.0, center.1, 0.0),
            normal: p3(normal.0, normal.1, normal.2),
            radius,
        },
        id as i64,
    )
}

fn arc(
    id: u128,
    center: (f64, f64),
    normal: (f64, f64, f64),
    radius: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Arc {
            center: p3(center.0, center.1, 0.0),
            normal: p3(normal.0, normal.1, normal.2),
            radius,
            start,
            sweep,
        },
        id as i64,
    )
}

fn ellipse(
    id: u128,
    center: (f64, f64),
    normal: (f64, f64, f64),
    major_axis: (f64, f64, f64),
    ratio: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Ellipse {
            center: p3(center.0, center.1, 0.0),
            normal: p3(normal.0, normal.1, normal.2),
            major_axis: p3(major_axis.0, major_axis.1, major_axis.2),
            ratio,
            start,
            sweep,
        },
        id as i64,
    )
}

/// Assert one single-item curve dimension: leader LINE first (draw order 100),
/// `Ø`/`R` value TEXT second (draw order 101), both on layer 0 in paper space.
fn assert_radial_dimension(
    app: &Application,
    outcome: &CommandOutcome,
    rim: (f64, f64),
    anchor: (f64, f64),
    expected_text: &str,
) {
    assert_eq!(outcome.objects.len(), 2, "leader line and value text");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let first = drawing
        .entity(EntityId(outcome.objects[0].0))
        .expect("the leader line exists");
    let second = drawing
        .entity(EntityId(outcome.objects[1].0))
        .expect("the value text exists");
    match &first.geometry {
        SemanticGeometry::Line { start, end } => {
            assert!((start.x - rim.0).abs() < 1e-6, "{} vs {}", start.x, rim.0);
            assert!((start.y - rim.1).abs() < 1e-6);
            assert!((end.x - anchor.0).abs() < 1e-6);
            assert!((end.y - anchor.1).abs() < 1e-6);
        }
        _ => panic!("the leader line comes first"),
    }
    assert_eq!(first.draw_order, 100);
    assert_eq!(first.layer, LayerId(0));
    assert!(matches!(first.space, SpaceId::Paper(_)));

    match &second.geometry {
        SemanticGeometry::Text {
            text,
            position,
            height,
            ..
        } => {
            assert_eq!(text, expected_text);
            assert!((*height - 3.5).abs() < 1e-9);
            assert!((position.x - anchor.0).abs() < 1e-6);
            assert!((position.y - anchor.1).abs() < 1e-6);
        }
        _ => panic!("the value text comes second"),
    }
    assert_eq!(second.draw_order, 101);
    assert_eq!(second.layer, LayerId(0));
    assert!(matches!(second.space, SpaceId::Paper(_)));
}

#[test]
fn model_items_writes_a_diameter_dimension_for_a_visible_model_circle() {
    let (mut app, mut session) = app_with(vec![circle(10, (50.0, 40.0), (0.0, 0.0, 1.0), 5.0)]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let center = viewport.model_to_paper(p3(50.0, 40.0, 0.0));
    let edge = viewport.model_to_paper(p3(55.0, 40.0, 0.0));
    let paper_radius = (edge.x - center.x).hypot(edge.y - center.y);
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let rim = (
        center.x + paper_radius * diagonal,
        center.y + paper_radius * diagonal,
    );
    let anchor = (rim.0 + 4.0, rim.1 + 4.0);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("DRAWMODELITEMS on a circle");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 2
    );
    assert_radial_dimension(&app, &outcome, rim, anchor, "Ø10.00");
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "Ø10.00"), "{texts:?}");
    assert!(!texts.iter().any(|text| text == "R5.00"), "{texts:?}");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model geometry"),
        "{}",
        diagnostic.message
    );

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "Ø10.00"));
}

#[test]
fn model_items_writes_a_radius_dimension_for_a_visible_model_arc() {
    let (mut app, mut session) = app_with(vec![arc(
        10,
        (50.0, 40.0),
        (0.0, 0.0, 1.0),
        8.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let mid = p3(50.0 + 8.0 * diagonal, 40.0 + 8.0 * diagonal, 0.0);
    let paper_mid = viewport.model_to_paper(mid);
    let anchor = (paper_mid.x + 4.0, paper_mid.y + 4.0);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("DRAWMODELITEMS on an arc");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 2
    );
    assert_radial_dimension(&app, &outcome, (paper_mid.x, paper_mid.y), anchor, "R8.00");
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "R8.00"), "{texts:?}");
    assert!(!texts.iter().any(|text| text == "Ø16.00"), "{texts:?}");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 dimension(s)"),
        "{}",
        diagnostic.message
    );

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn model_items_writes_a_major_diameter_for_a_visible_model_ellipse() {
    let (mut app, mut session) = app_with(vec![ellipse(
        10,
        (50.0, 40.0),
        (0.0, 0.0, 1.0),
        (10.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    )]);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let center = viewport.model_to_paper(p3(50.0, 40.0, 0.0));
    let major_end = viewport.model_to_paper(p3(60.0, 40.0, 0.0));
    let dx = major_end.x - center.x;
    let dy = major_end.y - center.y;
    let length = dx.hypot(dy);
    assert!(length > 1e-9, "the fixture major axis projects to zero");
    let anchor = (
        major_end.x + dx / length * 4.0,
        major_end.y + dy / length * 4.0,
    );
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("DRAWMODELITEMS on an ellipse");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 2
    );
    assert_radial_dimension(&app, &outcome, (major_end.x, major_end.y), anchor, "Ø20.00");
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "Ø20.00"), "{texts:?}");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 dimension(s)"),
        "{}",
        diagnostic.message
    );

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn model_items_processes_mixed_line_circle_arc_and_ellipse_in_model_entity_order() {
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
        circle(11, (50.0, 30.0), (0.0, 0.0, 1.0), 5.0),
        arc(
            12,
            (20.0, 50.0),
            (0.0, 0.0, 1.0),
            8.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
        ellipse(
            13,
            (80.0, 50.0),
            (0.0, 0.0, 1.0),
            (10.0, 0.0, 0.0),
            0.5,
            0.0,
            TAU,
        ),
    ];
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect("DRAWMODELITEMS on mixed geometry");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1),
        "one revision"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 10,
        "line (4) + circle (2) + arc (2) + ellipse (2)"
    );
    assert_eq!(
        outcome.objects.len(),
        10,
        "four dimensions in model entity order"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let expected: Vec<(&str, i64)> = vec![
        ("line", 100),
        ("line", 101),
        ("line", 102),
        ("text", 103),
        ("line", 104),
        ("text", 105),
        ("line", 106),
        ("text", 107),
        ("line", 108),
        ("text", 109),
    ];
    let mut texts: Vec<String> = Vec::new();
    for (index, object) in outcome.objects.iter().enumerate() {
        let entity = drawing
            .entity(EntityId(object.0))
            .expect("the outcome object exists");
        assert_eq!(
            entity.draw_order, expected[index].1,
            "object {index} continues the running draw-order band"
        );
        match &entity.geometry {
            SemanticGeometry::Line { .. } => assert_eq!(expected[index].0, "line"),
            SemanticGeometry::Text { text, .. } => {
                assert_eq!(expected[index].0, "text");
                texts.push(text.clone());
            }
            _ => panic!("unexpected model-item paper geometry"),
        }
        assert_eq!(entity.layer, LayerId(0));
        assert!(matches!(entity.space, SpaceId::Paper(_)));
    }
    assert_eq!(texts, vec!["100.00", "Ø10.00", "R8.00", "Ø20.00"]);
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 4 dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model geometry"),
        "{}",
        diagnostic.message
    );

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.entity_count(), before_entities);
    for object in &outcome.objects {
        assert!(
            drawing.entity(EntityId(object.0)).is_none(),
            "object {} must disappear on undo",
            object.0
        );
    }
}
