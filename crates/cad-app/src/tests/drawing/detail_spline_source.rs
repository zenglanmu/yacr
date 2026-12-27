//! `DETAILVIEW` model source SPLINE (r189): an XY-plane spline whose sampled
//! points all lie inside the detail boundary with a `1e-6` margin is copied as
//! an exact SPLINE entity (same degree, knots, control points, weights and
//! closed flag; only the id, `DETAIL_<id>` layer and draw order change) and
//! emits no `drawing.detail_approx`. A spline touching or crossing the
//! boundary is sampled into clipped LINE chords and counted once by
//! `drawing.detail_approx`; a spline wholly outside contributes nothing.
//! Splines outside the model XY plane and splines with invalid NURBS data are
//! skipped without copying or counting.

use super::*;
use crate::tests::inquiry::app_from_builder;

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

#[test]
fn spline_wholly_outside_is_skipped_and_an_empty_detail_writes_nothing() {
    let outside = model_spline(
        1,
        2,
        vec![point(20.0, 0.0), point(22.0, 4.0), point(24.0, 0.0)],
        vec![1.0; 3],
        false,
    );
    let mut b = base_builder();
    b.insert_entity(outside).unwrap();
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

#[test]
fn rect_ellipse_and_poly_boundaries_copy_inside_and_approximate_crossing_splines() {
    // Rectangle boundary: the arch inside / the crossing arch.
    for crossing in [false, true] {
        let source = if crossing {
            model_crossing_spline(1)
        } else {
            model_open_spline(1)
        };
        let (mut app, mut session) = app_with(&[source]);
        let outcome =
            detail_rect(&mut app, &mut session, -10.0, -10.0, 10.0, 10.0).expect("rect spline");
        let drawing = drawing_of(&app);
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        if crossing {
            assert!(lines.len() > 4, "four edges plus clipped chords");
            assert_eq!(detail_splines(&drawing, layer).len(), 0);
            assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
        } else {
            assert_eq!(lines.len(), 4, "only the four boundary edges");
            let copy = exact_caret_spline(&drawing, layer);
            assert_eq!(copy.object.type_key, "AcDbSpline");
            assert_eq!(copy.draw_order, 8000);
            assert!(approx_message(&outcome).is_none());
            assert!(outcome.diagnostics[0].message.contains("(6 rows)"));
        }
    }

    // Rotated elliptical boundary: inside / crossing.
    for crossing in [false, true] {
        let source = if crossing {
            model_crossing_spline(1)
        } else {
            model_open_spline(1)
        };
        let (mut app, mut session) = app_with(&[source]);
        let outcome = detail_ellipse(&mut app, &mut session, 0.0, 0.0, 10.0, 8.0, 30.0)
            .expect("ellipse spline");
        let drawing = drawing_of(&app);
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        if crossing {
            assert!(
                !lines.is_empty(),
                "the crossing spline is clipped to chords"
            );
            assert_eq!(detail_splines(&drawing, layer).len(), 0);
            assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
        } else {
            assert!(lines.is_empty(), "only the exact copy and boundary ellipse");
            let copy = exact_caret_spline(&drawing, layer);
            assert_eq!(copy.object.type_key, "AcDbSpline");
            assert_eq!(copy.draw_order, 8000);
            assert!(approx_message(&outcome).is_none());
            assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
        }
    }

    // Polygon boundary (square): inside / crossing.
    for crossing in [false, true] {
        let source = if crossing {
            model_crossing_spline(1)
        } else {
            model_open_spline(1)
        };
        let (mut app, mut session) = app_with(&[source]);
        let outcome = detail_poly(
            &mut app,
            &mut session,
            vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]],
        )
        .expect("poly spline");
        let drawing = drawing_of(&app);
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        if crossing {
            assert!(lines.len() > 4, "four polygon edges plus clipped chords");
            assert_eq!(detail_splines(&drawing, layer).len(), 0);
            assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
        } else {
            assert_eq!(lines.len(), 4, "only the four polygon edges");
            let copy = exact_caret_spline(&drawing, layer);
            assert_eq!(copy.object.type_key, "AcDbSpline");
            assert_eq!(copy.draw_order, 8000);
            assert!(approx_message(&outcome).is_none());
            assert!(outcome.diagnostics[0].message.contains("(6 rows)"));
        }
    }
}

