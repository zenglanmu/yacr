//! `DRAWMODELITEMS` with a `DETAIL_*` or `SECTION_*` copy-layer selection:
//! the selected copy layer picks the matching detail/section viewport
//! (transform and clip) and projects the top model geometry with the identity
//! (model XY) rotation those copies were written in. `VIEW_*` directions keep
//! their existing rotation rules; model and mixed selections still fall back
//! to the first supported viewport.

use super::*;
use crate::tests::inquiry::app_from_builder;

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

fn section_view(
    app: &mut Application,
    session: &mut SessionState,
    start: [f64; 2],
    end: [f64; 2],
) {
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
    texts.iter().filter(|text| text.as_str() == expected).count()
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
    assert!(length > 1e-9, "the projected fixture line must not be degenerate");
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

#[test]
fn model_items_with_a_selected_detail_copy_use_the_detail_viewport_clip() {
    let entities = detail_fixture_entities();
    let (mut app, mut session) = detail_sheet(entities.clone());
    let detail_layer = layer_id(&app, "DETAIL_");
    let layout = active_layout(&session);
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let row = drawing.layout(layout).expect("layout");
        assert_eq!(row.viewports.len(), 2, "MAKEDRAWING + DETAILVIEW");
        assert_eq!(
            row.viewports[0].layer_overrides.get(&detail_layer),
            Some(&true),
            "precondition: the parent viewport freezes the detail copy layer"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&detail_layer),
            None,
            "precondition: the detail viewport is the one showing DETAIL_*"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&LayerId(0)),
            Some(&true),
            "precondition: the detail viewport freezes the model layer"
        );
    }
    let copy = copy_line_id(&app, "DETAIL_");
    select(&mut session, &[copy]);
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        16,
        "the four inner-rectangle lines x four rows"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_count + 16
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1),
        "one transaction"
    );

    let written = written_entities(&app, &outcome);
    let texts = written_texts(&written);
    assert_eq!(texts.len(), 4, "one value text per visible model line");
    for text in &texts {
        assert_eq!(text, "10.00", "inner rectangle true model length");
    }
    let detail = viewport_transform(&app, &session, 1);
    let points = written_points(&written);
    assert_inside_viewport(&points, &detail, "detail viewport clip");
    let left = viewport_transform(&app, &session, 0).paper_bounds();
    for (x, _) in &points {
        assert!(
            *x > left.1[0] + 1e-9,
            "written x {x} must be right of the parent view's clip"
        );
    }
    let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line(
        &detail,
        p3(70.0, 35.0, 0.0),
        p3(80.0, 35.0, 0.0),
    );
    assert_has_line(
        &written,
        (ax, ay),
        (bx, by),
        "inner bottom edge projected through the detail viewport",
    );
    assert_has_text(&written, "10.00", (tx, ty), "detail value anchor");

    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 4 linear dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model lines"),
        "{}",
        diagnostic.message
    );

    // Without a selection the first (parent) viewport covers the whole model:
    // the outer rectangle, the inner rectangle and the crossing line all fit
    // its left band, so nine lines are dimensioned.
    let (mut base_app, mut base_session) = detail_sheet(entities);
    let baseline = execute(
        &mut base_app,
        &mut base_session,
        CommandId::DrawModelItems,
    )
    .expect("baseline DRAWMODELITEMS");
    assert_eq!(
        baseline.objects.len(),
        36,
        "nine model lines x four rows under the first viewport"
    );
    let base_written = written_entities(&base_app, &baseline);
    let base_texts = written_texts(&base_written);
    assert_eq!(base_texts.len(), 9);
    assert_eq!(count_text(&base_texts, "10.00"), 4);
    assert_eq!(count_text(&base_texts, "100.00"), 3);
    assert_eq!(count_text(&base_texts, "60.00"), 2);
    assert!(
        baseline.diagnostics[0]
            .message
            .contains("wrote 9 linear dimension(s)"),
        "{}",
        baseline.diagnostics[0].message
    );
}

