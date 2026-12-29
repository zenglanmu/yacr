//! `DRAWSMARTDIM` on a selected drawing-copy geometry row (`VIEW_*`,
//! `SECTION_*`, `DETAIL_*`): the copy layer's viewport projects the copy and
//! the measured value is the copy's displayed geometry (projected line length,
//! copy circle diameter, copy arc radius, copy ellipse major diameter), not the
//! original 3D model measurement. Copy layers without a matching viewport or
//! hidden copy layers keep the existing refusals; the model-entity path is
//! unchanged, and two copy LINEs on the same displayed copy layer take the
//! existing angle/parallel-distance path through that layer's viewport.

use super::*;
use crate::command_payload::DashLayerOps;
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

fn circle(id: u128, center: (f64, f64, f64), normal: (f64, f64, f64), radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: p3(center.0, center.1, center.2),
            normal: p3(normal.0, normal.1, normal.2),
            radius,
        },
        id as i64,
    )
}

fn arc(
    id: u128,
    center: (f64, f64, f64),
    normal: (f64, f64, f64),
    radius: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Arc {
            center: p3(center.0, center.1, center.2),
            normal: p3(normal.0, normal.1, normal.2),
            radius,
            start,
            sweep,
        },
        id as i64,
    )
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

fn select(session: &mut SessionState, entity: u128) {
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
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

fn copy_matching(app: &Application, layer: LayerId, pick: impl Fn(&DbEntity) -> bool) -> u128 {
    drawing(app)
        .entities()
        .find(|entity| entity.layer == layer && entity.space == SpaceId::Model && pick(entity))
        .unwrap_or_else(|| panic!("missing copy on layer {}", layer.0))
        .id
        .0
}

fn copy_line_by_length(app: &Application, layer_name: &str, length: f64) -> u128 {
    let layer = layer_id(app, layer_name);
    copy_matching(app, layer, |entity| match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            let measured = (end.x - start.x)
                .hypot(end.y - start.y)
                .hypot(end.z - start.z);
            (measured - length).abs() <= 1e-6
        }
        _ => false,
    })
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

fn assert_success(
    app: &mut Application,
    session: &mut SessionState,
    copy: u128,
    expected_objects: usize,
    expected_text: &str,
    expected_message: &str,
    viewport_index: usize,
) {
    let before_revision = revision(app);
    let before_entities = entity_count(app);
    select(session, copy);
    let outcome = execute(app, session, CommandId::DrawSmartDim).expect("DRAWSMARTDIM");
    assert_eq!(
        outcome.objects.len(),
        expected_objects,
        "objects for {expected_text}"
    );
    assert_eq!(
        revision(app),
        Revision(before_revision.0 + 1),
        "one transaction for {expected_text}"
    );
    assert_eq!(
        entity_count(app),
        before_entities + expected_objects,
        "only the dimension rows are added for {expected_text}"
    );
    let texts = paper_texts(app);
    assert!(
        texts.iter().any(|text| text == expected_text),
        "expected {expected_text} in {texts:?}"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.smart_dimension");
    assert!(
        diagnostic.message.contains(expected_message),
        "{}",
        diagnostic.message
    );
    assert_inside_viewport(app, session, &outcome, viewport_index);
    // The selected copy row itself is untouched and the dimension undoes.
    assert!(drawing(app).entity(EntityId(copy)).is_some());
    execute(app, session, CommandId::Undo).expect("undo");
    assert_eq!(entity_count(app), before_entities);
}

#[test]
fn front_copy_line_is_measured_by_the_front_view_copy_length() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let copy = copy_line_by_length(&app, "VIEW_FRONT", 100.0);
    assert_success(
        &mut app,
        &mut session,
        copy,
        4,
        "100.00",
        "measured 100.00",
        1,
    );
}

#[test]
fn front_copy_z_line_uses_the_front_viewport() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let copy = copy_line_by_length(&app, "VIEW_FRONT", 20.0);
    assert_success(
        &mut app,
        &mut session,
        copy,
        4,
        "20.00",
        "measured 20.00",
        1,
    );
}

