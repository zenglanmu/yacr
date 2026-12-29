
fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

/// Rotate a model point into a `DRAWVIEW` direction's paper frame and drop the
/// depth, the same flattening the projected copy on `VIEW_<direction>` has.
fn view_point(direction: &str, point: Point3) -> Point3 {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    let rotated = rotation.apply_point(point);
    Point3 {
        x: rotated.x,
        y: rotated.y,
        z: 0.0,
    }
}

fn rectangle(id: u128, x0: f64, x1: f64, y0: f64, y1: f64) -> Vec<DbEntity> {
    vec![
        ent(
            id,
            SemanticGeometry::Line {
                start: p(x0, y0),
                end: p(x1, y0),
            },
            id as i64,
        ),
        ent(
            id + 1,
            SemanticGeometry::Line {
                start: p(x1, y0),
                end: p(x1, y1),
            },
            id as i64 + 1,
        ),
        ent(
            id + 2,
            SemanticGeometry::Line {
                start: p(x1, y1),
                end: p(x0, y1),
            },
            id as i64 + 2,
        ),
        ent(
            id + 3,
            SemanticGeometry::Line {
                start: p(x0, y1),
                end: p(x0, y0),
            },
            id as i64 + 3,
        ),
    ]
}

fn app_with(
    layers: &[(LayerId, &str, bool)],
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in layers {
        b.insert_layer(Layer {
            id: *id,
            name: (*name).into(),
            visible: *visible,
        })
        .unwrap();
    }
    for entity in entities {
        b.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

fn run(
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

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    run(app, session, id, CommandPayload::None)
}

fn drawview(app: &mut Application, session: &mut SessionState, direction: &str) {
    run(
        app,
        session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: direction.into(),
            scale: 1.0,
            rotate: None,
            hidden: false,
        }),
    )
    .unwrap_or_else(|error| panic!("DRAWVIEW {direction}: {error}"));
}

fn ref_of(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn select(session: &mut SessionState, entities: &[u128]) {
    session
        .selection
        .replace(entities.iter().map(|id| ref_of(*id)).collect::<Vec<_>>());
}

fn select_refs(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection.replace(refs);
}

fn active_layout(session: &SessionState) -> cad_domain::LayoutId {
    match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
    }
}

fn annotation_texts(app: &Application) -> Vec<String> {
    let mut texts: Vec<String> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)) && entity.draw_order >= 100)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    texts.sort();
    texts
}

fn paper_rows(app: &Application) -> Vec<String> {
    let mut rows: Vec<String> = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .map(|entity| format!("{}:{:?}", entity.layer.0, entity.geometry))
        .collect();
    rows.sort();
    rows
}

fn copy_ids(app: &Application, layer_name: &str) -> Vec<u128> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name == layer_name)
        .unwrap_or_else(|| panic!("missing layer {layer_name}"))
        .id;
    drawing
        .entities()
        .filter(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .map(|entity| entity.id.0)
        .collect()
}

fn copy_id(app: &Application, layer_name: &str) -> u128 {
    copy_ids(app, layer_name)
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("missing {layer_name} copy entity"))
}

fn active_transform(
    app: &Application,
    session: &SessionState,
    index: usize,
) -> cad_representation::layout::ViewportTransform {
    let layout = active_layout(session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let row = drawing.layout(layout).expect("layout");
    match cad_representation::layout::viewport_transform(&row.viewports[index]) {
        cad_representation::layout::ViewportState::Supported(transform) => *transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("viewport {index} must be supported: {}", reason.message)
        }
    }
}

fn written_entities(app: &Application, outcome: &CommandOutcome) -> Vec<DbEntity> {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    outcome
        .objects
        .iter()
        .map(|object| {
            drawing
                .entity(EntityId(object.0))
                .expect("written entity exists")
                .clone()
        })
        .collect()
}

fn written_points(entities: &[DbEntity]) -> Vec<(f64, f64)> {
    entities
        .iter()
        .flat_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                vec![(start.x, start.y), (end.x, end.y)]
            }
            SemanticGeometry::Text { position, .. } => vec![(position.x, position.y)],
            other => panic!("unexpected written geometry: {other:?}"),
        })
        .collect()
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6
}

