
const TAU: f64 = std::f64::consts::TAU;
const PI: f64 = std::f64::consts::PI;
const FRAC_PI_2: f64 = std::f64::consts::FRAC_PI_2;
const ONE_APPROXIMATED_ELLIPSE: &str =
    "DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations";
const TWO_APPROXIMATED_ELLIPSES: &str =
    "DETAILVIEW: copied 2 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations";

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

#[allow(clippy::too_many_arguments)]
fn model_ellipse(
    id: u128,
    cx: f64,
    cy: f64,
    normal: Point3,
    major: (f64, f64, f64),
    ratio: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    let mut entity = ent(
        id,
        SemanticGeometry::Ellipse {
            center: point(cx, cy),
            normal,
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
    model_ellipse(id, cx, cy, z_normal(), (rx, 0.0, 0.0), ratio, 0.0, TAU)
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

fn ellipse_count(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> usize {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Ellipse { .. }))
        .count()
}

#[allow(clippy::too_many_arguments)]
fn exact_ellipse(
    drawing: &cad_db::DrawingDatabase,
    layer: LayerId,
    cx: f64,
    cy: f64,
    major: (f64, f64),
    ratio: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Ellipse {
                center,
                major_axis,
                ratio: r,
                start: s,
                sweep: sw,
                ..
            } if (center.x - cx).abs() < 1e-9
                && (center.y - cy).abs() < 1e-9
                && center.z.abs() < 1e-9
                && (major_axis.x - major.0).abs() < 1e-9
                && (major_axis.y - major.1).abs() < 1e-9
                && major_axis.z.abs() < 1e-9
                && (*r - ratio).abs() < 1e-12
                && (*s - start).abs() < 1e-12
                && (*sw - sweep).abs() < 1e-12 =>
            {
                Some(entity.clone())
            }
            _ => None,
        })
        .unwrap_or_else(|| {
            panic!("exact ELLIPSE copy at ({cx}, {cy}) major={major:?} ratio={ratio}")
        })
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
fn circle_boundary_copies_an_xy_ellipse_exactly() {
    let (mut app, mut session) = app_with(&[xy_ellipse(1, 0.0, 0.0, 5.0, 0.5)]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("ellipse detail");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    assert!(
        detail_lines(&drawing, layer).is_empty(),
        "the exact ELLIPSE adds no sampled chords"
    );
    let exact = exact_ellipse(&drawing, layer, 0.0, 0.0, (5.0, 0.0), 0.5, 0.0, TAU);
    assert_eq!(exact.object.type_key, "AcDbEllipse");
    assert_eq!(exact.space, SpaceId::Model);
    assert_eq!(exact.layer, layer);
    assert_eq!(exact.draw_order, 8000);
    match &exact.geometry {
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            assert_eq!((center.x, center.y, center.z), (0.0, 0.0, 0.0));
            assert_eq!((normal.x, normal.y, normal.z), (0.0, 0.0, 1.0));
            assert_eq!((major_axis.x, major_axis.y, major_axis.z), (5.0, 0.0, 0.0));
            assert_eq!(*ratio, 0.5);
            assert_eq!(*start, 0.0);
            assert_eq!(*sweep, TAU);
        }
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
    assert_eq!(ellipse_count(&drawing, layer), 1, "only the source copy");
    // exact ELLIPSE + boundary CIRCLE + DETAIL A.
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
        "the detail layer holds the exact ELLIPSE and the boundary CIRCLE"
    );
}

#[test]
fn rotated_major_axis_ellipse_is_copied_exactly() {
    let angle = std::f64::consts::FRAC_PI_6;
    let major = (5.0 * angle.cos(), 5.0 * angle.sin());
    let source = model_ellipse(
        1,
        0.0,
        0.0,
        z_normal(),
        (major.0, major.1, 0.0),
        0.5,
        0.0,
        TAU,
    );
    let (mut app, mut session) = app_with(&[source]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 6.0).expect("rotated ellipse");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    assert!(detail_lines(&drawing, layer).is_empty());
    let exact = exact_ellipse(&drawing, layer, 0.0, 0.0, major, 0.5, 0.0, TAU);
    assert_eq!(exact.object.type_key, "AcDbEllipse");
    assert_eq!(exact.draw_order, 8000);
    match &exact.geometry {
        SemanticGeometry::Ellipse {
            normal,
            major_axis,
            ratio,
            ..
        } => {
            assert_eq!((normal.x, normal.y, normal.z), (0.0, 0.0, 1.0));
            assert!((major_axis.x - 5.0 * angle.cos()).abs() < 1e-12);
            assert!((major_axis.y - 5.0 * angle.sin()).abs() < 1e-12);
            assert_eq!(major_axis.z, 0.0);
            assert_eq!(*ratio, 0.5);
        }
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
    assert!(approx_message(&outcome).is_none());
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
}

#[test]
fn partial_ellipse_arc_inside_keeps_its_original_parameters() {
    let source = model_ellipse(
        1,
        2.0,
        2.0,
        z_normal(),
        (4.0, 0.0, 0.0),
        0.5,
        0.5,
        FRAC_PI_2,
    );
    let (mut app, mut session) = app_with(&[source]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("ellipse arc");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    assert!(detail_lines(&drawing, layer).is_empty());
    let exact = exact_ellipse(&drawing, layer, 2.0, 2.0, (4.0, 0.0), 0.5, 0.5, FRAC_PI_2);
    assert_eq!(exact.object.type_key, "AcDbEllipse");
    assert_eq!(exact.draw_order, 8000);
    match &exact.geometry {
        SemanticGeometry::Ellipse { start, sweep, .. } => {
            assert_eq!(*start, 0.5);
            assert_eq!(*sweep, FRAC_PI_2);
        }
        other => panic!("expected an ELLIPSE, got {other:?}"),
    }
    assert!(approx_message(&outcome).is_none());
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
}

#[test]
fn crossing_ellipse_is_sampled_into_clipped_chords_and_counted() {
    let (mut app, mut session) = app_with(&[xy_ellipse(1, 8.0, 0.0, 5.0, 0.5)]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("crossing ellipse");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(
        !lines.is_empty(),
        "the crossing ellipse is clipped to chords"
    );
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                x * x + y * y <= 100.0 + 1e-6,
                "clipped chord endpoint outside the r=10 disc: ({x}, {y})"
            );
        }
    }
    assert_eq!(
        ellipse_count(&drawing, layer),
        0,
        "the crossing ellipse is not copied exactly"
    );
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_ELLIPSE));
}

#[test]
fn ellipse_wholly_outside_is_skipped_and_an_empty_detail_writes_nothing() {
    let mut b = base_builder();
    b.insert_entity(xy_ellipse(1, 20.0, 0.0, 5.0, 0.5)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let entities_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    let error = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect_err("empty detail");
    let text = format!("{error}");
    assert!(text.contains("drawing.detail_empty"), "{text}");
    assert!(
        text.contains(
            "the detail circle contains no model LINE/POLYLINE/CIRCLE/ARC/ELLIPSE/SPLINE/POINT geometry"
        ),
        "{text}"
    );
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    assert_eq!(drawing.revision(), before);
    assert_eq!(drawing.entities().count(), entities_before);
    assert!(!drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));
}
