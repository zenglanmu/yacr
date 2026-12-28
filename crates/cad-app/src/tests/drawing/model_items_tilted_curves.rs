//! `DRAWMODELITEMS`: tilted (non-facing, non-edge-on) model CIRCLE/ARC rows
//! are dimensioned at their projected ellipse/elliptical-arc positions while
//! the value text keeps the true model diameter/radius. Facing circles and
//! arcs keep the old circular radius path; edge-on circles and arcs are still
//! skipped. The `DRAWVIEW ... ROTATE <deg>` extra paper-plane rotation applies
//! to the new tilted paths too.

use super::*;
use crate::tests::inquiry::app_from_builder;

fn app_with_model(entities: Vec<DbEntity>) -> (Application, SessionState) {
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

fn run_command(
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
    run_command(app, session, id, CommandPayload::None)
}

fn drawview_rotated(
    app: &mut Application,
    session: &mut SessionState,
    direction: &str,
    rotate: Option<f64>,
) {
    run_command(
        app,
        session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: direction.into(),
            scale: 1.0,
            rotate,
        }),
    )
    .unwrap_or_else(|error| panic!("DRAWVIEW {direction} rotate {rotate:?}: {error}"));
}

fn drawview(app: &mut Application, session: &mut SessionState, direction: &str) {
    drawview_rotated(app, session, direction, None);
}

fn view_copy(app: &Application, layer_name: &str) -> u128 {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name == layer_name)
        .unwrap_or_else(|| panic!("missing layer {layer_name}"))
        .id;
    drawing
        .entities()
        .find(|entity| entity.layer == layer && entity.space == SpaceId::Model)
        .unwrap_or_else(|| panic!("missing {layer_name} copy"))
        .id
        .0
}

fn select(app: &Application, session: &mut SessionState, layer_name: &str) {
    let copy = view_copy(app, layer_name);
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(copy),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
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

fn rotation_record(
    app: &Application,
    session: &SessionState,
    layer_name: &str,
) -> Option<(f64, (f64, f64))> {
    let layout = active_layout(session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing.layers().find(|layer| layer.name == layer_name)?.id;
    app.drawing_view_rotations
        .get(&(DocumentId(1), layout, layer))
        .copied()
}

/// Rotate a model point into a `DRAWVIEW` direction's paper frame and drop
/// the depth, matching the flattened projected copy on `VIEW_<direction>`.
fn view_frame_point(direction: &str, point: Point3) -> Point3 {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    let rotated = rotation.apply_point(point);
    Point3 {
        x: rotated.x,
        y: rotated.y,
        z: 0.0,
    }
}

/// Rotate a model direction into the view frame, keeping its depth component
/// so the circle normal's tilt is available.
fn view_frame_vector(direction: &str, vector: Point3) -> Point3 {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    rotation.apply_vector(vector)
}

/// The `DRAWVIEW ... ROTATE` paper-plane rotation about the recorded bounds
/// centre, applied to a projected point (the same formula as the copy).
fn rotate_view_point(point: Point3, extra: Option<(f64, (f64, f64))>) -> Point3 {
    let Some((degrees, (center_x, center_y))) = extra else {
        return point;
    };
    let (sin, cos) = degrees.to_radians().sin_cos();
    let dx = point.x - center_x;
    let dy = point.y - center_y;
    Point3 {
        x: center_x + cos * dx - sin * dy,
        y: center_y + sin * dx + cos * dy,
        z: point.z,
    }
}

fn rotate_view_vector(vector: Point3, extra: Option<(f64, (f64, f64))>) -> Point3 {
    let Some((degrees, _)) = extra else {
        return vector;
    };
    let (sin, cos) = degrees.to_radians().sin_cos();
    Point3 {
        x: cos * vector.x - sin * vector.y,
        y: sin * vector.x + cos * vector.y,
        z: vector.z,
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
        "{context}: expected line ({a:?})-({b:?})"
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

/// The paper leader and value-text anchor of one tilted circle's
/// projected-ellipse major-diameter dimension: the projected positive major
/// endpoint and its 4 mm text offset along the paper major direction.
fn expected_tilted_circle_leader(
    direction: &str,
    transform: &cad_representation::layout::ViewportTransform,
    model_center: Point3,
    normal: Point3,
    radius: f64,
    extra: Option<(f64, (f64, f64))>,
) -> ((f64, f64), (f64, f64)) {
    let view_normal = view_frame_vector(direction, normal);
    let length = view_normal.x.hypot(view_normal.y).hypot(view_normal.z);
    let (nx, ny, nz) = (
        view_normal.x / length,
        view_normal.y / length,
        view_normal.z / length,
    );
    assert!(
        nz.abs() > 1e-9 && nz.abs() < 1.0 - 1e-9,
        "the fixture circle must be tilted, not facing or edge-on"
    );
    let normal_xy = nx.hypot(ny);
    assert!(normal_xy > 1e-9, "the fixture normal must project off-axis");
    let major = Point3 {
        x: -radius * ny / normal_xy,
        y: radius * nx / normal_xy,
        z: 0.0,
    };
    let view_major = rotate_view_vector(major, extra);
    let view_center = rotate_view_point(view_frame_point(direction, model_center), extra);
    let paper_center = transform.model_to_paper(view_center);
    let paper_plus = transform.model_to_paper(Point3 {
        x: view_center.x + view_major.x,
        y: view_center.y + view_major.y,
        z: view_center.z + view_major.z,
    });
    let dx = paper_plus.x - paper_center.x;
    let dy = paper_plus.y - paper_center.y;
    let length = dx.hypot(dy);
    assert!(length > 1e-9, "the fixture major axis must project");
    let anchor = (
        paper_plus.x + dx / length * 4.0,
        paper_plus.y + dy / length * 4.0,
    );
    ((paper_plus.x, paper_plus.y), anchor)
}

/// The paper leader and text anchor of one `R` arc dimension: from the
/// projected (and optionally extra-rotated) arc midpoint to `mid + (4, 4)`.
fn expected_arc_leader(
    direction: &str,
    transform: &cad_representation::layout::ViewportTransform,
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    extra: Option<(f64, (f64, f64))>,
) -> ((f64, f64), (f64, f64)) {
    let mid = crate::app_extended_w9_draw::arc_point(center, normal, radius, start + sweep / 2.0);
    let paper_mid =
        transform.model_to_paper(rotate_view_point(view_frame_point(direction, mid), extra));
    (
        (paper_mid.x, paper_mid.y),
        (paper_mid.x + 4.0, paper_mid.y + 4.0),
    )
}

fn circle(id: u128, center: Point3, normal: Point3, radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        },
        id as i64,
    )
}

fn arc(
    id: u128,
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        },
        id as i64,
    )
}

