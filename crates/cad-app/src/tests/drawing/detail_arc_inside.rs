//! `DETAILVIEW` tests for the arc-segment inside decision (r179): a model ARC
//! that lies wholly inside the detail boundary is copied as an exact ARC even
//! when its full circle leaves the boundary (r174 copied it only when the
//! whole circle was inside). The circle and rectangle boundaries are exact;
//! the ellipse and polygon boundaries sample the arc conservatively. Full-turn
//! arcs keep the whole-circle decision, and negative sweeps and arcs crossing
//! angle 0 are judged on their actual parameter interval.

use super::*;
use crate::tests::inquiry::app_from_builder;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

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

fn model_circle(id: u128, cx: f64, cy: f64, radius: f64) -> DbEntity {
    ent(
        id,
        SemanticGeometry::Circle {
            center: point(cx, cy),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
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
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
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

fn detail_circle(
    app: &mut Application,
    session: &mut SessionState,
    cx: f64,
    cy: f64,
    radius: f64,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Circle {
                center: [cx, cy],
                radius,
                scale: None,
            }),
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
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Rect {
                min: [x1, y1],
                max: [x2, y2],
                scale: None,
            }),
        },
    )
}

fn detail_poly(
    app: &mut Application,
    session: &mut SessionState,
    vertices: Vec<[f64; 2]>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Poly {
                vertices,
                scale: None,
            }),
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
    app.execute(
        session,
        Command {
            schema_version: 1,
            id: CommandId::DetailView,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::DetailView(crate::DetailViewInput::Ellipse {
                center: [cx, cy],
                rx,
                ry,
                angle_deg,
                scale: None,
            }),
        },
    )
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

fn exact_arc(
    drawing: &cad_db::DrawingDatabase,
    layer: LayerId,
    cx: f64,
    cy: f64,
    radius: f64,
    start: f64,
    sweep: f64,
) -> DbEntity {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Arc {
                center,
                radius: r,
                start: s,
                sweep: sw,
                ..
            } => {
                let same_point = (center.x - cx).abs() < 1e-12
                    && (center.y - cy).abs() < 1e-12
                    && (center.z).abs() < 1e-12;
                if same_point
                    && (*r - radius).abs() < 1e-12
                    && (*s - start).abs() < 1e-12
                    && (*sw - sweep).abs() < 1e-12
                {
                    Some(entity.clone())
                } else {
                    None
                }
            }
            _ => None,
        })
        .unwrap_or_else(|| {
            panic!("exact ARC copy at ({cx}, {cy}) r={radius} start={start} sweep={sweep}")
        })
}

fn arc_entities(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> usize {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Arc { .. }))
        .count()
}

fn approx_message(outcome: &CommandOutcome) -> Option<&str> {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.detail_approx")
        .map(|diagnostic| diagnostic.message.as_str())
}

const ONE_APPROXIMATED_CURVE: &str =
    "DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations";

#[test]
fn circle_boundary_copies_an_arc_inside_even_when_its_full_circle_leaves() {
    // Arc center (8,0) r=5, left half (x in [3,8], y in [-5,5]): every arc
    // point is at most sqrt(89) ~= 9.434 from the origin, inside the r=10
    // boundary; the full circle reaches 8+5=13 > 10, so the r174 whole-circle
    // test left it approximated.
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 8.0, 0.0, 5.0, FRAC_PI_2, PI))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("arc detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    assert!(
        detail_lines(&drawing, layer).is_empty(),
        "the exact ARC adds no sampled chords"
    );
    let exact = exact_arc(&drawing, layer, 8.0, 0.0, 5.0, FRAC_PI_2, PI);
    assert_eq!(exact.object.type_key, "AcDbArc");
    assert_eq!(exact.space, SpaceId::Model);
    assert_eq!(exact.layer, layer);
    assert_eq!(exact.draw_order, 8000);
    assert_eq!(exact_arc_normals(&exact), (0.0, 0.0, 1.0));
    // exact ARC + boundary CIRCLE + DETAIL A.
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
    assert!(approx_message(&outcome).is_none());
}

fn exact_arc_normals(entity: &DbEntity) -> (f64, f64, f64) {
    match &entity.geometry {
        SemanticGeometry::Arc { normal, .. } => (normal.x, normal.y, normal.z),
        other => panic!("expected an ARC, got {other:?}"),
    }
}

