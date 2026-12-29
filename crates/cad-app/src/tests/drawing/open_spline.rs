
const ONE_APPROXIMATED_CURVE: &str = "DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE \
                                      curve(s) as clipped line-segment approximations";
const TWO_APPROXIMATED_CURVES: &str = "DETAILVIEW: copied 2 CIRCLE/ARC/ELLIPSE/SPLINE \
                                       curve(s) as clipped line-segment approximations";

fn z_normal() -> Point3 {
    Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    }
}

fn base_builder() -> DrawingDatabaseBuilder {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b
}

/// The quadratic arch `(0,0) -> (2,4) -> (4,0)` used as an inside source.
fn caret_points() -> Vec<Point3> {
    vec![point(0.0, 0.0), point(2.0, 4.0), point(4.0, 0.0)]
}

/// The quadratic arch `(8,0) -> (12,6) -> (16,0)` that crosses an r=10 circle.
fn crossing_points() -> Vec<Point3> {
    vec![point(8.0, 0.0), point(12.0, 6.0), point(16.0, 0.0)]
}

fn model_spline_raw(
    id: u128,
    degree: u32,
    knots: Vec<f64>,
    control_points: Vec<Point3>,
    weights: Vec<f64>,
    closed: bool,
) -> DbEntity {
    let mut entity = ent(
        id,
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        },
        id as i64,
    );
    entity.object.type_key = "AcDbSpline".into();
    entity
}

fn model_spline(
    id: u128,
    degree: u32,
    control_points: Vec<Point3>,
    weights: Vec<f64>,
    closed: bool,
) -> DbEntity {
    let knots = cad_geometry::clamped_uniform_knots(control_points.len(), degree as usize);
    model_spline_raw(id, degree, knots, control_points, weights, closed)
}

fn model_open_spline(id: u128) -> DbEntity {
    model_spline(id, 2, caret_points(), vec![1.0; 3], false)
}

fn model_crossing_spline(id: u128) -> DbEntity {
    model_spline(id, 2, crossing_points(), vec![1.0; 3], false)
}

fn model_line(id: u128, a: (f64, f64), b: (f64, f64)) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Line {
            start: point(a.0, a.1),
            end: point(b.0, b.1),
        },
        id as i64,
    )
}

fn model_circle(id: u128, cx: f64, cy: f64, radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: point(cx, cy),
            normal: z_normal(),
            radius,
        },
        id as i64,
    )
}

fn model_arc(id: u128, cx: f64, cy: f64, radius: f64, start: f64, sweep: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Arc {
            center: point(cx, cy),
            normal: z_normal(),
            radius,
            start,
            sweep,
        },
        id as i64,
    )
}

#[allow(clippy::too_many_arguments)]
fn model_ellipse(
    id: u128,
    cx: f64,
    cy: f64,
    major: (f64, f64, f64),
    ratio: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    let mut entity = ent(
        id,
        SemanticGeometry::Ellipse {
            center: point(cx, cy),
            normal: z_normal(),
            major_axis: Point3 {
                x: major.0,
                y: major.1,
                z: major.2,
            },
            ratio,
            start,
            sweep,
        },
        id as i64,
    );
    entity.object.type_key = "AcDbEllipse".into();
    entity
}

fn xy_ellipse(id: u128, cx: f64, cy: f64, rx: f64, ratio: f64) -> DbEntity {
    model_ellipse(
        id,
        cx,
        cy,
        (rx, 0.0, 0.0),
        ratio,
        0.0,
        std::f64::consts::TAU,
    )
}

fn model_point(id: u128, x: f64, y: f64) -> DbEntity {
    ent(id, SemanticGeometry::Point(point(x, y)), id as i64)
}

fn execute(app: &mut Application, session: &mut SessionState, id: CommandId) {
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
    .expect("command");
}

fn detail_with(
    app: &mut Application,
    session: &mut SessionState,
    input: crate::DetailViewInput,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(input),
        },
    )
}

fn detail_circle(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    radius: f64,
) -> CadResult<CommandOutcome> {
    detail_with(
        app,
        session,
        crate::DetailViewInput::Circle {
            center: [cx, cy],
            radius,
            scale: None,
        },
    )
}

fn detail_rect(
    app: &mut Application,
    session: &mut SessionState,
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
) -> CadResult<CommandOutcome> {
    detail_with(
        app,
        session,
        crate::DetailViewInput::Rect {
            min: [x1, y1],
            max: [x2, y2],
            scale: None,
        },
    )
}

fn detail_poly(
    app: &mut Application,
    session: &mut SessionState,
    vertices: Vec<[f64; 2]>,
) -> CadResult<CommandOutcome> {
    detail_with(
        app,
        session,
        crate::DetailViewInput::Poly {
            vertices,
            scale: None,
        },
    )
}

fn detail_ellipse(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    rx: f64,
    ry: f64,
    angle_deg: f64,
) -> CadResult<CommandOutcome> {
    detail_with(
        app,
        session,
        crate::DetailViewInput::Ellipse {
            center: [cx, cy],
            rx,
            ry,
            angle_deg,
            scale: None,
        },
    )
}

fn app_with(entities: &[DbEntity]) -> (Application, SessionState) {
    let mut b = base_builder();
    for entity in entities {
        b.insert_entity(entity.clone()).unwrap();
    }
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    (app, session)
}

fn drawing_of(app: &Application) -> cad_db::DrawingDatabase {
    (*app.workspace.documents[&DocumentId(1)].drawing).clone()
}

fn detail_layer(drawing: &cad_db::DrawingDatabase) -> LayerId {
    drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer")
        .id
}

