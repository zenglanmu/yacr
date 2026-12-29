
fn model_line_entity(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(a.0, a.1, 0.0),
            end: p3(b.0, b.1, 0.0),
        },
        id as i64,
    )
}

fn app_with(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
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

fn detail_view(app: &mut Application, session: &mut SessionState, cx: f64, cy: f64, r: f64) {
    run(
        app,
        session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [cx, cy],
            radius: r,
            scale: None,
        }),
    )
    .unwrap_or_else(|error| panic!("DETAILVIEW {cx} {cy} {r}: {error}"));
}

fn section_view(app: &mut Application, session: &mut SessionState, start: [f64; 2], end: [f64; 2]) {
    run(
        app,
        session,
        CommandId::SectionView,
        CommandPayload::SectionView(crate::SectionViewInput {
            start,
            end,
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    )
    .unwrap_or_else(|error| panic!("SECTIONVIEW {start:?} {end:?}: {error}"));
}

fn select(session: &mut SessionState, entities: &[u128]) {
    session.selection.replace(
        entities
            .iter()
            .map(|entity| SelectionRef {
                document: DocumentId(1),
                entity: EntityId(*entity),
                instance: InstancePath::default(),
                sub_element: None,
            })
            .collect::<Vec<_>>(),
    );
}

fn active_layout(session: &SessionState) -> cad_domain::LayoutId {
    match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
    }
}

fn viewport_transform(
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

fn layer_id(app: &Application, prefix: &str) -> LayerId {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .find(|layer| layer.name.starts_with(prefix))
        .unwrap_or_else(|| panic!("missing layer {prefix}*"))
        .id
}

fn copy_line_id(app: &Application, prefix: &str) -> u128 {
    let layer = layer_id(app, prefix);
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .find(|entity| {
            entity.layer == layer
                && entity.space == SpaceId::Model
                && matches!(&entity.geometry, SemanticGeometry::Line { .. })
        })
        .unwrap_or_else(|| panic!("missing LINE copy on {prefix}*"))
        .id
        .0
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

fn written_texts(entities: &[DbEntity]) -> Vec<String> {
    let mut texts: Vec<String> = entities
        .iter()
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect();
    texts.sort();
    texts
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

fn written_rows(app: &Application, outcome: &CommandOutcome) -> Vec<String> {
    let mut rows: Vec<String> = written_entities(app, outcome)
        .iter()
        .map(|entity| format!("{:?}:{:?}", entity.space, entity.geometry))
        .collect();
    rows.sort();
    rows
}

fn count_text(texts: &[String], expected: &str) -> usize {
    texts
        .iter()
        .filter(|text| text.as_str() == expected)
        .count()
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

fn assert_has_line(entities: &[DbEntity], a: (f64, f64), b: (f64, f64), context: &str) {
    assert!(
        entities.iter().any(|entity| line_matches(entity, a, b)),
        "{context}: expected dimension line ({a:?})-({b:?})"
    );
}

fn assert_has_text(entities: &[DbEntity], expected: &str, at: (f64, f64), context: &str) {
    let found = entities.iter().any(|entity| match &entity.geometry {
        SemanticGeometry::Text { text, position, .. } => {
            text == expected && close(position.x, at.0) && close(position.y, at.1)
        }
        _ => false,
    });
    assert!(found, "{context}: expected text {expected:?} at {at:?}");
}

/// The paper dimension line and value-text anchor the writer derives from two
/// model-XY endpoints (identity rotation, 6 mm normal offset, 1.6 mm text
/// offset along the same unit normal the first attempt uses; the offset flips
/// only when it leaves the A4 sheet).
fn expected_dimension_line(
    transform: &cad_representation::layout::ViewportTransform,
    start: Point3,
    end: Point3,
) -> ((f64, f64), (f64, f64), (f64, f64)) {
    let a = transform.model_to_paper(Point3 {
        x: start.x,
        y: start.y,
        z: 0.0,
    });
    let b = transform.model_to_paper(Point3 {
        x: end.x,
        y: end.y,
        z: 0.0,
    });
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length = dx.hypot(dy);
    assert!(
        length > 1e-9,
        "the projected fixture line must not be degenerate"
    );
    let (tx, ty) = (-dy / length, dx / length);
    let mut nx = tx * 6.0;
    let mut ny = ty * 6.0;
    let on_sheet = |x: f64, y: f64| (0.0..=297.0).contains(&x) && (0.0..=210.0).contains(&y);
    if !on_sheet(a.x + nx, a.y + ny) || !on_sheet(b.x + nx, b.y + ny) {
        nx = -nx;
        ny = -ny;
    }
    let first = (a.x + nx, a.y + ny);
    let second = (b.x + nx, b.y + ny);
    assert!(
        on_sheet(first.0, first.1) && on_sheet(second.0, second.1),
        "the fixture description line must fit on the A4 sheet"
    );
    let text = (
        (first.0 + second.0) * 0.5 + tx * 1.6,
        (first.1 + second.1) * 0.5 + ty * 1.6,
    );
    (first, second, text)
}

fn assert_inside_viewport(
    points: &[(f64, f64)],
    transform: &cad_representation::layout::ViewportTransform,
    context: &str,
) {
    let ([x0, y0], [x1, y1]) = transform.paper_bounds();
    for (x, y) in points {
        assert!(
            *x >= x0 - 1e-6 && *x <= x1 + 1e-6 && *y >= y0 - 1e-6 && *y <= y1 + 1e-6,
            "{context}: written point ({x}, {y}) outside viewport bounds ({x0}, {y0})-({x1}, {y1})"
        );
    }
}

/// The detail fixture: an outer 100 x 60 rectangle, an inner 10 x 10 rectangle
/// around (75, 40) and a crossing line y = 45. The detail disc (75, 40, 18)
/// covers the inner rectangle and clips the crossing line; only the inner
/// rectangle's four model lines project fully inside the detail viewport.
fn detail_fixture_entities() -> Vec<DbEntity> {
    vec![
        model_line_entity(1, (0.0, 0.0), (100.0, 0.0)),
        model_line_entity(2, (100.0, 0.0), (100.0, 60.0)),
        model_line_entity(3, (100.0, 60.0), (0.0, 60.0)),
        model_line_entity(4, (0.0, 60.0), (0.0, 0.0)),
        model_line_entity(5, (70.0, 35.0), (80.0, 35.0)),
        model_line_entity(6, (80.0, 35.0), (80.0, 45.0)),
        model_line_entity(7, (80.0, 45.0), (70.0, 45.0)),
        model_line_entity(8, (70.0, 45.0), (70.0, 35.0)),
        model_line_entity(9, (0.0, 45.0), (100.0, 45.0)),
    ]
}

fn detail_sheet(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    detail_view(&mut app, &mut session, 75.0, 40.0, 18.0);
    (app, session)
}

/// One box body (0..100, 0..60, 0..40) plus the outer 100 x 60 top rectangle
/// and one model line far above the body at y = 120. The section cut along X
/// fits the body's 100 x 40 XZ extent into the right band, so the y = 120
/// line falls outside the section viewport while the default top band still
/// fits it together with the rest of the model.
fn section_fixture_entities() -> Vec<DbEntity> {
    let mut mesh = Mesh::default();
    for x in [0.0, 100.0] {
        for y in [0.0, 60.0] {
            for z in [0.0, 40.0] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    let body = DbEntity {
        object: DbObject {
            id: ObjectId(10),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(10),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Body3d(Box::new(Body3d {
            kind: BodyKind::Unknown,
            exact: BodyExact::Unavailable {
                reason: "display-only section fixture".into(),
            },
            display: BodyDisplay {
                mesh,
                edges: Vec::new(),
                tolerance: None,
                precision: Precision::Approximate { error_bound: None },
                completeness: Completeness::Partial(vec!["display-only section fixture".into()]),
            },
        })),
        draw_order: 10,
    };
    vec![
        model_line_entity(1, (0.0, 0.0), (100.0, 0.0)),
        model_line_entity(2, (100.0, 0.0), (100.0, 60.0)),
        model_line_entity(3, (100.0, 60.0), (0.0, 60.0)),
        model_line_entity(4, (0.0, 60.0), (0.0, 0.0)),
        model_line_entity(5, (0.0, 120.0), (100.0, 120.0)),
        body,
    ]
}

fn section_sheet(entities: Vec<DbEntity>) -> (Application, SessionState) {
    let (mut app, mut session) = app_with(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    section_view(&mut app, &mut session, [0.0, 30.0], [100.0, 30.0]);
    (app, session)
}

#[test]
fn view_layer_rotation_maps_detail_and_section_to_identity_and_declines_other_layers() {
    let identity = cad_domain::Transform3::identity();
    for name in [
        "VIEW_TOP",
        "DETAIL_1",
        "SECTION_1",
        "DETAIL_ABC",
        "detail_12",
        "section_3",
    ] {
        assert_eq!(
            crate::app_drawing_items_model::view_layer_rotation(name),
            Some(identity),
            "{name} projects through the identity (model XY) frame"
        );
    }
    for name in ["VIEW_CUSTOM", "DETAILMARK_1", "CUTMARK_1", "DETAIL", "0"] {
        assert_eq!(
            crate::app_drawing_items_model::view_layer_rotation(name),
            None,
            "{name} is not a mappable copy layer"
        );
    }
}