#[test]
fn circle_boundary_keeps_an_arc_that_leaves_the_boundary_as_chords() {
    // Right half of the same circle: it reaches (13,0) outside the r=10 disc.
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 8.0, 0.0, 5.0, -FRAC_PI_2, PI))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("arc detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(!lines.is_empty(), "the crossing arc is clipped to chords");
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                x * x + y * y <= 100.0 + 1e-6,
                "clipped chord endpoint outside the r=10 disc: ({x}, {y})"
            );
        }
    }
    assert_eq!(
        arc_entities(&drawing, layer),
        0,
        "the crossing arc is not copied exactly"
    );
    assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
}

#[test]
fn rect_boundary_copies_the_inside_half_arc_and_approximates_the_crossing_half() {
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 8.0, 0.0, 5.0, FRAC_PI_2, PI))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome =
        detail_rect(&mut app, &mut session, -10.0, -10.0, 10.0, 10.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert_eq!(lines.len(), 4, "four boundary edges only, no arc chords");
    let exact = exact_arc(&drawing, layer, 8.0, 0.0, 5.0, FRAC_PI_2, PI);
    assert_eq!(exact.object.type_key, "AcDbArc");
    assert_eq!(exact.draw_order, 8000);
    // exact ARC + four boundary edges + DETAIL A.
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(outcome.diagnostics[0].message.contains("(6 rows)"));
    assert!(approx_message(&outcome).is_none());

    // Right half: x reaches 13 > 10, so the whole-circle test failed before
    // and the arc still crosses the rectangle.
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 8.0, 0.0, 5.0, -FRAC_PI_2, PI))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome =
        detail_rect(&mut app, &mut session, -10.0, -10.0, 10.0, 10.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(
        lines.len() > 4,
        "four boundary edges plus clipped arc chords, got {}",
        lines.len()
    );
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                (-10.0 - 1e-6..=10.0 + 1e-6).contains(&x)
                    && (-10.0 - 1e-6..=10.0 + 1e-6).contains(&y),
                "clipped chord endpoint outside the rectangle: ({x}, {y})"
            );
        }
    }
    assert_eq!(arc_entities(&drawing, layer), 0);
    assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
}

fn ellipse_detail_case(angle_deg: f64) -> (f64, f64, f64) {
    let rotation = angle_deg.to_radians();
    let (sin, cos) = rotation.sin_cos();
    (16.0 * cos, 16.0 * sin, rotation + FRAC_PI_2)
}

#[test]
fn ellipse_boundaries_copy_an_inside_arc_exactly_for_axis_aligned_and_rotated_forms() {
    // Boundary ellipse rx=20, ry=10. The arc center is 16 along the major axis
    // with r=5 and the half-circle toward the ellipse center: the arc stays
    // within u^2+v^2 <= 0.89 while the full circle reaches (21,0) -> 1.05^2 > 1.
    for angle_deg in [0.0, 30.0] {
        let (cx, cy, start) = ellipse_detail_case(angle_deg);
        let mut b = base_builder();
        b.insert_entity(model_arc(1, cx, cy, 5.0, start, PI))
            .unwrap();
        let (mut app, mut session, _) = app_from_builder(b);
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let outcome = detail_ellipse(&mut app, &mut session, 0.0, 0.0, 20.0, 10.0, angle_deg)
            .expect("ellipse detail");
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let layer = detail_layer(&drawing);
        assert!(
            detail_lines(&drawing, layer).is_empty(),
            "angle {angle_deg}: the exact ARC adds no chords"
        );
        let exact = exact_arc(&drawing, layer, cx, cy, 5.0, start, PI);
        assert_eq!(exact.object.type_key, "AcDbArc");
        assert_eq!(exact.space, SpaceId::Model);
        assert_eq!(exact.layer, layer);
        assert_eq!(exact.draw_order, 8000);
        // exact ARC + boundary ELLIPSE + DETAIL A.
        assert_eq!(outcome.diagnostics.len(), 1);
        assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
        assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
        assert!(approx_message(&outcome).is_none());
    }
}

