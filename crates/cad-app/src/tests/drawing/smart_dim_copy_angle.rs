//! `DRAWSMARTDIM` on two selected copy `LINE`s in the same drawing view: the
//! pair uses that copy layer's viewport for the existing angle (arc + text) or
//! parallel-distance path, measured from the copy's displayed geometry. Mixed
//! model/copy pairs and copies from different view layers are refused with zero
//! writes.

use super::*;
use crate::tests::inquiry::app_from_builder;
use cad_db::Layer;

fn app_with(
    layers: &[(LayerId, &str, bool)],
    entities: Vec<DbEntity>,
) -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name, visible) in layers {
        builder
            .insert_layer(Layer {
                id: *id,
                name: (*name).into(),
                visible: *visible,
            })
            .unwrap();
    }
    for entity in entities {
        builder.insert_entity(entity).unwrap();
    }
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn line3(id: u128, start: (f64, f64, f64), end: (f64, f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: p3(start.0, start.1, start.2),
            end: p3(end.0, end.1, end.2),
        },
        id as i64,
    )
}

/// A 3D model: X line (length 100), Y line (length 60) and Z line (length 20).
fn model_lines() -> Vec<DbEntity> {
    vec![
        line3(10, (-50.0, -30.0, 10.0), (50.0, -30.0, 10.0)),
        line3(11, (-50.0, -30.0, 0.0), (-50.0, 30.0, 0.0)),
        line3(12, (0.0, 0.0, 0.0), (0.0, 0.0, 20.0)),
    ]
}

/// Two model X lines at different Z heights: their FRONT copies are parallel
/// horizontal lines 20 units apart.
fn parallel_front_model() -> Vec<DbEntity> {
    vec![
        line3(10, (-50.0, -30.0, 10.0), (50.0, -30.0, 10.0)),
        line3(11, (-50.0, -30.0, 30.0), (50.0, -30.0, 30.0)),
    ]
}