#[test]
fn non_xy_and_invalid_splines_are_skipped() {
    // Control points above the model XY plane: skipped even though the XY
    // image overlaps the boundary.
    let out_of_plane = model_spline(
        1,
        2,
        vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 5.0,
            },
            Point3 {
                x: 2.0,
                y: 4.0,
                z: 5.0,
            },
            Point3 {
                x: 4.0,
                y: 0.0,
                z: 5.0,
            },
        ],
        vec![1.0; 3],
        false,
    );
    let mut b = base_builder();
    b.insert_entity(out_of_plane).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let error = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect_err("z skip");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    assert!(!app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));

    let invalid = [
        // Fewer than two control points.
        model_spline_raw(
            1,
            1,
            vec![0.0, 0.0, 1.0],
            vec![point(1.0, 2.0)],
            vec![1.0],
            false,
        ),
        // Degree 0.
        model_spline_raw(
            1,
            0,
            vec![0.0, 0.0, 1.0],
            vec![point(0.0, 0.0), point(2.0, 0.0)],
            vec![1.0, 1.0],
            false,
        ),
        // Non-finite control point, knot and weight.
        model_spline(
            1,
            2,
            vec![point(0.0, 0.0), point(f64::NAN, 1.0), point(4.0, 0.0)],
            vec![1.0; 3],
            false,
        ),
        model_spline_raw(
            1,
            2,
            vec![0.0, 0.0, 0.0, f64::NAN, 1.0, 1.0],
            caret_points(),
            vec![1.0; 3],
            false,
        ),
        model_spline(1, 2, caret_points(), vec![1.0, f64::NAN, 1.0], false),
        // Non-positive weight.
        model_spline(1, 2, caret_points(), vec![1.0, 0.0, 1.0], false),
        // Wrong weight and knot lengths.
        model_spline(1, 2, caret_points(), vec![1.0, 1.0], false),
        model_spline_raw(
            1,
            2,
            vec![0.0, 0.0, 1.0, 1.0],
            caret_points(),
            vec![1.0; 3],
            false,
        ),
        // Non-monotone knot vector.
        model_spline_raw(
            1,
            2,
            vec![0.0, 0.0, 0.0, 1.0, 0.5, 1.0],
            caret_points(),
            vec![1.0; 3],
            false,
        ),
    ];
    for geometry in invalid {
        let mut b = base_builder();
        // A model line far outside the boundary keeps MAKEDRAWING's model
        // bounds non-empty; the detail boundary still receives nothing.
        b.insert_entity(model_line(90, (100.0, 100.0), (101.0, 101.0)))
            .unwrap();
        b.insert_entity(geometry).unwrap();
        let (mut app, mut session, _) = app_from_builder(b);
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let error = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0)
            .expect_err("invalid spline is skipped");
        assert!(
            format!("{error}").contains("drawing.detail_empty"),
            "{error}"
        );
    }

    // Mixed out-of-plane spline + LINE: the line is copied, the spline skipped.
    let out_of_plane = model_spline(
        1,
        2,
        vec![
            Point3 {
                x: 0.0,
                y: 0.0,
                z: 5.0,
            },
            Point3 {
                x: 2.0,
                y: 4.0,
                z: 5.0,
            },
            Point3 {
                x: 4.0,
                y: 0.0,
                z: 5.0,
            },
        ],
        vec![1.0; 3],
        false,
    );
    let (mut app, mut session) = app_with(&[out_of_plane, model_line(2, (-1.0, 0.0), (1.0, 0.0))]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("mixed skip");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    assert_eq!(detail_lines(&drawing, layer).len(), 1);
    assert_eq!(detail_splines(&drawing, layer).len(), 0);
    assert!(approx_message(&outcome).is_none());
    // 1 LINE copy + boundary CIRCLE + DETAIL A.
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
}