#[test]
fn model_items_with_a_selected_section_copy_use_the_section_viewport_projection() {
    let entities = section_fixture_entities();
    let (mut app, mut session) = section_sheet(entities.clone());
    let section_layer = layer_id(&app, "SECTION_");
    let layout = active_layout(&session);
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let row = drawing.layout(layout).expect("layout");
        assert_eq!(row.viewports.len(), 2, "MAKEDRAWING + SECTIONVIEW");
        assert_eq!(
            row.viewports[0].layer_overrides.get(&section_layer),
            Some(&true),
            "precondition: the parent viewport freezes the section copy layer"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&section_layer),
            None,
            "precondition: the section viewport is the one showing SECTION_*"
        );
        assert_eq!(
            row.viewports[1].layer_overrides.get(&LayerId(0)),
            Some(&true),
            "precondition: the section viewport freezes the model layer"
        );
    }
    let copy = copy_line_id(&app, "SECTION_");
    select(&mut session, &[copy]);
    let before_count = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        16,
        "the four body-height rectangle lines x four rows; the y = 120 line \
         lies above the section viewport clip"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_count + 16
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        Revision(before_revision.0 + 1),
        "one transaction"
    );
    let written = written_entities(&app, &outcome);
    let texts = written_texts(&written);
    assert_eq!(texts.len(), 4);
    assert_eq!(count_text(&texts, "100.00"), 2);
    assert_eq!(count_text(&texts, "60.00"), 2);
    let section = viewport_transform(&app, &session, 1);
    let points = written_points(&written);
    assert_inside_viewport(&points, &section, "section viewport clip");
    let left = viewport_transform(&app, &session, 0).paper_bounds();
    for (x, _) in &points {
        assert!(
            *x > left.1[0] + 1e-9,
            "written x {x} must be right of the parent view's clip"
        );
    }
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line(&section, p3(0.0, 0.0, 0.0), p3(100.0, 0.0, 0.0));
    assert_has_line(
        &written,
        (ax, ay),
        (bx, by),
        "bottom model edge projected through the section viewport",
    );
    assert_has_text(&written, "100.00", (tx, ty), "section value anchor");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 4 linear dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model lines"),
        "{}",
        diagnostic.message
    );

    // Without a selection the default first viewport fits the whole model
    // bounds, including the y = 120 line: all five lines are dimensioned.
    let (mut base_app, mut base_session) = section_sheet(entities);
    let baseline = execute(
        &mut base_app,
        &mut base_session,
        CommandId::DrawModelItems,
    )
    .expect("baseline DRAWMODELITEMS");
    assert_eq!(
        baseline.objects.len(),
        20,
        "five model lines x four rows under the first viewport"
    );
    let base_written = written_entities(&base_app, &baseline);
    let base_texts = written_texts(&base_written);
    assert_eq!(base_texts.len(), 5);
    assert_eq!(count_text(&base_texts, "100.00"), 3);
    assert_eq!(count_text(&base_texts, "60.00"), 2);
    assert!(
        baseline.diagnostics[0]
            .message
            .contains("wrote 5 linear dimension(s)"),
        "{}",
        baseline.diagnostics[0].message
    );
}

#[test]
fn detail_copy_selection_falls_back_for_model_or_mixed_selection() {
    let entities = detail_fixture_entities();
    let (mut base_app, mut base_session) = detail_sheet(entities.clone());
    let baseline = execute(
        &mut base_app,
        &mut base_session,
        CommandId::DrawModelItems,
    )
    .expect("baseline DRAWMODELITEMS");
    assert_eq!(baseline.objects.len(), 36);
    let baseline_rows = written_rows(&base_app, &baseline);

    // A top-level model entity selection keeps the first-view behavior.
    let (mut model_app, mut model_session) = detail_sheet(entities.clone());
    select(&mut model_session, &[1]);
    let model_outcome = execute(
        &mut model_app,
        &mut model_session,
        CommandId::DrawModelItems,
    )
    .expect("model selection DRAWMODELITEMS");
    assert_eq!(model_outcome.objects.len(), 36);
    assert_eq!(written_rows(&model_app, &model_outcome), baseline_rows);
    assert_eq!(
        model_outcome.diagnostics[0].message,
        baseline.diagnostics[0].message
    );

    // A detail copy mixed with a model entity declines the copy mapping.
    let (mut mixed_app, mut mixed_session) = detail_sheet(entities);
    let detail_copy = copy_line_id(&mixed_app, "DETAIL_");
    select(&mut mixed_session, &[detail_copy, 1]);
    let mixed_outcome = execute(
        &mut mixed_app,
        &mut mixed_session,
        CommandId::DrawModelItems,
    )
    .expect("mixed selection DRAWMODELITEMS");
    assert_eq!(mixed_outcome.objects.len(), 36);
    assert_eq!(written_rows(&mixed_app, &mixed_outcome), baseline_rows);
    assert_eq!(
        mixed_outcome.diagnostics[0].message,
        baseline.diagnostics[0].message
    );
}
