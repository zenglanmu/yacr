
fn rectangle(id: u128) -> Vec<DbEntity> {
    let p = |x: f64, y: f64| p3(x, y, 0.0);
    vec![
        ent(
            id,
            SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(100.0, 0.0),
            },
            id as i64,
        ),
        ent(
            id + 1,
            SemanticGeometry::Line {
                start: p(100.0, 0.0),
                end: p(100.0, 60.0),
            },
            id as i64 + 1,
        ),
        ent(
            id + 2,
            SemanticGeometry::Line {
                start: p(100.0, 60.0),
                end: p(0.0, 60.0),
            },
            id as i64 + 2,
        ),
        ent(
            id + 3,
            SemanticGeometry::Line {
                start: p(0.0, 60.0),
                end: p(0.0, 0.0),
            },
            id as i64 + 3,
        ),
    ]
}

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

fn select(session: &mut SessionState, entity: u128) {
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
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

#[test]
fn smart_dim_writes_a_linear_dimension_for_the_selected_line_and_undoes() {
    let (mut app, mut session) = app_with(rectangle(10));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 10);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(
        outcome.objects.len(),
        4,
        "dimension line, two ticks, value text"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before.0 + 1)
    );
    let texts = paper_texts(&app);
    assert_eq!(
        texts
            .iter()
            .filter(|text| text.parse::<f64>().is_ok())
            .count(),
        1
    );
    assert!(texts.iter().any(|text| text == "100.00"), "{texts:?}");
    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
}

#[test]
fn smart_dim_writes_a_diameter_dimension_for_the_selected_circle_and_undoes() {
    let mut entities = rectangle(10);
    entities.push(circle(20, (60.0, 35.0), (0.0, 0.0, 1.0), 20.0));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    let center = viewport.model_to_paper(p3(60.0, 35.0, 0.0));
    let edge = viewport.model_to_paper(p3(80.0, 35.0, 0.0));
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

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(outcome.objects.len(), 2, "leader line and diameter text");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let mut saw_text = false;
    let mut saw_line = false;
    for entity in drawing.entities() {
        if !outcome.objects.iter().any(|object| object.0 == entity.id.0) {
            continue;
        }
        match &entity.geometry {
            SemanticGeometry::Text {
                text,
                position,
                height,
                ..
            } => {
                assert_eq!(text, "Ø40.00");
                assert!((*height - 3.5).abs() < 1e-9);
                assert!(
                    (position.x - anchor.0).abs() < 1e-6,
                    "{} vs {}",
                    position.x,
                    anchor.0
                );
                assert!((position.y - anchor.1).abs() < 1e-6);
                assert_eq!(entity.draw_order, 101);
                saw_text = true;
            }
            SemanticGeometry::Line { start, end } => {
                assert!((start.x - rim.0).abs() < 1e-6);
                assert!((start.y - rim.1).abs() < 1e-6);
                assert!((end.x - anchor.0).abs() < 1e-6);
                assert!((end.y - anchor.1).abs() < 1e-6);
                assert_eq!(entity.draw_order, 100);
                saw_line = true;
            }
            _ => panic!("unexpected dimension geometry"),
        }
        assert_eq!(entity.layer, LayerId(0));
        assert!(matches!(entity.space, SpaceId::Paper(_)));
    }
    assert!(saw_text && saw_line);
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "Ø40.00"), "{texts:?}");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic.message.contains("diameter 40.00"),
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
    assert!(!paper_texts(&app).iter().any(|text| text == "Ø40.00"));
}

#[test]
fn smart_dim_writes_a_radius_dimension_for_the_selected_arc_and_undoes() {
    let mut entities = rectangle(10);
    entities.push(arc(
        20,
        (60.0, 35.0),
        (0.0, 0.0, 1.0),
        20.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    ));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let viewport = paper_viewport(&app, &session);
    // Mid angle = 0 + (π/2)/2 = π/4 for a +Z arc.
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let mid = p3(60.0 + 20.0 * diagonal, 35.0 + 20.0 * diagonal, 0.0);
    let paper_mid = viewport.model_to_paper(mid);
    let anchor = (paper_mid.x + 4.0, paper_mid.y + 4.0);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(outcome.objects.len(), 2, "leader line and radius text");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let mut saw_text = false;
    let mut saw_line = false;
    for entity in drawing.entities() {
        if !outcome.objects.iter().any(|object| object.0 == entity.id.0) {
            continue;
        }
        match &entity.geometry {
            SemanticGeometry::Text {
                text,
                position,
                height,
                ..
            } => {
                assert_eq!(text, "R20.00");
                assert!((*height - 3.5).abs() < 1e-9);
                assert!(
                    (position.x - anchor.0).abs() < 1e-6,
                    "{} vs {}",
                    position.x,
                    anchor.0
                );
                assert!((position.y - anchor.1).abs() < 1e-6);
                assert_eq!(entity.draw_order, 101);
                saw_text = true;
            }
            SemanticGeometry::Line { start, end } => {
                assert!((start.x - paper_mid.x).abs() < 1e-6);
                assert!((start.y - paper_mid.y).abs() < 1e-6);
                assert!((end.x - anchor.0).abs() < 1e-6);
                assert!((end.y - anchor.1).abs() < 1e-6);
                assert_eq!(entity.draw_order, 100);
                saw_line = true;
            }
            _ => panic!("unexpected dimension geometry"),
        }
        assert_eq!(entity.layer, LayerId(0));
        assert!(matches!(entity.space, SpaceId::Paper(_)));
    }
    assert!(saw_text && saw_line);
    let texts = paper_texts(&app);
    assert!(texts.iter().any(|text| text == "R20.00"), "{texts:?}");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic.message.contains("radius 20.00"),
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
    assert!(!paper_texts(&app).iter().any(|text| text == "R20.00"));
}

