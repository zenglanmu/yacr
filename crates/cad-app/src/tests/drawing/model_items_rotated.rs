//! `DRAWMODELITEMS` selecting a `VIEW_<direction>` copy layer created with
//! `DRAWVIEW ... ROTATE <deg>` replays the extra paper-plane rotation the
//! `DRAWVIEW` copy used (same angle and pre-rotation projected bounds centre)
//! before mapping model points through the selected viewport. The record is
//! session state only: unrotated views and `ROTATE 0` record nothing, and a
//! redraw without rotation removes any stale entry. Measurements stay true
//! model values, and the unselected first-view fallback is unchanged.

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

fn active_layout(session: &SessionState) -> cad_domain::LayoutId {
    match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
    }
}

fn rotation_record(
    app: &Application,
    session: &SessionState,
    layer_name: &str,
) -> Option<(f64, (f64, f64))> {
    let layout = active_layout(session);
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let layer = drawing
        .layers()
        .find(|layer| layer.name == layer_name)?
        .id;
    app.drawing_view_rotations
        .get(&(DocumentId(1), layout, layer))
        .copied()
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

/// Rotate a model point into a `DRAWVIEW` direction's paper frame and drop the
/// depth, matching the flattened projected copy on `VIEW_<direction>`.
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

fn written_geometries(entities: &[DbEntity]) -> Vec<SemanticGeometry> {
    entities
        .iter()
        .map(|entity| entity.geometry.clone())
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

/// The exact paper dimension line and value-text anchor the writer derives
/// from two projected points already in the view frame.
fn expected_dimension_line_from_points(
    transform: &cad_representation::layout::ViewportTransform,
    a_view: Point3,
    b_view: Point3,
) -> ((f64, f64), (f64, f64), (f64, f64)) {
    let a = transform.model_to_paper(a_view);
    let b = transform.model_to_paper(b_view);
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length = dx.hypot(dy);
    assert!(
        length > 1e-9,
        "the projected fixture line must not be edge-on"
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

fn expected_dimension_line(
    direction: &str,
    transform: &cad_representation::layout::ViewportTransform,
    start: Point3,
    end: Point3,
    extra: Option<(f64, (f64, f64))>,
) -> ((f64, f64), (f64, f64), (f64, f64)) {
    expected_dimension_line_from_points(
        transform,
        rotate_view_point(view_frame_point(direction, start), extra),
        rotate_view_point(view_frame_point(direction, end), extra),
    )
}

/// The paper leader and value-text anchor of one `Ø` circle dimension under
/// the extra `DRAWVIEW ... ROTATE` rotation.
fn expected_diameter_leader(
    direction: &str,
    transform: &cad_representation::layout::ViewportTransform,
    model_center: Point3,
    radius: f64,
    extra: Option<(f64, (f64, f64))>,
) -> ((f64, f64), (f64, f64)) {
    let raw_center = view_frame_point(direction, model_center);
    let paper_center = transform.model_to_paper(rotate_view_point(raw_center, extra));
    let radius_edge = transform.model_to_paper(rotate_view_point(
        Point3 {
            x: raw_center.x + radius,
            y: raw_center.y,
            z: 0.0,
        },
        extra,
    ));
    let paper_radius = (radius_edge.x - paper_center.x).hypot(radius_edge.y - paper_center.y);
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let rim = (
        paper_center.x + paper_radius * diagonal,
        paper_center.y + paper_radius * diagonal,
    );
    let anchor = (rim.0 + 4.0, rim.1 + 4.0);
    (rim, anchor)
}

/// The paper leader and value-text anchor of one `R` arc dimension under the
/// extra rotation: from the rotated projected arc midpoint to `mid + (4, 4)`.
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
    let paper_mid = transform.model_to_paper(rotate_view_point(
        view_frame_point(direction, mid),
        extra,
    ));
    (
        (paper_mid.x, paper_mid.y),
        (paper_mid.x + 4.0, paper_mid.y + 4.0),
    )
}

/// The paper leader and value-text anchor of one ellipse major-diameter
/// dimension under the extra rotation.
fn expected_ellipse_leader(
    direction: &str,
    transform: &cad_representation::layout::ViewportTransform,
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    extra: Option<(f64, (f64, f64))>,
) -> ((f64, f64), (f64, f64)) {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    let view_normal = rotate_view_vector(rotation.apply_vector(normal), extra);
    assert!(
        crate::app_drawing_items::normal_faces_view(&view_normal),
        "the fixture ellipse faces the {direction} view"
    );
    let view_major = rotate_view_vector(rotation.apply_vector(major_axis), extra);
    let view_center = rotate_view_point(view_frame_point(direction, center), extra);
    let paper_center = transform.model_to_paper(view_center);
    let paper_plus = transform.model_to_paper(Point3 {
        x: view_center.x + view_major.x,
        y: view_center.y + view_major.y,
        z: view_center.z + view_major.z,
    });
    let dx = paper_plus.x - paper_center.x;
    let dy = paper_plus.y - paper_center.y;
    let length = dx.hypot(dy);
    assert!(
        length > 1e-9,
        "the fixture ellipse major axis must project"
    );
    let anchor = (
        paper_plus.x + dx / length * 4.0,
        paper_plus.y + dy / length * 4.0,
    );
    ((paper_plus.x, paper_plus.y), anchor)
}

fn line_fixture() -> Vec<DbEntity> {
    vec![ent(
        10,
        SemanticGeometry::Line {
            start: p3(0.0, 0.0, 0.0),
            end: p3(10.0, 0.0, 0.0),
        },
        10,
    )]
}

/// Run `MAKEDRAWING` + `DRAWVIEW FRONT [ROTATE rotate]`, select one copy on
/// `VIEW_FRONT`, and run `DRAWMODELITEMS`.
fn run_front_items(
    rotate: Option<f64>,
    entities: Vec<DbEntity>,
) -> (Application, SessionState, CommandOutcome) {
    let (mut app, mut session) = app_with_model(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview_rotated(&mut app, &mut session, "FRONT", rotate);
    let copy = view_copy(&app, "VIEW_FRONT");
    session.selection.replace([SelectionRef {
        document: DocumentId(1),
        entity: EntityId(copy),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    (app, session, outcome)
}

#[test]
fn unrotated_and_rotate_zero_views_match_and_record_nothing() {
    let mut snapshots: Vec<Vec<SemanticGeometry>> = Vec::new();
    for rotate in [None, Some(0.0)] {
        let (app, session, outcome) = run_front_items(rotate, line_fixture());
        assert_eq!(
            rotation_record(&app, &session, "VIEW_FRONT"),
            None,
            "rotate {rotate:?}: an unrotated view records nothing"
        );
        assert_eq!(outcome.objects.len(), 4, "line dimension rows");
        let written = written_entities(&app, &outcome);
        assert_eq!(written_texts(&written), vec!["10.00".to_string()]);
        let front = viewport_transform(&app, &session, 1);
        let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line(
            "FRONT",
            &front,
            p3(0.0, 0.0, 0.0),
            p3(10.0, 0.0, 0.0),
            None,
        );
        assert_has_line(&written, (ax, ay), (bx, by), "unrotated front X line");
        assert_has_text(&written, "10.00", (tx, ty), "unrotated front X value");
        snapshots.push(written_geometries(&written));
    }
    assert_eq!(
        snapshots[0], snapshots[1],
        "ROTATE 0 keeps the exact unrotated DRAWMODELITEMS output"
    );
}

#[test]
fn front_rotate_90_moves_the_line_dimension_to_the_rotated_copy() {
    let (unrotated_app, _, unrotated_outcome) = run_front_items(None, line_fixture());
    let (rotated_app, rotated_session, rotated_outcome) =
        run_front_items(Some(90.0), line_fixture());
    assert_eq!(
        rotation_record(&rotated_app, &rotated_session, "VIEW_FRONT"),
        Some((90.0, (5.0, 0.0))),
        "the rotated front record stores the angle and pre-rotation bounds centre"
    );
    assert_eq!(
        unrotated_outcome.objects.len(),
        rotated_outcome.objects.len(),
        "the rotation changes positions, not the dimension count"
    );
    let unrotated = written_entities(&unrotated_app, &unrotated_outcome);
    let rotated = written_entities(&rotated_app, &rotated_outcome);
    assert_eq!(
        written_texts(&rotated),
        vec!["10.00".to_string()],
        "the true model length is unchanged"
    );
    assert_ne!(
        written_geometries(&unrotated),
        written_geometries(&rotated),
        "the dimension lands on the rotated copy position"
    );
    let front = viewport_transform(&rotated_app, &rotated_session, 1);
    let extra = Some((90.0, (5.0, 0.0)));
    let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line(
        "FRONT",
        &front,
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        extra,
    );
    assert_has_line(&rotated, (ax, ay), (bx, by), "rotated front X line");
    assert_has_text(&rotated, "10.00", (tx, ty), "rotated front X value");
    // The same fixture without the extra rotation would land elsewhere.
    let ((ux, uy), (vx, vy), _) = expected_dimension_line(
        "FRONT",
        &front,
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        None,
    );
    assert!(
        !rotated.iter().any(|entity| line_matches(entity, (ux, uy), (vx, vy))),
        "the rotated output must not use the unrotated projection"
    );
}

#[test]
fn front_rotate_90_rotates_line_circle_arc_and_ellipse_dimensions() {
    let tau = std::f64::consts::TAU;
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(10.0, 0.0, 0.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                radius: 10.0,
            },
            11,
        ),
        ent(
            12,
            SemanticGeometry::Arc {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                radius: 5.0,
                start: 0.0,
                sweep: std::f64::consts::PI,
            },
            12,
        ),
        ent(
            13,
            SemanticGeometry::Ellipse {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                major_axis: p3(10.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: tau,
            },
            13,
        ),
    ];
    let (app, session, outcome) = run_front_items(Some(90.0), entities);
    let extra = Some((90.0, (0.0, 10.0)));
    assert_eq!(
        rotation_record(&app, &session, "VIEW_FRONT"),
        extra,
        "the mixed fixture rotates about its pre-rotation bounds centre"
    );
    assert_eq!(
        outcome.objects.len(),
        10,
        "line rows plus circle, arc and ellipse leader+text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec![
            "10.00".to_string(),
            "R5.00".to_string(),
            "Ø20.00".to_string(),
            "Ø20.00".to_string()
        ],
        "measurements stay true model values"
    );
    let front = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line(
        "FRONT",
        &front,
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        extra,
    );
    assert_has_line(&written, (ax, ay), (bx, by), "rotated front X line");
    assert_has_text(&written, "10.00", (tx, ty), "rotated front X value");
    let (rim, anchor) = expected_diameter_leader(
        "FRONT",
        &front,
        p3(0.0, 0.0, 10.0),
        10.0,
        extra,
    );
    assert_has_line(&written, rim, anchor, "rotated front circle leader");
    assert_has_text(&written, "Ø20.00", anchor, "rotated front circle value");
    let (mid, arc_anchor) = expected_arc_leader(
        "FRONT",
        &front,
        p3(0.0, 0.0, 10.0),
        p3(0.0, 1.0, 0.0),
        5.0,
        0.0,
        std::f64::consts::PI,
        extra,
    );
    assert_has_line(&written, mid, arc_anchor, "rotated front arc leader");
    assert_has_text(&written, "R5.00", arc_anchor, "rotated front arc value");
    let (major, ellipse_anchor) = expected_ellipse_leader(
        "FRONT",
        &front,
        p3(0.0, 0.0, 10.0),
        p3(0.0, 1.0, 0.0),
        p3(10.0, 0.0, 0.0),
        extra,
    );
    assert_has_line(
        &written,
        major,
        ellipse_anchor,
        "rotated front ellipse leader",
    );
    assert_has_text(
        &written,
        "Ø20.00",
        ellipse_anchor,
        "rotated front ellipse value",
    );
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
}

#[test]
fn redrawing_a_view_without_rotation_clears_the_rotation_record() {
    for redraw in [None, Some(0.0)] {
        let (mut app, mut session) = app_with_model(line_fixture());
        execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
        drawview_rotated(&mut app, &mut session, "FRONT", Some(90.0));
        assert_eq!(
            rotation_record(&app, &session, "VIEW_FRONT"),
            Some((90.0, (5.0, 0.0)))
        );
        execute(&mut app, &mut session, CommandId::Undo).expect("undo DRAWVIEW");
        // Pre-seed the future front layer key with a stale rotation so the
        // redraw's cleanup (not merely a fresh layer id) must remove it.
        let layout = active_layout(&session);
        let next_layer = {
            let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
            drawing.next_layer_id().0
        };
        let front_layer = LayerId(next_layer + 1);
        app.drawing_view_rotations
            .insert((DocumentId(1), layout, front_layer), (45.0, (1.0, 2.0)));
        drawview_rotated(&mut app, &mut session, "FRONT", redraw);
        assert!(
            !app.drawing_view_rotations
                .contains_key(&(DocumentId(1), layout, front_layer)),
            "redraw {redraw:?}: the stale layer record is removed"
        );
        assert_eq!(
            rotation_record(&app, &session, "VIEW_FRONT"),
            None,
            "redraw {redraw:?}: the redrawn view records no rotation"
        );
        let copy = view_copy(&app, "VIEW_FRONT");
        session.selection.replace([SelectionRef {
            document: DocumentId(1),
            entity: EntityId(copy),
            instance: InstancePath::default(),
            sub_element: None,
        }]);
        let outcome = execute(&mut app, &mut session, CommandId::DrawModelItems)
            .expect("DRAWMODELITEMS after redraw");
        assert_eq!(outcome.objects.len(), 4);
        let written = written_entities(&app, &outcome);
        assert_eq!(written_texts(&written), vec!["10.00".to_string()]);
        let front = viewport_transform(&app, &session, 1);
        let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line(
            "FRONT",
            &front,
            p3(0.0, 0.0, 0.0),
            p3(10.0, 0.0, 0.0),
            None,
        );
        assert_has_line(&written, (ax, ay), (bx, by), "redrawn front line");
        assert_has_text(&written, "10.00", (tx, ty), "redrawn front value");
    }
}

#[test]
fn unselected_first_view_fallback_ignores_the_front_rotation_record() {
    let (mut app, mut session) = app_with_model(line_fixture());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview_rotated(&mut app, &mut session, "FRONT", Some(90.0));
    assert_eq!(
        rotation_record(&app, &session, "VIEW_FRONT"),
        Some((90.0, (5.0, 0.0)))
    );
    session.selection.clear();
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 4);
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["10.00".to_string()]);
    let top = viewport_transform(&app, &session, 0);
    let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line_from_points(
        &top,
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
    );
    assert_has_line(&written, (ax, ay), (bx, by), "fallback top line");
    assert_has_text(&written, "10.00", (tx, ty), "fallback top value");
}