#[test]
fn ellipse_boundaries_keep_a_crossing_arc_as_chords() {
    for angle_deg in [0.0, 30.0] {
        let (cx, cy, start) = ellipse_detail_case(angle_deg);
        let mut b = base_builder();
        b.insert_entity(model_arc(1, cx, cy, 5.0, start + PI, PI))
            .unwrap();
        let (mut app, mut session, _) = app_from_builder(b);
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let outcome = detail_ellipse(&mut app, &mut session, 0.0, 0.0, 20.0, 10.0, angle_deg)
            .expect("ellipse detail");
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        assert!(
            !lines.is_empty(),
            "angle {angle_deg}: the crossing arc is clipped to chords"
        );
        let (sin, cos) = angle_deg.to_radians().sin_cos();
        for (x1, y1, x2, y2) in &lines {
            for (x, y) in [(*x1, *y1), (*x2, *y2)] {
                let u = (x * cos + y * sin) / 20.0;
                let v = (-x * sin + y * cos) / 10.0;
                assert!(
                    u * u + v * v <= 1.0 + 1e-6,
                    "angle {angle_deg}: clipped chord endpoint outside the ellipse: ({x}, {y})"
                );
            }
        }
        assert_eq!(
            arc_entities(&drawing, layer),
            0,
            "angle {angle_deg}: the crossing arc is not copied exactly"
        );
        assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
    }
}

#[test]
fn polygon_boundary_copies_a_contained_arc_and_approximates_touching_or_crossing_ones() {
    let square = || vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]];
    // Left half of a r=5 circle centered on (cx, 0): x in [cx-5, cx].
    // cx=8: x in [3,8], y in [-5,5] strictly inside the square, full circle
    // rightmost x=13 > 10 -> exact arc only via the segment test.
    // cx=10: endpoints (10, -5)/(10, 5) touch the x=10 edge -> conservative
    // strict interior fails -> approximation.
    // cx=12: the arc crosses the x=10 edge -> approximation.
    for (cx, expect_exact) in [(8.0, true), (10.0, false), (12.0, false)] {
        let mut b = base_builder();
        b.insert_entity(model_arc(1, cx, 0.0, 5.0, FRAC_PI_2, PI))
            .unwrap();
        let (mut app, mut session, _) = app_from_builder(b);
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let shape = square();
        let outcome = detail_poly(&mut app, &mut session, shape.clone()).expect("poly detail");
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        if expect_exact {
            assert_eq!(lines.len(), 4, "cx {cx}: four boundary edges only");
            let exact = exact_arc(&drawing, layer, cx, 0.0, 5.0, FRAC_PI_2, PI);
            assert_eq!(exact.object.type_key, "AcDbArc");
            assert_eq!(exact.space, SpaceId::Model);
            assert_eq!(exact.layer, layer);
            assert_eq!(exact.draw_order, 8000);
            // exact ARC + four boundary edges + DETAIL A.
            assert_eq!(outcome.diagnostics.len(), 1);
            assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
            assert!(outcome.diagnostics[0].message.contains("(6 rows)"));
            assert!(approx_message(&outcome).is_none());
        } else {
            assert!(
                lines.len() > 4,
                "cx {cx}: four boundary edges plus clipped arc chords, got {}",
                lines.len()
            );
            for (x1, y1, x2, y2) in &lines {
                for (x, y) in [(*x1, *y1), (*x2, *y2)] {
                    assert!(
                        crate::app_drawing_detail_poly::point_in_or_on_polygon((x, y), &shape),
                        "cx {cx}: clipped chord endpoint outside the polygon: ({x}, {y})"
                    );
                }
            }
            assert_eq!(arc_entities(&drawing, layer), 0);
            assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
        }
    }
}

#[test]
fn full_turn_arcs_keep_the_whole_circle_decision() {
    // Whole circle inside the r=10 boundary: exact ARC (geometry stays an ARC
    // with its TAU sweep), no sampled chords.
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 0.0, 0.0, 4.0, 0.0, TAU))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("arc detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    assert!(detail_lines(&drawing, layer).is_empty());
    let exact = exact_arc(&drawing, layer, 0.0, 0.0, 4.0, 0.0, TAU);
    assert_eq!(exact.object.type_key, "AcDbArc");
    assert!(approx_message(&outcome).is_none());

    // Full circle centered (8,0) r=4 reaches (12,0) > 10: the whole-circle
    // decision fails and the TAU arc is sampled and clipped as before.
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 8.0, 0.0, 4.0, 0.0, TAU))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("arc detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(!lines.is_empty(), "the crossing full-turn arc is clipped");
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(x * x + y * y <= 100.0 + 1e-6);
        }
    }
    assert_eq!(arc_entities(&drawing, layer), 0);
    assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
}