fn detail_lines(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<(f64, f64, f64, f64)> {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Line { start, end } => Some((start.x, start.y, end.x, end.y)),
            _ => None,
        })
        .collect()
}

fn detail_splines(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<DbEntity> {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Spline { .. }))
        .cloned()
        .collect()
}

fn exact_caret_spline(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> DbEntity {
    detail_splines(drawing, layer)
        .into_iter()
        .find(|entity| {
            matches!(
                &entity.geometry,
                SemanticGeometry::Spline { closed: false, .. }
            )
        })
        .expect("exact open SPLINE copy")
}

fn approx_message(outcome: &CommandOutcome) -> Option<&str> {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.detail_approx")
        .map(|diagnostic| diagnostic.message.as_str())
}

fn label_order(drawing: &cad_db::DrawingDatabase) -> i64 {
    drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } if text == "DETAIL A" => Some(entity.draw_order),
            _ => None,
        })
        .expect("DETAIL A label")
}

#[test]
fn open_spline_wholly_inside_circle_is_copied_exactly() {
    let source = model_open_spline(1);
    let (mut app, mut session) = app_with(&[source]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 15.0).expect("spline detail");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    assert!(
        detail_lines(&drawing, layer).is_empty(),
        "the exact SPLINE adds no sampled chords"
    );
    let splines = detail_splines(&drawing, layer);
    assert_eq!(splines.len(), 1, "only the source copy");
    let copy = &splines[0];
    assert_eq!(copy.object.type_key, "AcDbSpline");
    assert_eq!(copy.space, SpaceId::Model);
    assert_eq!(copy.layer, layer);
    assert_eq!(copy.draw_order, 8000);
    match &copy.geometry {
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } => {
            assert_eq!(*degree, 2);
            assert_eq!(*knots, cad_geometry::clamped_uniform_knots(3, 2));
            assert_eq!(*control_points, caret_points());
            assert_eq!(*weights, vec![1.0; 3]);
            assert!(!*closed);
        }
        other => panic!("expected a SPLINE, got {other:?}"),
    }
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
    assert!(approx_message(&outcome).is_none());
    assert_eq!(
        drawing
            .entities()
            .filter(|entity| entity.layer == layer)
            .count(),
        2,
        "the detail layer holds the exact SPLINE and the boundary CIRCLE"
    );
}

#[test]
fn curved_spline_inside_a_rotated_ellipse_boundary_is_exact() {
    let control_points = vec![
        point(0.0, 0.0),
        point(1.0, 3.0),
        point(3.0, 3.0),
        point(4.0, 0.0),
    ];
    let weights = vec![1.0, 2.0, 1.0, 1.0];
    let source = model_spline(1, 3, control_points.clone(), weights.clone(), false);
    let (mut app, mut session) = app_with(&[source]);
    let outcome =
        detail_ellipse(&mut app, &mut session, 0.0, 0.0, 10.0, 8.0, 30.0).expect("rotated");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    assert!(detail_lines(&drawing, layer).is_empty());
    let splines = detail_splines(&drawing, layer);
    assert_eq!(splines.len(), 1);
    let copy = &splines[0];
    assert_eq!(copy.object.type_key, "AcDbSpline");
    assert_eq!(copy.draw_order, 8000);
    match &copy.geometry {
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points: copied,
            weights: copied_weights,
            closed,
        } => {
            assert_eq!(*degree, 3);
            assert_eq!(*knots, cad_geometry::clamped_uniform_knots(4, 3));
            assert_eq!(*copied, control_points);
            assert_eq!(*copied_weights, weights);
            assert!(!*closed);
        }
        other => panic!("expected a SPLINE, got {other:?}"),
    }
    assert!(approx_message(&outcome).is_none());
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
}

#[test]
fn closed_spline_inside_keeps_its_closed_flag() {
    let control_points = vec![
        point(2.0, 0.0),
        point(4.0, -2.0),
        point(6.0, 0.0),
        point(4.0, 2.0),
        point(2.0, 0.0),
    ];
    let source = model_spline(1, 3, control_points.clone(), vec![1.0; 5], true);
    let (mut app, mut session) = app_with(&[source]);
    let outcome = detail_circle(&mut app, &mut session, 4.0, 0.0, 15.0).expect("closed spline");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    assert!(detail_lines(&drawing, layer).is_empty());
    let splines = detail_splines(&drawing, layer);
    assert_eq!(splines.len(), 1);
    let copy = &splines[0];
    assert_eq!(copy.object.type_key, "AcDbSpline");
    assert_eq!(copy.draw_order, 8000);
    match &copy.geometry {
        SemanticGeometry::Spline {
            degree,
            control_points: copied,
            weights,
            closed,
            ..
        } => {
            assert_eq!(*degree, 3);
            assert_eq!(*copied, control_points);
            assert_eq!(*weights, vec![1.0; 5]);
            assert!(*closed, "the closed flag is preserved");
        }
        other => panic!("expected a SPLINE, got {other:?}"),
    }
    assert!(approx_message(&outcome).is_none());
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
}

#[test]
fn crossing_spline_is_sampled_into_clipped_chords_and_counted() {
    let (mut app, mut session) = app_with(&[model_crossing_spline(1)]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("crossing spline");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(
        !lines.is_empty(),
        "the crossing spline is clipped to chords"
    );
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                x * x + y * y <= 100.0 + 1e-6,
                "clipped chord endpoint outside the r=10 disc: ({x}, {y})"
            );
        }
    }
    assert_eq!(detail_splines(&drawing, layer).len(), 0);
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
}