fn line_matches(entity: &DbEntity, a: (f64, f64), b: (f64, f64)) -> bool {
    let SemanticGeometry::Line { start, end } = &entity.geometry else {
        return false;
    };
    let forward =
        close(start.x, a.0) && close(start.y, a.1) && close(end.x, b.0) && close(end.y, b.1);
    let reverse =
        close(start.x, b.0) && close(start.y, b.1) && close(end.x, a.0) && close(end.y, a.1);
    forward || reverse
}

fn assert_dimension_line(entities: &[DbEntity], a: (f64, f64), b: (f64, f64), context: &str) {
    assert!(
        entities.iter().any(|entity| line_matches(entity, a, b)),
        "{context}: expected dimension line ({a:?})-({b:?})"
    );
}

fn run_front_items(entities: Vec<DbEntity>, selected: &[u128]) -> (Application, CommandOutcome) {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    select(&mut session, selected);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    (app, outcome)
}

fn run_front_items_with_refs(
    entities: Vec<DbEntity>,
    build_refs: impl FnOnce(&Application) -> Vec<SelectionRef>,
) -> (Application, CommandOutcome) {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let refs = build_refs(&app);
    select_refs(&mut session, refs);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    (app, outcome)
}

fn wide_rectangle() -> Vec<DbEntity> {
    rectangle(10, -50.0, 50.0, -30.0, 30.0)
}

#[test]
fn model_items_with_a_selected_front_view_copy_use_the_right_band_viewport() {
    let entities = wide_rectangle();
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities.clone());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let layout = active_layout(&session);
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let row = drawing.layout(layout).expect("layout");
        assert_eq!(row.viewports.len(), 2, "DRAWVIEW FRONT adds the side view");
        assert_eq!(
            row.viewports[0].layer_overrides.get(&LayerId(0)),
            Some(&true),
            "precondition: the top viewport still freezes the model layer"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&LayerId(0)),
            Some(&true),
            "precondition: the front viewport also freezes the model layer"
        );
    }
    let front_copy = copy_id(&app, "VIEW_FRONT");
    select(&mut session, &[front_copy]);
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "under the front rotation the planar rectangle's vertical edges collapse \
         and the two horizontal edges overlap, leaving one linear dimension"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 4
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1),
        "one transaction"
    );

    let written = written_entities(&app, &outcome);
    let points = written_points(&written);
    let front = active_transform(&app, &session, 1);
    let ([rx0, ry0], [rx1, ry1]) = front.paper_bounds();
    for (x, y) in &points {
        assert!(
            *x >= rx0 - 1e-6 && *x <= rx1 + 1e-6 && *y >= ry0 - 1e-6 && *y <= ry1 + 1e-6,
            "written point ({x}, {y}) must stay inside the front viewport clip"
        );
    }
    let left = active_transform(&app, &session, 0).paper_bounds();
    for (x, _) in &points {
        assert!(
            *x > left.1[0],
            "written x {x} must be right of the first view's clip"
        );
    }

    // The first model LINE is (-50,-30)->(50,-30) in the model XY plane; the
    // FRONT rotation maps it to the XZ view plane at model y = 0 and the
    // dimension line sits 6 mm above it in the selected viewport's paper frame.
    let a = front.model_to_paper(view_point("FRONT", p(-50.0, -30.0)));
    let b = front.model_to_paper(view_point("FRONT", p(50.0, -30.0)));
    assert_dimension_line(
        &written,
        (a.x, a.y + 6.0),
        (b.x, b.y + 6.0),
        "front viewport projection",
    );

    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 1 linear dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model lines"),
        "{}",
        diagnostic.message
    );

    // The unselected fallback keeps the top view's identity projection: all
    // four rectangle lines survive there, so only the selected front view
    // collapses to one line.
    let (baseline_app, baseline_outcome) = run_front_items(entities, &[]);
    assert_eq!(baseline_outcome.objects.len(), 16);
    assert_eq!(
        annotation_texts(&app),
        vec!["100.00".to_string()],
        "the front view writes only the surviving horizontal edge's true model length"
    );
    assert_eq!(
        annotation_texts(&baseline_app),
        vec![
            "100.00".to_string(),
            "100.00".to_string(),
            "60.00".to_string(),
            "60.00".to_string()
        ]
    );
    assert!(
        baseline_outcome.diagnostics[0]
            .message
            .contains("wrote 4 linear dimension(s)"),
        "{}",
        baseline_outcome.diagnostics[0].message
    );
}

