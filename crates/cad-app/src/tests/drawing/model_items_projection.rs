//! `DRAWMODELITEMS` with a selected `VIEW_<direction>` copy layer rotates the
//! model points, normals and axes by the same `DRAWVIEW` projection rotation
//! the copy used before mapping them through the selected viewport. Model
//! measurements stay true 3D values; curves whose rotated normal is edge-on to
//! the view are skipped, while tilted circles and arcs are dimensioned at
//! their projected ellipse/elliptical-arc positions.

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

fn drawview(app: &mut Application, session: &mut SessionState, direction: &str) {
    run_command(
        app,
        session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: direction.into(),
            scale: 1.0,
            rotate: None,
        }),
    )
    .unwrap_or_else(|error| panic!("DRAWVIEW {direction}: {error}"));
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

/// Run `MAKEDRAWING` + `DRAWVIEW <direction>`, select one copy on
/// `VIEW_<direction>`, and run `DRAWMODELITEMS`.
fn run_selected(
    direction: &str,
    entities: Vec<DbEntity>,
) -> (Application, SessionState, CommandOutcome) {
    let (mut app, mut session) = app_with_model(entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, direction);
    let copy = view_copy(&app, &format!("VIEW_{direction}"));
    session.selection.replace(vec![SelectionRef {
        document: DocumentId(1),
        entity: EntityId(copy),
        instance: InstancePath::default(),
        sub_element: None,
    }]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    (app, session, outcome)
}

fn viewport_transform(
    app: &Application,
    session: &SessionState,
    index: usize,
) -> cad_representation::layout::ViewportTransform {
    let layout = match session.active_space {
        SpaceId::Paper(layout) => layout,
        _ => panic!("the active space must be a paper sheet"),
    };
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    let row = drawing.layout(layout).expect("layout");
    match cad_representation::layout::viewport_transform(&row.viewports[index]) {
        cad_representation::layout::ViewportState::Supported(transform) => *transform,
        cad_representation::layout::ViewportState::Unsupported(reason) => {
            panic!("viewport {index} must be supported: {}", reason.message)
        }
    }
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

/// Rotate a model direction into the view frame and drop the depth.
fn view_frame_vector(direction: &str, vector: Point3) -> Point3 {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    let rotated = rotation.apply_vector(vector);
    Point3 {
        x: rotated.x,
        y: rotated.y,
        z: 0.0,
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
/// from two projected endpoints (6 mm normal offset, 1.6 mm text offset along
/// the same unit normal the first attempt uses; the offset flips only when
/// it leaves the A4 sheet).
fn expected_dimension_line(
    direction: &str,
    transform: &cad_representation::layout::ViewportTransform,
    start: Point3,
    end: Point3,
) -> ((f64, f64), (f64, f64), (f64, f64)) {
    let a = transform.model_to_paper(view_frame_point(direction, start));
    let b = transform.model_to_paper(view_frame_point(direction, end));
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let length = dx.hypot(dy);
    assert!(
        length > 1e-9,
        "the projected fixture line must not be edge-on for {direction}"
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

/// The paper leader and value-text anchor of one `Ø` diameter dimension for a
/// circle facing the view with model centre `model_center` and `radius`.
fn expected_diameter_leader(
    direction: &str,
    transform: &cad_representation::layout::ViewportTransform,
    model_center: Point3,
    radius: f64,
) -> ((f64, f64), (f64, f64)) {
    let view_center = view_frame_point(direction, model_center);
    let paper_center = transform.model_to_paper(view_center);
    let radius_edge = transform.model_to_paper(Point3 {
        x: view_center.x + radius,
        y: view_center.y,
        z: 0.0,
    });
    let paper_radius = (radius_edge.x - paper_center.x).hypot(radius_edge.y - paper_center.y);
    let diagonal = std::f64::consts::FRAC_1_SQRT_2;
    let rim = (
        paper_center.x + paper_radius * diagonal,
        paper_center.y + paper_radius * diagonal,
    );
    let anchor = (rim.0 + 4.0, rim.1 + 4.0);
    (rim, anchor)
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
) -> ((f64, f64), (f64, f64)) {
    let rotation = crate::app_drawing_view_rotation::projection_rotation(direction)
        .expect("known DRAWVIEW direction");
    let view_normal = rotation.apply_vector(normal);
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
    let view_center = view_frame_point(direction, model_center);
    let paper_center = transform.model_to_paper(view_center);
    let paper_plus = transform.model_to_paper(Point3 {
        x: view_center.x + major.x,
        y: view_center.y + major.y,
        z: view_center.z + major.z,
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

#[test]
fn view_layer_rotation_maps_top_to_identity_and_declines_unknown_tokens() {
    assert_eq!(
        crate::app_drawing_items_model::view_layer_rotation("VIEW_TOP"),
        Some(cad_domain::Transform3::identity())
    );
    for direction in [
        "FRONT",
        "RIGHT",
        "LEFT",
        "BACK",
        "BOTTOM",
        "ISO",
        "DIMETRIC",
        "TRIMETRIC",
    ] {
        assert_eq!(
            crate::app_drawing_items_model::view_layer_rotation(&format!("VIEW_{direction}")),
            crate::app_drawing_view_rotation::projection_rotation(direction),
            "VIEW_{direction} reuses the DRAWVIEW rotation"
        );
    }
    assert_eq!(
        crate::app_drawing_items_model::view_layer_rotation("VIEW_CUSTOM"),
        None
    );
    assert_eq!(
        crate::app_drawing_items_model::view_layer_rotation("0"),
        None
    );
}

#[test]
fn front_selection_rotates_3d_lines_before_projecting() {
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p3(-50.0, -30.0, 10.0),
                end: p3(50.0, -30.0, 10.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Line {
                start: p3(-50.0, -30.0, 0.0),
                end: p3(-50.0, 30.0, 0.0),
            },
            11,
        ),
        ent(
            12,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(0.0, 0.0, 20.0),
            },
            12,
        ),
    ];
    let (app, session, outcome) = run_selected("FRONT", entities);
    assert_eq!(
        outcome.objects.len(),
        8,
        "two visible front lines x four rows"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec!["100.00".to_string(), "20.00".to_string()],
        "the edge-on Y line writes nothing; X and Z keep their true model lengths"
    );
    let front = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line(
        "FRONT",
        &front,
        p3(-50.0, -30.0, 10.0),
        p3(50.0, -30.0, 10.0),
    );
    assert_has_line(&written, (ax, ay), (bx, by), "front X edge");
    assert_has_text(&written, "100.00", (tx, ty), "front X edge value");
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("FRONT", &front, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 20.0));
    assert_has_line(&written, (ax, ay), (bx, by), "front Z edge");
    assert_has_text(&written, "20.00", (tx, ty), "front Z edge value");
    let diagnostic = &outcome.diagnostics[0];
    assert_eq!(diagnostic.code, "drawing.model_items");
    assert!(
        diagnostic.message.contains("wrote 2 linear dimension(s)"),
        "{}",
        diagnostic.message
    );
    assert!(
        diagnostic.message.contains("visible model lines"),
        "{}",
        diagnostic.message
    );
}

#[test]
fn right_selection_rotates_3d_lines_before_projecting() {
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p3(-50.0, -30.0, 10.0),
                end: p3(50.0, -30.0, 10.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Line {
                start: p3(-50.0, -30.0, 0.0),
                end: p3(-50.0, 30.0, 0.0),
            },
            11,
        ),
        ent(
            12,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(0.0, 0.0, 20.0),
            },
            12,
        ),
    ];
    let (app, session, outcome) = run_selected("RIGHT", entities);
    assert_eq!(
        outcome.objects.len(),
        8,
        "two visible right lines x four rows"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec!["20.00".to_string(), "60.00".to_string()],
        "the edge-on X line writes nothing; Y and Z keep their true model lengths"
    );
    let right = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("RIGHT", &right, p3(-50.0, -30.0, 0.0), p3(-50.0, 30.0, 0.0));
    assert_has_line(&written, (ax, ay), (bx, by), "right Y edge");
    assert_has_text(&written, "60.00", (tx, ty), "right Y edge value");
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("RIGHT", &right, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 20.0));
    assert_has_line(&written, (ax, ay), (bx, by), "right Z edge");
    assert_has_text(&written, "20.00", (tx, ty), "right Z edge value");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("wrote 2 linear dimension(s)"),
        "{}",
        outcome.diagnostics[0].message
    );
}

#[test]
fn iso_selection_projects_all_three_axis_lines() {
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p3(-50.0, -30.0, 10.0),
                end: p3(50.0, -30.0, 10.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Line {
                start: p3(-50.0, -30.0, 0.0),
                end: p3(-50.0, 30.0, 0.0),
            },
            11,
        ),
        ent(
            12,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(0.0, 0.0, 20.0),
            },
            12,
        ),
    ];
    let (app, session, outcome) = run_selected("ISO", entities);
    assert_eq!(
        outcome.objects.len(),
        12,
        "three non-degenerate isometric lines x four rows"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec![
            "100.00".to_string(),
            "20.00".to_string(),
            "60.00".to_string()
        ]
    );
    let iso = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("ISO", &iso, p3(-50.0, -30.0, 10.0), p3(50.0, -30.0, 10.0));
    assert_has_line(&written, (ax, ay), (bx, by), "iso X edge");
    assert_has_text(&written, "100.00", (tx, ty), "iso X edge value");
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("ISO", &iso, p3(-50.0, -30.0, 0.0), p3(-50.0, 30.0, 0.0));
    assert_has_line(&written, (ax, ay), (bx, by), "iso Y edge");
    assert_has_text(&written, "60.00", (tx, ty), "iso Y edge value");
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("ISO", &iso, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 20.0));
    assert_has_line(&written, (ax, ay), (bx, by), "iso Z edge");
    assert_has_text(&written, "20.00", (tx, ty), "iso Z edge value");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("wrote 3 linear dimension(s)"),
        "{}",
        outcome.diagnostics[0].message
    );
}