#[test]
fn iso_tilted_circle_and_arc_write_true_size_dimensions_at_projected_positions() {
    let entities = vec![
        circle(10, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0),
        arc(
            11,
            p3(20.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            5.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
    ];
    let (mut app, mut session) = app_with_model(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "ISO");
    select(&app, &mut session, "VIEW_ISO");
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "circle and arc each write a leader line and a value text"
    );
    assert_eq!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity_count(),
        before_entities + 4
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec!["R5.00".to_string(), "Ø10.00".to_string()],
        "the projected ellipse/arc still shows the true model radius and diameter"
    );
    let iso = viewport_transform(&app, &session, 1);
    let (rim, anchor) = expected_tilted_circle_leader(
        "ISO",
        &iso,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        5.0,
        None,
    );
    assert_has_line(&written, rim, anchor, "iso tilted circle leader");
    assert_has_text(&written, "Ø10.00", anchor, "iso tilted circle value");
    let (mid, arc_anchor) = expected_arc_leader(
        "ISO",
        &iso,
        p3(20.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        5.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
        None,
    );
    assert_has_line(&written, mid, arc_anchor, "iso tilted arc leader");
    assert_has_text(&written, "R5.00", arc_anchor, "iso tilted arc value");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 2 dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model geometry"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn front_facing_circle_and_arc_keep_the_old_circular_radius_path() {
    let entities = vec![
        circle(10, p3(50.0, 40.0, 0.0), p3(0.0, 0.0, 1.0), 5.0),
        arc(
            11,
            p3(20.0, 50.0, 0.0),
            p3(0.0, 0.0, 1.0),
            8.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
    ];
    let (mut app, mut session) = app_with_model(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "no line fixture: circle and arc leader + text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec!["R8.00".to_string(), "Ø10.00".to_string()]
    );
    let top = viewport_transform(&app, &session, 0);
    let center = top.model_to_paper(p3(50.0, 40.0, 0.0));
    let edge = top.model_to_paper(p3(55.0, 40.0, 0.0));
    let paper_radius = (edge.x - center.x).hypot(edge.y - center.y);
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let rim = (
        center.x + paper_radius * diagonal,
        center.y + paper_radius * diagonal,
    );
    let anchor = (rim.0 + 4.0, rim.1 + 4.0);
    assert_has_line(&written, rim, anchor, "facing model circle leader");
    assert_has_text(&written, "Ø10.00", anchor, "facing model circle value");
    let mid = crate::app_extended_w9_draw::arc_point(
        p3(20.0, 50.0, 0.0),
        p3(0.0, 0.0, 1.0),
        8.0,
        std::f64::consts::FRAC_PI_4,
    );
    let paper_mid = top.model_to_paper(mid);
    let arc_anchor = (paper_mid.x + 4.0, paper_mid.y + 4.0);
    assert_has_line(
        &written,
        (paper_mid.x, paper_mid.y),
        arc_anchor,
        "facing model arc leader",
    );
    assert_has_text(&written, "R8.00", arc_anchor, "facing model arc value");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 2 dimension(s)"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn side_on_circle_and_arc_are_still_skipped() {
    let entities = vec![
        circle(10, p3(0.0, 0.0, 5.0), p3(0.0, 0.0, 1.0), 10.0),
        arc(
            11,
            p3(0.0, 0.0, 10.0),
            p3(0.0, 0.0, 1.0),
            5.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
    ];
    let (mut app, mut session) = app_with_model(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    select(&app, &mut session, "VIEW_FRONT");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let before_entities = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_count();
    let error = execute(&mut app, &mut session, CommandId::DrawModelItems)
        .expect_err("edge-on XY circle and arc leave nothing to dimension");
    let text = format!("{error}");
    assert!(text.contains("drawitem.nothing"), "{text}");
    assert!(
        text.contains("no visible model geometry to dimension"),
        "{text}"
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
    let texts = paper_texts(&app);
    assert!(!texts.iter().any(|text| text.starts_with('Ø')), "{texts:?}");
    assert!(!texts.iter().any(|text| text.starts_with('R')), "{texts:?}");
}

#[test]
fn iso_tilted_curves_with_extra_view_rotation_align() {
    let entities = vec![
        circle(10, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 1.0), 5.0),
        arc(
            11,
            p3(20.0, 0.0, 0.0),
            p3(0.0, 0.0, 1.0),
            5.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
    ];
    let (mut app, mut session) = app_with_model(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview_rotated(&mut app, &mut session, "ISO", Some(30.0));
    let extra = rotation_record(&app, &session, "VIEW_ISO").expect("rotation record");
    assert_eq!(extra.0, 30.0);
    select(&app, &mut session, "VIEW_ISO");
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 4, "circle and arc leader + text");
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec!["R5.00".to_string(), "Ø10.00".to_string()]
    );
    let iso = viewport_transform(&app, &session, 1);
    let (rim, anchor) = expected_tilted_circle_leader(
        "ISO",
        &iso,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        5.0,
        Some(extra),
    );
    assert_has_line(&written, rim, anchor, "rotated iso tilted circle leader");
    assert_has_text(&written, "Ø10.00", anchor, "rotated iso tilted circle value");
    let (mid, arc_anchor) = expected_arc_leader(
        "ISO",
        &iso,
        p3(20.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        5.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
        Some(extra),
    );
    assert_has_line(&written, mid, arc_anchor, "rotated iso tilted arc leader");
    assert_has_text(
        &written,
        "R5.00",
        arc_anchor,
        "rotated iso tilted arc value",
    );
    let (unrotated_rim, unrotated_anchor) = expected_tilted_circle_leader(
        "ISO",
        &iso,
        p3(0.0, 0.0, 0.0),
        p3(0.0, 0.0, 1.0),
        5.0,
        None,
    );
    assert!(
        !written
            .iter()
            .any(|entity| line_matches(entity, unrotated_rim, unrotated_anchor)),
        "the rotated output must not use the unrotated projection"
    );
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 2 dimension(s)"),
        "{}",
        diagnostic.message
    );
}