#[test]
fn top_view_model_and_mixed_view_layer_selections_fall_back_to_the_first_view() {
    let baseline_entities = wide_rectangle();
    let (baseline_app, baseline_outcome) = run_front_items(baseline_entities.clone(), &[]);
    let baseline_rows = paper_rows(&baseline_app);
    let top_copy = copy_id(&baseline_app, "VIEW_TOP");
    let front_copy = copy_id(&baseline_app, "VIEW_FRONT");

    // A copy on the top view's own layer maps to the first viewport, so the
    // result is identical to no selection.
    let (top_app, top_outcome) = run_front_items(baseline_entities.clone(), &[top_copy]);
    assert_eq!(paper_rows(&top_app), baseline_rows);
    assert_eq!(top_outcome.objects.len(), baseline_outcome.objects.len());
    assert_eq!(
        top_outcome.diagnostics[0].message,
        baseline_outcome.diagnostics[0].message
    );

    // Selecting a top-level model entity (layer 0) is not a view copy layer.
    let (model_app, model_outcome) = run_front_items(baseline_entities.clone(), &[10]);
    assert_eq!(paper_rows(&model_app), baseline_rows);
    assert_eq!(model_outcome.objects.len(), baseline_outcome.objects.len());
    assert_eq!(
        model_outcome.diagnostics[0].message,
        baseline_outcome.diagnostics[0].message
    );

    // Two different VIEW_* layers in one selection decline.
    let (mixed_app, mixed_outcome) =
        run_front_items(baseline_entities.clone(), &[top_copy, front_copy]);
    assert_eq!(paper_rows(&mixed_app), baseline_rows);
    assert_eq!(mixed_outcome.objects.len(), baseline_outcome.objects.len());
    assert_eq!(
        mixed_outcome.diagnostics[0].message,
        baseline_outcome.diagnostics[0].message
    );

    // A block-member instance path is not a whole entity reference.
    let (instance_app, instance_outcome) = run_front_items_with_refs(baseline_entities, |app| {
        let mut reference = ref_of(copy_id(app, "VIEW_FRONT"));
        reference.instance = InstancePath(vec![EntityId(10)]);
        vec![reference]
    });
    assert_eq!(paper_rows(&instance_app), baseline_rows);
    assert_eq!(
        instance_outcome.objects.len(),
        baseline_outcome.objects.len()
    );
    assert_eq!(
        instance_outcome.diagnostics[0].message,
        baseline_outcome.diagnostics[0].message
    );
}

#[test]
fn two_copies_on_the_same_view_layer_still_use_that_view_viewport() {
    let entities = wide_rectangle();
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let front_copies = copy_ids(&app, "VIEW_FRONT");
    assert!(
        front_copies.len() >= 2,
        "the front view has several projected line copies"
    );
    select(&mut session, &front_copies[..2]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "the planar rectangle collapses to one front-projected line"
    );
    let written = written_entities(&app, &outcome);
    let points = written_points(&written);
    let front = active_transform(&app, &session, 1);
    let ([rx0, ry0], [rx1, ry1]) = front.paper_bounds();
    for (x, y) in &points {
        assert!(
            *x >= rx0 - 1e-6 && *x <= rx1 + 1e-6 && *y >= ry0 - 1e-6 && *y <= ry1 + 1e-6,
            "written point ({x}, {y}) must stay inside the front viewport clip"
        );
    }
}