#[test]
fn top_copy_line_uses_the_first_viewport() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let copy = copy_line_by_length(&app, "VIEW_TOP", 100.0);
    assert_success(
        &mut app,
        &mut session,
        copy,
        4,
        "100.00",
        "measured 100.00",
        0,
    );
}

#[test]
fn standard_right_copy_line_uses_the_third_viewport() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "STANDARD");
    let copy = copy_line_by_length(&app, "VIEW_RIGHT", 60.0);
    assert_success(
        &mut app,
        &mut session,
        copy,
        4,
        "60.00",
        "measured 60.00",
        2,
    );
}

#[test]
fn front_copy_circle_and_arc_report_the_copy_geometry() {
    let mut entities = model_lines();
    entities.push(circle(20, (0.0, 0.0, 20.0), (0.0, 1.0, 0.0), 10.0));
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let layer = layer_id(&app, "VIEW_FRONT");
    let copy = copy_matching(&app, layer, |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (radius - 10.0).abs() <= 1e-6
        )
    });
    assert_success(
        &mut app,
        &mut session,
        copy,
        2,
        "Ø20.00",
        "diameter 20.00",
        1,
    );

    let mut entities = model_lines();
    entities.push(arc(
        21,
        (0.0, 0.0, 10.0),
        (0.0, 1.0, 0.0),
        5.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    ));
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let layer = layer_id(&app, "VIEW_FRONT");
    let copy = copy_matching(&app, layer, |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Arc { radius, .. } if (radius - 5.0).abs() <= 1e-6
        )
    });
    assert_success(&mut app, &mut session, copy, 2, "R5.00", "radius 5.00", 1);
}

#[test]
fn iso_copy_ellipse_uses_its_major_axis_and_line_its_projected_length() {
    // An ISO projection of the XY circle (r = 10) is an ELLIPSE whose major
    // semi-axis is still 10, so the copy's major diameter is 20.
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![circle(20, (0.0, 0.0, 0.0), (0.0, 0.0, 1.0), 10.0)],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "ISO");
    let layer = layer_id(&app, "VIEW_ISO");
    let copy = copy_matching(&app, layer, |entity| {
        matches!(&entity.geometry, SemanticGeometry::Ellipse { .. })
    });
    let major = match &drawing(&app)
        .entity(EntityId(copy))
        .expect("ellipse")
        .geometry
    {
        SemanticGeometry::Ellipse { major_axis, .. } => {
            major_axis.x.hypot(major_axis.y).hypot(major_axis.z)
        }
        other => panic!("expected the ISO copy ellipse, got {other:?}"),
    };
    assert!((major - 10.0).abs() <= 1e-6, "major semi-axis {major}");
    assert_success(
        &mut app,
        &mut session,
        copy,
        2,
        "Ø20.00",
        "major diameter 20.00",
        1,
    );

    // The projected X line length is 100 * sqrt(2/3), not the true 100.
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "ISO");
    let projected = 100.0 * (2.0_f64 / 3.0).sqrt();
    let copy = copy_line_by_length(&app, "VIEW_ISO", projected);
    assert_success(
        &mut app,
        &mut session,
        copy,
        4,
        "81.65",
        "measured 81.65",
        1,
    );
}

#[test]
fn hidden_or_unmapped_copy_layers_keep_the_existing_refusals() {
    // A hidden `VIEW_FRONT` layer: the layer table hides the copy even though
    // the front viewport still maps it.
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let copy = copy_line_by_length(&app, "VIEW_FRONT", 100.0);
    execute_payload(
        &mut app,
        &mut session,
        CommandId::SetLayerProperty,
        CommandPayload::DashLayer(DashLayerOps::Off(vec!["VIEW_FRONT".into()])),
    )
    .expect("-LAYER OFF hides VIEW_FRONT");
    assert!(
        !drawing(&app)
            .layer(layer_id(&app, "VIEW_FRONT"))
            .unwrap()
            .visible
    );
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select(&mut session, copy);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a hidden copy layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), before_entities);

    // A manual `VIEW_CUSTOM` layer that no viewport shows.
    let mut entities = model_lines();
    let mut custom = line3(20, (0.0, 0.0, 0.0), (10.0, 0.0, 0.0));
    custom.layer = LayerId(1);
    entities.push(custom);
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true), (LayerId(1), "VIEW_CUSTOM", true)],
        entities,
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select(&mut session, 20);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("an unmapped copy layer is not in view");
    assert!(
        format!("{error}").contains("drawsmartdim.not_in_view"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), before_entities);
}