fn detail_model() -> Vec<DbEntity> {
    vec![
        line3(1, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
        line3(2, (100.0, 0.0, 0.0), (100.0, 60.0, 0.0)),
        line3(3, (100.0, 60.0, 0.0), (0.0, 60.0, 0.0)),
        line3(4, (0.0, 60.0, 0.0), (0.0, 0.0, 0.0)),
        line3(5, (70.0, 35.0, 0.0), (80.0, 35.0, 0.0)),
        line3(6, (80.0, 35.0, 0.0), (80.0, 45.0, 0.0)),
        line3(7, (80.0, 45.0, 0.0), (70.0, 45.0, 0.0)),
        line3(8, (70.0, 45.0, 0.0), (70.0, 35.0, 0.0)),
        line3(9, (0.0, 45.0, 0.0), (100.0, 45.0, 0.0)),
    ]
}

fn command(id: CommandId, payload: CommandPayload) -> Command {
    Command {
        schema_version: 1,
        id,
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload,
    }
}

fn execute(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
) -> CadResult<CommandOutcome> {
    execute_payload(app, session, id, CommandPayload::None)
}

fn execute_payload(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
) -> CadResult<CommandOutcome> {
    app.execute(session, command(id, payload))
}

fn drawview(app: &mut Application, session: &mut SessionState, direction: &str) {
    execute_payload(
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

fn select_many(session: &mut SessionState, entities: &[u128]) {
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

fn drawing(app: &Application) -> &cad_db::DrawingDatabase {
    app.workspace.documents[&DocumentId(1)].drawing.as_ref()
}

fn revision(app: &Application) -> Revision {
    drawing(app).revision()
}

fn entity_count(app: &Application) -> usize {
    drawing(app).entity_count()
}

fn layer_id(app: &Application, name: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name == name)
        .unwrap_or_else(|| panic!("missing layer {name}"))
        .id
}

fn layer_id_prefixed(app: &Application, prefix: &str) -> LayerId {
    drawing(app)
        .layers()
        .find(|layer| layer.name.starts_with(prefix))
        .unwrap_or_else(|| panic!("missing {prefix}* layer"))
        .id
}

fn copy_line_on(app: &Application, layer: LayerId, a: (f64, f64), b: (f64, f64)) -> u128 {
    let close = |point: &Point3, xy: (f64, f64)| {
        (point.x - xy.0).abs() <= 1e-6 && (point.y - xy.1).abs() <= 1e-6 && point.z.abs() <= 1e-6
    };
    drawing(app)
        .entities()
        .find(|entity| {
            entity.layer == layer
                && entity.space == SpaceId::Model
                && match &entity.geometry {
                    SemanticGeometry::Line { start, end } => {
                        (close(start, a) && close(end, b)) || (close(start, b) && close(end, a))
                    }
                    _ => false,
                }
        })
        .unwrap_or_else(|| panic!("missing copy line on layer {} from {a:?} to {b:?}", layer.0))
        .id
        .0
}

fn copy_line(app: &Application, layer_name: &str, a: (f64, f64), b: (f64, f64)) -> u128 {
    copy_line_on(app, layer_id(app, layer_name), a, b)
}

fn paper_texts(app: &Application) -> Vec<String> {
    drawing(app)
        .entities()
        .filter(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

fn viewport_bounds(
    app: &Application,
    session: &SessionState,
    index: usize,
) -> ([f64; 2], [f64; 2]) {
    let SpaceId::Paper(layout) = session.active_space else {
        panic!("the active space must be a paper sheet");
    };
    let row = drawing(app).layout(layout).expect("layout");
    match cad_representation::layout::viewport_transform(&row.viewports[index]) {
        cad_representation::layout::ViewportState::Supported(transform) => {
            let (min, max) = transform.paper_bounds();
            (min, max)
        }
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("viewport {index} must be supported: {}", reason.message)
        }
    }
}

fn assert_inside_viewport(
    app: &Application,
    session: &SessionState,
    outcome: &CommandOutcome,
    index: usize,
) {
    let ([min_x, min_y], [max_x, max_y]) = viewport_bounds(app, session, index);
    for object in &outcome.objects {
        let entity = drawing(app)
            .entity(EntityId(object.0))
            .expect("written entity exists");
        let points: Vec<(f64, f64)> = match &entity.geometry {
            SemanticGeometry::Line { start, end } => {
                vec![(start.x, start.y), (end.x, end.y)]
            }
            SemanticGeometry::Text { position, .. } => vec![(position.x, position.y)],
            SemanticGeometry::Arc {
                center,
                radius,
                start,
                sweep,
                ..
            } => {
                let mut points = vec![(center.x, center.y)];
                for step in 0..=8 {
                    let angle = *start + *sweep * f64::from(step) / 8.0;
                    points.push((
                        center.x + *radius * angle.cos(),
                        center.y + *radius * angle.sin(),
                    ));
                }
                points
            }
            other => panic!("unexpected written geometry: {other:?}"),
        };
        for (x, y) in points {
            assert!(
                x >= min_x - 1e-6 && x <= max_x + 1e-6 && y >= min_y - 1e-6 && y <= max_y + 1e-6,
                "written point ({x}, {y}) must stay inside viewport {index} \
                 [{min_x}, {max_x}] x [{min_y}, {max_y}]"
            );
        }
    }
}

fn viewport_transform(
    app: &Application,
    session: &SessionState,
    index: usize,
) -> cad_representation::layout::ViewportTransform {
    let SpaceId::Paper(layout) = session.active_space else {
        panic!("the active space must be a paper sheet");
    };
    let row = drawing(app).layout(layout).expect("layout");
    match cad_representation::layout::viewport_transform(&row.viewports[index]) {
        cad_representation::layout::ViewportState::Supported(transform) => *transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("viewport {index} must be supported: {}", reason.message)
        }
    }
}

#[test]
fn two_front_copy_lines_use_the_front_viewport_for_angle() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    // FRONT projection maps model (x, y, z) to copy (x, z): the X line becomes
    // the horizontal copy (-50, 10)-(50, 10) and the Z line the vertical copy
    // (0, 0)-(0, 20), perpendicular in the front view.
    let horizontal = copy_line(&app, "VIEW_FRONT", (-50.0, 10.0), (50.0, 10.0));
    let vertical = copy_line(&app, "VIEW_FRONT", (0.0, 0.0), (0.0, 20.0));
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select_many(&mut session, &[horizontal, vertical]);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(outcome.objects.len(), 2, "angle arc and angle text");
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(entity_count(&app), before_entities + 2);
    let texts = paper_texts(&app);
    assert!(
        texts.iter().any(|text| text == "90.00°"),
        "expected 90.00° in {texts:?}"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic.message.contains("measured angle 90.00 degrees"),
        "{}",
        diagnostic.message
    );
    // The arc is centered at the paper image of the copy intersection (0, 10)
    // under the right-band front viewport (index 1), radius 12 mm.
    let transform = viewport_transform(&app, &session, 1);
    let center = transform.model_to_paper(p3(0.0, 10.0, 0.0));
    let arc = drawing(&app)
        .entity(EntityId(outcome.objects[0].0))
        .expect("angle arc exists");
    match &arc.geometry {
        SemanticGeometry::Arc {
            center: c, radius, ..
        } => {
            assert!((c.x - center.x).abs() <= 1e-6, "arc center x {c:?}");
            assert!((c.y - center.y).abs() <= 1e-6, "arc center y {c:?}");
            assert!((c.z).abs() <= 1e-6, "arc center z {c:?}");
            assert!((*radius - 12.0).abs() <= 1e-6, "arc radius {radius}");
        }
        other => panic!("first object must be the angle ARC, got {other:?}"),
    }
    assert_inside_viewport(&app, &session, &outcome, 1);
    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(entity_count(&app), before_entities);
}

#[test]
fn two_front_parallel_copy_lines_use_the_front_viewport() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], parallel_front_model());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let lower = copy_line(&app, "VIEW_FRONT", (-50.0, 10.0), (50.0, 10.0));
    let upper = copy_line(&app, "VIEW_FRONT", (-50.0, 30.0), (50.0, 30.0));
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select_many(&mut session, &[lower, upper]);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(outcome.objects.len(), 4, "dimension line, two ticks, text");
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(entity_count(&app), before_entities + 4);
    let texts = paper_texts(&app);
    assert!(
        texts.iter().any(|text| text == "20.00"),
        "expected 20.00 in {texts:?}"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic
            .message
            .contains("measured distance 20.00 model units between two parallel lines"),
        "{}",
        diagnostic.message
    );
    assert_inside_viewport(&app, &session, &outcome, 1);
    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(entity_count(&app), before_entities);
}