#[test]
fn front_selection_dimensions_face_on_curves_and_skips_edge_on_ones() {
    let tau = std::f64::consts::TAU;
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                radius: 10.0,
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 0.0, 1.0),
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
            SemanticGeometry::Arc {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 5.0,
                start: 0.0,
                sweep: std::f64::consts::PI,
            },
            13,
        ),
        ent(
            14,
            SemanticGeometry::Ellipse {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 1.0, 0.0),
                major_axis: p3(10.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: tau,
            },
            14,
        ),
        ent(
            15,
            SemanticGeometry::Ellipse {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(0.0, 0.0, 1.0),
                major_axis: p3(10.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: tau,
            },
            15,
        ),
    ];
    let (app, session, outcome) = run_selected("FRONT", entities);
    assert_eq!(
        outcome.objects.len(),
        6,
        "circle, arc and ellipse leader + text; the edge-on XY curves are skipped"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec![
            "R5.00".to_string(),
            "Ø20.00".to_string(),
            "Ø20.00".to_string()
        ],
        "measurements stay the true model diameter/radius/major diameter"
    );
    let front = viewport_transform(&app, &session, 1);

    let (rim, anchor) = expected_diameter_leader("FRONT", &front, p3(0.0, 0.0, 10.0), 10.0);
    assert_has_line(&written, rim, anchor, "front XZ circle leader");
    assert_has_text(&written, "Ø20.00", anchor, "front XZ circle value");

    let mid = crate::app_extended_w9_draw::arc_point(
        p3(0.0, 0.0, 10.0),
        p3(0.0, 1.0, 0.0),
        5.0,
        std::f64::consts::FRAC_PI_2,
    );
    let paper_mid = front.model_to_paper(view_frame_point("FRONT", mid));
    let arc_anchor = (paper_mid.x + 4.0, paper_mid.y + 4.0);
    assert_has_line(
        &written,
        (paper_mid.x, paper_mid.y),
        arc_anchor,
        "front XZ arc leader",
    );
    assert_has_text(&written, "R5.00", arc_anchor, "front XZ arc value");

    let view_center = view_frame_point("FRONT", p3(0.0, 0.0, 10.0));
    let view_major = view_frame_vector("FRONT", p3(10.0, 0.0, 0.0));
    let paper_center = front.model_to_paper(view_center);
    let paper_plus = front.model_to_paper(Point3 {
        x: view_center.x + view_major.x,
        y: view_center.y + view_major.y,
        z: 0.0,
    });
    let dx = paper_plus.x - paper_center.x;
    let dy = paper_plus.y - paper_center.y;
    let length = dx.hypot(dy);
    let ellipse_anchor = (
        paper_plus.x + dx / length * 4.0,
        paper_plus.y + dy / length * 4.0,
    );
    assert_has_line(
        &written,
        (paper_plus.x, paper_plus.y),
        ellipse_anchor,
        "front XZ ellipse leader",
    );
    assert_has_text(&written, "Ø20.00", ellipse_anchor, "front XZ ellipse value");

    let diagnostic = &outcome.diagnostics[0];
    assert!(
        diagnostic.message.contains("wrote 3 dimension(s)"),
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
fn right_selection_skips_the_xy_circle_and_dimensions_a_yz_circle() {
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 5.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 10.0,
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 10.0),
                normal: p3(1.0, 0.0, 0.0),
                radius: 10.0,
            },
            11,
        ),
    ];
    let (app, session, outcome) = run_selected("RIGHT", entities);
    assert_eq!(
        outcome.objects.len(),
        2,
        "only the YZ circle faces the right view: leader + text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(written_texts(&written), vec!["Ø20.00".to_string()]);
    let right = viewport_transform(&app, &session, 1);
    let (rim, anchor) = expected_diameter_leader("RIGHT", &right, p3(0.0, 0.0, 10.0), 10.0);
    assert_has_line(&written, rim, anchor, "right YZ circle leader");
    assert_has_text(&written, "Ø20.00", anchor, "right YZ circle value");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains("wrote 1 dimension(s)"),
        "{}",
        outcome.diagnostics[0].message
    );
}