#[test]
fn smart_dim_projects_arc_midpoints_for_other_sweeps_and_negative_normals() {
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let cases: [(f64, f64, f64, f64, f64, f64); 2] = [
        // start = π, sweep = π for +Z → mid angle 3π/2 → the bottom of the arc.
        (
            60.0,
            35.0,
            std::f64::consts::PI,
            std::f64::consts::PI,
            60.0,
            35.0 - 20.0,
        ),
        // start = 0, sweep = π/2 for −Z: counter-clockwise around −Z mirrors X,
        // so the mid angle π/4 lands on (−cos, +sin) of the centre.
        (
            60.0,
            35.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
            60.0 - 20.0 * diagonal,
            35.0 + 20.0 * diagonal,
        ),
    ];
    for (index, (cx, cy, start, sweep, mid_x, mid_y)) in cases.into_iter().enumerate() {
        let normal = if index == 0 {
            (0.0, 0.0, 1.0)
        } else {
            (0.0, 0.0, -1.0)
        };
        let mut entities = rectangle(10);
        entities.push(arc(20, (cx, cy), normal, 20.0, start, sweep));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let viewport = paper_viewport(&app, &session);
        let paper_mid = viewport.model_to_paper(p3(mid_x, mid_y, 0.0));
        let anchor = (paper_mid.x + 4.0, paper_mid.y + 4.0);
        let outcome =
            execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
        assert_eq!(outcome.objects.len(), 2, "case {index}");
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let mut saw_text = false;
        let mut saw_line = false;
        for entity in drawing.entities() {
            if !outcome.objects.iter().any(|object| object.0 == entity.id.0) {
                continue;
            }
            match &entity.geometry {
                SemanticGeometry::Text { text, position, .. } => {
                    assert_eq!(text, "R20.00", "case {index}");
                    assert!((position.x - anchor.0).abs() < 1e-6, "case {index}");
                    assert!((position.y - anchor.1).abs() < 1e-6, "case {index}");
                    saw_text = true;
                }
                SemanticGeometry::Line { start, end } => {
                    assert!((start.x - paper_mid.x).abs() < 1e-6, "case {index}");
                    assert!((start.y - paper_mid.y).abs() < 1e-6, "case {index}");
                    assert!((end.x - anchor.0).abs() < 1e-6, "case {index}");
                    assert!((end.y - anchor.1).abs() < 1e-6, "case {index}");
                    saw_line = true;
                }
                _ => panic!("unexpected dimension geometry"),
            }
        }
        assert!(saw_text && saw_line, "case {index}");
    }
}

#[test]
fn smart_dim_refuses_an_arc_off_the_view_plane() {
    let mut entities = rectangle(10);
    entities.push(arc(20, (60.0, 35.0), (1.0, 0.0, 0.0), 20.0, 0.0, 1.0));
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an off-plane arc does not face the view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );
}

#[test]
fn smart_dim_refuses_a_degenerate_arc() {
    let cases = [
        (0.0, 1.0),
        (f64::NAN, 1.0),
        (f64::INFINITY, 1.0),
        (20.0, 0.0),
        (20.0, f64::NAN),
    ];
    for (radius, sweep) in cases {
        let mut entities = rectangle(10);
        entities.push(arc(20, (60.0, 35.0), (0.0, 0.0, 1.0), radius, 0.0, sweep));
        let (mut app, mut session) = app_with(entities);
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        select(&mut session, 20);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a zero or non-finite radius/sweep is degenerate");
        assert!(
            format!("{error}").contains("drawsmartdim.degenerate"),
            "radius {radius}, sweep {sweep}: {error}"
        );
    }
}