#[test]
fn mixed_model_and_copy_lines_are_refused() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let copy = copy_line(&app, "VIEW_FRONT", (-50.0, 10.0), (50.0, 10.0));
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    for refs in [[10u128, copy], [copy, 10u128]] {
        select_many(&mut session, &refs);
        let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
            .expect_err("a mixed model and copy pair is refused");
        let message = format!("{error}");
        assert!(message.contains("drawsmartdim.not_in_view"), "{message}");
        assert!(
            message.contains("mixed model and copy geometry"),
            "{message}"
        );
        assert_eq!(revision(&app), before_revision);
        assert_eq!(entity_count(&app), before_entities);
    }
}

#[test]
fn two_copy_lines_from_different_view_layers_are_refused() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let top = copy_line(&app, "VIEW_TOP", (-50.0, -30.0), (50.0, -30.0));
    let front = copy_line(&app, "VIEW_FRONT", (-50.0, 10.0), (50.0, 10.0));
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select_many(&mut session, &[top, front]);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("copies from different view layers are refused");
    let message = format!("{error}");
    assert!(message.contains("drawsmartdim.not_in_view"), "{message}");
    assert!(message.contains("copies from different views"), "{message}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), before_entities);
}

#[test]
fn two_detail_copy_lines_use_the_detail_viewport_for_angle() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], detail_model());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_payload(
        &mut app,
        &mut session,
        CommandId::DetailView,
        CommandPayload::DetailView(crate::DetailViewInput::Circle {
            center: [75.0, 40.0],
            radius: 18.0,
            scale: None,
        }),
    )
    .expect("DETAILVIEW");
    let layer = layer_id_prefixed(&app, "DETAIL_");
    let horizontal = copy_line_on(&app, layer, (70.0, 35.0), (80.0, 35.0));
    let vertical = copy_line_on(&app, layer, (80.0, 35.0), (80.0, 45.0));
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select_many(&mut session, &[horizontal, vertical]);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(outcome.objects.len(), 2, "angle arc and angle text");
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(entity_count(&app), before_entities + 2);
    let texts = paper_texts(&app);
    assert!(
        texts.iter().any(|text| text == "90.00°"),
        "expected 90.00° in {texts:?}"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic.message.contains("measured angle 90.00 degrees"),
        "{}",
        diagnostic.message
    );
    assert_inside_viewport(&app, &session, &outcome, 1);
    execute(&mut app, &mut session, CommandId::Undo).expect("undo");
    assert_eq!(entity_count(&app), before_entities);
}