#[test]
fn iso_selection_dimensions_the_tilted_xy_circle_and_the_z_line() {
    let entities = vec![
        ent(
            10,
            SemanticGeometry::Line {
                start: p3(0.0, 0.0, 0.0),
                end: p3(0.0, 0.0, 20.0),
            },
            10,
        ),
        ent(
            11,
            SemanticGeometry::Circle {
                center: p3(0.0, 0.0, 5.0),
                normal: p3(0.0, 0.0, 1.0),
                radius: 10.0,
            },
            11,
        ),
    ];
    let (app, session, outcome) = run_selected("ISO", entities);
    assert_eq!(
        outcome.objects.len(),
        6,
        "the Z line plus the tilted circle's projected ellipse leader and text"
    );
    let written = written_entities(&app, &outcome);
    assert_eq!(
        written_texts(&written),
        vec!["20.00".to_string(), "Ø20.00".to_string()],
        "the tilted circle keeps its true model diameter"
    );
    let iso = viewport_transform(&app, &session, 1);
    let ((ax, ay), (bx, by), (tx, ty)) =
        expected_dimension_line("ISO", &iso, p3(0.0, 0.0, 0.0), p3(0.0, 0.0, 20.0));
    assert_has_line(&written, (ax, ay), (bx, by), "iso Z edge");
    assert_has_text(&written, "20.00", (tx, ty), "iso Z edge value");
    let (rim, anchor) = expected_tilted_circle_leader(
        "ISO",
        &iso,
        p3(0.0, 0.0, 5.0),
        p3(0.0, 0.0, 1.0),
        10.0,
    );
    assert_has_line(&written, rim, anchor, "iso tilted XY circle leader");
    assert_has_text(&written, "Ø20.00", anchor, "iso tilted XY circle value");
    let diagnostic = &outcome.diagnostics[0];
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
