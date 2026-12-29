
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

fn model_line(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(a.0, a.1, 0.0),
            end: p3(b.0, b.1, 0.0),
        },
        id as i64,
    )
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

/// A sheet with one identity-transform viewport whose clip is 0..100, so model
/// and paper coordinates coincide and an out-of-view endpoint is easy to name.
fn app_with_identity_view(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layout(Layout {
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
        builder.insert_entity(entity).unwrap();
    }
    let (app, mut session, _) = app_from_builder(builder);
    session.active_space = SpaceId::Paper(LayoutId(1));
    (app, session)
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::None,
        },
    )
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

fn select_ref(document: DocumentId, entity: u128) -> SelectionRef {
    SelectionRef {
        document,
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select_refs(session: &mut SessionState, entities: &[u128]) {
    session.selection.replace(
        entities
            .iter()
            .map(|entity| select_ref(DocumentId(1), *entity))
            .collect::<Vec<_>>(),
    );
}

fn active_layout(session: &SessionState) -> LayoutId {
    match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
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

fn paper_viewport(
    app: &Application,
    session: &SessionState,
) -> cad_representation::layout::ViewportTransform {
    let layout = active_layout(session);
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

fn entity_object(app: &Application, id: u128) -> &DbEntity {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .find(|entity| entity.id.0 == id)
        .expect("outcome entity must exist in the drawing")
}

fn close(actual: f64, expected: f64, what: &str) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{what}: {actual} vs {expected}"
    );
}

/// Assert the two entities of an angle dimension: `outcome.objects` is
/// `[arc id, text id]`, the arc is centered at the paper line intersection with
/// radius 12 mm and draw order 100, the text sits 15 mm from the center along
/// the arc mid angle at height 3.5 with draw order 101.
fn assert_angle_outcome(
    app: &Application,
    outcome: &CommandOutcome,
    layout: LayoutId,
    center: (f64, f64),
    start: f64,
    sweep: f64,
    expected_text: &str,
) {
    assert_eq!(outcome.objects.len(), 2, "angle arc and angle text");
    let arc_entity = entity_object(app, outcome.objects[0].0);
    match &arc_entity.geometry {
        SemanticGeometry::Arc {
            center: c,
            normal,
            radius,
            start: s,
            sweep: sw,
        } => {
            close(c.x, center.0, "arc center x");
            close(c.y, center.1, "arc center y");
            close(c.z, 0.0, "arc center z");
            close(normal.x, 0.0, "arc normal x");
            close(normal.y, 0.0, "arc normal y");
            close(normal.z, 1.0, "arc normal z");
            close(*radius, 12.0, "arc radius");
            close(*s, start, "arc start");
            close(*sw, sweep, "arc sweep");
        }
        _ => panic!("first outcome object must be the angle ARC"),
    }
    assert_eq!(arc_entity.draw_order, 100);
    assert_eq!(arc_entity.layer, LayerId(0));
    assert_eq!(arc_entity.space, SpaceId::Paper(layout));

    let text_entity = entity_object(app, outcome.objects[1].0);
    match &text_entity.geometry {
        SemanticGeometry::Text {
            text,
            position,
            height,
            ..
        } => {
            assert_eq!(text, expected_text);
            close(*height, 3.5, "text height");
            let mid = start + sweep / 2.0;
            close(position.x, center.0 + 15.0 * mid.cos(), "text x");
            close(position.y, center.1 + 15.0 * mid.sin(), "text y");
            close(position.z, 0.0, "text z");
        }
        _ => panic!("second outcome object must be the angle TEXT"),
    }
    assert_eq!(text_entity.draw_order, 101);
    assert_eq!(text_entity.layer, LayerId(0));
    assert_eq!(text_entity.space, SpaceId::Paper(layout));

    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
}

#[test]
fn smart_dim_angle_writes_a_right_angle_arc_and_text_and_undoes() {
    let (mut app, mut session) = app_with(rectangle(10));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    // Rectangle line 10 runs along +X from (0,0) to (100,0); line 11 runs along
    // +Y from (100,0) to (100,60). They meet at the shared model endpoint.
    select_refs(&mut session, &[10, 11]);
    let pivot = viewport.model_to_paper(p3(100.0, 0.0, 0.0));
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1)
    );
    assert_angle_outcome(
        &app,
        &outcome,
        layout,
        (pivot.x, pivot.y),
        0.0,
        std::f64::consts::FRAC_PI_2,
        "90.00°",
    );
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 90.00 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert!(paper_texts(&app).iter().any(|text| text == "90.00°"));

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "90.00°"));
}

/// Two crossing lines: a horizontal line and a line through (40,10) at
/// `degrees`, both directions starting from the first line's +X direction.
fn crossing_lines(degrees: f64) -> Vec<DbEntity> {
    let mut entities = rectangle(10);
    entities.push(model_line(30, (10.0, 10.0), (70.0, 10.0)));
    let direction = (degrees.to_radians().cos(), degrees.to_radians().sin());
    let pivot = (40.0, 10.0);
    let a = (pivot.0 - 10.0 * direction.0, pivot.1 - 10.0 * direction.1);
    let b = (pivot.0 + 10.0 * direction.0, pivot.1 + 10.0 * direction.1);
    entities.push(model_line(31, a, b));
    entities
}

#[test]
fn smart_dim_angle_writes_thirty_degrees_for_crossing_lines() {
    let (mut app, mut session) = app_with(crossing_lines(30.0));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    select_refs(&mut session, &[30, 31]);
    let pivot = viewport.model_to_paper(p3(40.0, 10.0, 0.0));
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_angle_outcome(
        &app,
        &outcome,
        layout,
        (pivot.x, pivot.y),
        0.0,
        std::f64::consts::FRAC_PI_6,
        "30.00°",
    );
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 30.00 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "30.00°"));
}

#[test]
fn smart_dim_angle_takes_the_acute_sector_when_the_line_directions_are_obtuse() {
    // The second line points at 150° from the first line's +X direction; the
    // raw dot product is negative, so the second ray is flipped and the arc
    // sweeps the 30° acute sector below the horizontal line.
    let (mut app, mut session) = app_with(crossing_lines(150.0));
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let viewport = paper_viewport(&app, &session);
    let layout = active_layout(&session);
    select_refs(&mut session, &[30, 31]);
    let pivot = viewport.model_to_paper(p3(40.0, 10.0, 0.0));
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();

    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_angle_outcome(
        &app,
        &outcome,
        layout,
        (pivot.x, pivot.y),
        0.0,
        -std::f64::consts::FRAC_PI_6,
        "30.00°",
    );
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("angle 30.00 degrees"),
        "{}",
        outcome.diagnostics[0].message
    );

    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities
    );
    assert!(!paper_texts(&app).iter().any(|text| text == "30.00°"));
}