#[test]
fn negative_sweeps_and_arcs_crossing_angle_zero_are_judged_on_their_interval() {
    // Negative sweep inside: start 3π/2, sweep -π is the same left half
    // (stronger than the bounding circle of radius sqrt(89) ~= 9.434 < 10).
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 8.0, 0.0, 5.0, 3.0 * FRAC_PI_2, -PI))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("arc detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    assert!(detail_lines(&drawing, layer).is_empty());
    let exact = exact_arc(&drawing, layer, 8.0, 0.0, 5.0, 3.0 * FRAC_PI_2, -PI);
    assert_eq!(exact.object.type_key, "AcDbArc");
    assert!(approx_message(&outcome).is_none());

    // Negative sweep outside: start π/2, sweep -π is the right half that
    // reaches (13,0) > 10.
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 8.0, 0.0, 5.0, FRAC_PI_2, -PI))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("arc detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    assert!(!detail_lines(&drawing, layer).is_empty());
    assert_eq!(arc_entities(&drawing, layer), 0);
    assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));

    // Arc crossing angle 0 (start 5.5, sweep 1.5 -> t in [5.5, 7.0], crossing
    // 2π at 6.283) inside a tight rectangle: x in [~11.543, 13],
    // y in [~-3.527, ~3.285], so it fits x in [4, 13.5], y in [-4, 4] while
    // the full circle (x in [3, 13], y in [-5, 5]) does not.
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 8.0, 0.0, 5.0, 5.5, 1.5))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_rect(&mut app, &mut session, 4.0, -4.0, 13.5, 4.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    assert_eq!(
        detail_lines(&drawing, layer).len(),
        4,
        "four boundary edges only for the wrapped inside arc"
    );
    let exact = exact_arc(&drawing, layer, 8.0, 0.0, 5.0, 5.5, 1.5);
    assert_eq!(exact.object.type_key, "AcDbArc");
    assert!(approx_message(&outcome).is_none());

    // The same wrapped arc against an r=12.5 circle boundary: its points span
    // distances ~12.07..13 from the origin (it includes t = 2π -> (13,0)), so
    // the arc crosses the boundary and stays approximated.
    let mut b = base_builder();
    b.insert_entity(model_arc(1, 8.0, 0.0, 5.0, 5.5, 1.5))
        .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 12.5).expect("arc detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    assert!(!detail_lines(&drawing, layer).is_empty());
    assert_eq!(arc_entities(&drawing, layer), 0);
    assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_CURVE));
}

#[test]
fn mixed_detail_orders_exact_and_approximated_arcs_and_counts_only_approximated_ones() {
    let mut b = base_builder();
    // Exact CIRCLE (0,0) r=3, exact ARC left half at (8,0) r=5 (new r179
    // rule), approximated ARC right half at (8,0) r=5, and an inside POINT.
    b.insert_entity(model_circle(1, 0.0, 0.0, 3.0)).unwrap();
    b.insert_entity(model_arc(2, 8.0, 0.0, 5.0, FRAC_PI_2, PI))
        .unwrap();
    b.insert_entity(model_arc(3, 8.0, 0.0, 5.0, -FRAC_PI_2, PI))
        .unwrap();
    b.insert_entity(model_point(4, 1.0, 1.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("mixed detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(
        lines.len() > 1,
        "the clipped partial arc chords, got {}",
        lines.len()
    );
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
    let exact_arc_row = exact_arc(&drawing, layer, 8.0, 0.0, 5.0, FRAC_PI_2, PI);
    let border = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { radius, .. } if (*radius - 10.0).abs() < 1e-12 => {
                Some(*entity)
            }
            _ => None,
        })
        .expect("boundary circle");
    // Order: sampled segment copies, the point, the exact CIRCLE, the exact
    // ARC, the boundary CIRCLE, then the DETAIL A label.
    let base = 8000 + lines.len() as i64;
    assert_eq!(exact_circle.draw_order, base + 1);
    assert_eq!(exact_arc_row.draw_order, base + 2);
    assert_eq!(border.draw_order, base + 3);
    let label = drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } if text == "DETAIL A" => Some(entity.draw_order),
            _ => None,
        })
        .expect("DETAIL A label");
    assert_eq!(label, base + 4);
    // lines + point + 2 exact curves + boundary CIRCLE + DETAIL A label.
    let detail_rows = lines.len() + 1 + 2 + 1 + 1;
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
    assert_eq!(
        outcome.diagnostics[1].message,
        "DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations"
    );
    assert_eq!(
        arc_entities(&drawing, layer),
        1,
        "only the inside half arc is an exact ARC"
    );
}