#[test]
fn paper_rows_keep_the_existing_refusals_and_two_copy_lines_are_dimensioned() {
    // A plain paper row is still not a model row.
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let paper = drawing(&app)
        .entities()
        .find(|entity| matches!(entity.space, SpaceId::Paper(_)))
        .expect("title block paper row")
        .id
        .0;
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select(&mut session, paper);
    let error = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect_err("a paper row is not a model row");
    assert!(
        format!("{error}").contains("drawsmartdim.not_model"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), before_entities);

    // Two selected copy lines on the same displayed `VIEW_FRONT` layer take
    // the angle/parallel path through that layer's viewport: the X copy is
    // horizontal and the Z copy is vertical in the front view, so the acute
    // angle is 90 degrees and the result is one arc plus the angle text.
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], model_lines());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let first = copy_line_by_length(&app, "VIEW_FRONT", 100.0);
    let second = copy_line_by_length(&app, "VIEW_FRONT", 20.0);
    let before_revision = revision(&app);
    let before_entities = entity_count(&app);
    select_many(&mut session, &[first, second]);
    let outcome = execute(&mut app, &mut session, CommandId::DrawSmartDim)
        .expect("two copy lines on the same view layer take the angle path");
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

fn box_body(id: u128) -> DbEntity {
    let mut mesh = Mesh::default();
    for x in [0.0, 100.0] {
        for y in [0.0, 60.0] {
            for z in [0.0, 40.0] {
                mesh.vertices.push(p3(x, y, z));
            }
        }
    }
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDb3dSolid".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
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
        draw_order: id as i64,
    }
}

fn section_model() -> Vec<DbEntity> {
    vec![
        line3(1, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
        line3(2, (100.0, 0.0, 0.0), (100.0, 60.0, 0.0)),
        line3(3, (100.0, 60.0, 0.0), (0.0, 60.0, 0.0)),
        line3(4, (0.0, 60.0, 0.0), (0.0, 0.0, 0.0)),
        box_body(10),
    ]
}

#[test]
fn section_copy_line_uses_the_section_viewport() {
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], section_model());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    execute_payload(
        &mut app,
        &mut session,
        CommandId::SectionView,
        CommandPayload::SectionView(crate::SectionViewInput {
            start: [0.0, 30.0],
            end: [100.0, 30.0],
            hatch_angle_deg: None,
            hatch_scale: None,
            view_scale: None,
            pattern: None,
        }),
    )
    .expect("SECTIONVIEW");
    let layer = layer_id_prefixed(&app, "SECTION_");
    let copy = copy_matching(&app, layer, |entity| match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            (start.x.abs() <= 1e-9
                && start.y.abs() <= 1e-9
                && (end.x - 100.0).abs() <= 1e-9
                && end.y.abs() <= 1e-9)
                || (end.x.abs() <= 1e-9
                    && end.y.abs() <= 1e-9
                    && (start.x - 100.0).abs() <= 1e-9
                    && start.y.abs() <= 1e-9)
        }
        _ => false,
    });
    assert_success(
        &mut app,
        &mut session,
        copy,
        4,
        "100.00",
        "measured 100.00",
        1,
    );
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

#[test]
fn detail_copy_line_uses_the_detail_viewport() {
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
    let copy = copy_matching(&app, layer, |entity| match &entity.geometry {
        SemanticGeometry::Line { start, end } => {
            ((start.x - 70.0).abs() <= 1e-9
                && (start.y - 35.0).abs() <= 1e-9
                && (end.x - 80.0).abs() <= 1e-9
                && (end.y - 35.0).abs() <= 1e-9)
                || ((start.x - 80.0).abs() <= 1e-9
                    && (start.y - 35.0).abs() <= 1e-9
                    && (end.x - 70.0).abs() <= 1e-9
                    && (end.y - 35.0).abs() <= 1e-9)
        }
        _ => false,
    });
    assert_success(
        &mut app,
        &mut session,
        copy,
        4,
        "10.00",
        "measured 10.00",
        1,
    );
}