#[test]
fn mixed_exact_curve_sources_and_approximations_keep_order_and_count_only_approx() {
    let pi = std::f64::consts::PI;
    let frac_pi_2 = std::f64::consts::FRAC_PI_2;
    let (mut app, mut session) = app_with(&[
        model_circle(1, 0.0, 0.0, 3.0),
        model_arc(2, 8.0, 0.0, 5.0, frac_pi_2, pi),
        model_open_spline(3),
        xy_ellipse(4, 0.0, 0.0, 4.0, 0.5),
        model_arc(5, 8.0, 0.0, 5.0, -frac_pi_2, pi),
        model_crossing_spline(6),
        model_point(7, 1.0, 1.0),
    ]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("mixed detail");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(lines.len() > 1, "two approximated curves contribute chords");
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .collect();
    let exact_circle = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { radius, .. } if (*radius - 3.0).abs() < 1e-12 => {
                Some(*entity)
            }
            _ => None,
        })
        .expect("exact CIRCLE copy");
    let exact_arc = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Arc {
                radius,
                start,
                sweep,
                ..
            } if (*radius - 5.0).abs() < 1e-12
                && (*start - frac_pi_2).abs() < 1e-12
                && (*sweep - pi).abs() < 1e-12 =>
            {
                Some(*entity)
            }
            _ => None,
        })
        .expect("exact ARC copy");
    let exact_spline = exact_caret_spline(&drawing, layer);
    let exact_ellipse = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Ellipse { ratio, .. } if (*ratio - 0.5).abs() < 1e-12 => {
                Some(*entity)
            }
            _ => None,
        })
        .expect("exact ELLIPSE copy");
    let border = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { radius, .. } if (*radius - 10.0).abs() < 1e-12 => {
                Some(*entity)
            }
            _ => None,
        })
        .expect("boundary circle");
    // Order: sampled segments, the point, the exact CIRCLE, exact ARC, exact
    // SPLINE, exact ELLIPSE, boundary CIRCLE, then the DETAIL A label.
    let base = 8000 + lines.len() as i64;
    assert_eq!(exact_circle.draw_order, base + 1);
    assert_eq!(exact_arc.draw_order, base + 2);
    assert_eq!(exact_spline.draw_order, base + 3);
    assert_eq!(exact_ellipse.draw_order, base + 4);
    assert_eq!(border.draw_order, base + 5);
    assert_eq!(label_order(&drawing), base + 6);
    // lines + point + 4 exact curves + boundary CIRCLE + DETAIL A label.
    let detail_rows = lines.len() + 1 + 4 + 1 + 1;
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(
        outcome.diagnostics[0]
            .message
            .contains(&format!("({detail_rows} rows)")),
        "{}",
        outcome.diagnostics[0].message
    );
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(outcome.diagnostics[1].message, TWO_APPROXIMATED_CURVES);
    assert_eq!(
        rows.iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Spline { .. }))
            .count(),
        1,
        "only the inside spline is an exact SPLINE"
    );
}

#[test]
fn exact_spline_source_copy_survives_save_and_reinstall() {
    use crate::host::HostController;
    use crate::PersistenceState;
    let mut source = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    let document = source.document_id;
    let mut b = base_builder();
    b.insert_entity(model_open_spline(1)).unwrap();
    source
        .application
        .workspace
        .documents
        .get_mut(&document)
        .expect("document")
        .drawing = std::sync::Arc::new(b.finish().unwrap());
    let viewport = source.viewport_id;
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::MakeDrawing,
                document,
                viewport,
                payload: CommandPayload::None,
            },
        )
        .expect("drawing");
    source
        .application
        .execute(
            &mut source.session,
            Command {
                schema_version: 1,
                id: CommandId::DetailView,
                document,
                viewport,
                payload: CommandPayload::DetailView(crate::DetailViewInput::Circle {
                    center: [0.0, 0.0],
                    radius: 15.0,
                    scale: None,
                }),
            },
        )
        .expect("detail view");
    let snapshot = source.snapshot_document().expect("snapshot");
    let mut reopened = HostController::with_blank_document([800.0, 600.0]).expect("blank");
    reopened
        .install_snapshot(
            &snapshot,
            PersistenceState::untitled(),
            Some("detail-spline-source".into()),
        )
        .expect("install");
    let drawing = reopened.drawing().expect("drawing");
    let detail = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAIL_"))
        .expect("detail layer");
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == detail.id)
        .collect();
    assert_eq!(rows.len(), 2, "exact SPLINE + boundary CIRCLE");
    let exact = detail_splines(&drawing, detail.id);
    assert_eq!(exact.len(), 1);
    assert_eq!(exact[0].object.type_key, "AcDbSpline");
    assert_eq!(exact[0].layer, detail.id);
    assert_eq!(exact[0].space, SpaceId::Model);
    match &exact[0].geometry {
        SemanticGeometry::Spline {
            degree,
            control_points,
            weights,
            closed,
            ..
        } => {
            assert_eq!(*degree, 2);
            assert_eq!(*control_points, caret_points());
            assert_eq!(*weights, vec![1.0; 3]);
            assert!(!*closed);
        }
        other => panic!("expected a SPLINE, got {other:?}"),
    }
    assert!(rows.iter().any(|entity| matches!(
        &entity.geometry,
        SemanticGeometry::Circle { radius, .. } if (*radius - 15.0).abs() < 1e-12
    )));
}
