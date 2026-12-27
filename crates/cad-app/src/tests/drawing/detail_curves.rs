//! `DETAILVIEW` copies a model CIRCLE/ARC wholly inside the boundary as an
//! exact CIRCLE/ARC entity, samples the partially crossing curves into clipped
//! LINE-segment approximations (`drawing.detail_approx`) and copies model
//! POINT entities inside or on the boundary as POINT entities, for the circle,
//! rectangle, rotated-ellipse and concave polygon boundary forms.

use super::*;
use crate::tests::inquiry::app_from_builder;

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

fn sheet(app: &Application) -> LayoutId {
    let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
    drawing.layouts().next().expect("sheet").id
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

fn detail_points(drawing: &cad_db::DrawingDatabase, layer: LayerId) -> Vec<(f64, f64)> {
    drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Point(position) => Some((position.x, position.y)),
            _ => None,
        })
        .collect()
}

fn has_line(lines: &[(f64, f64, f64, f64)], a: (f64, f64), b: (f64, f64)) -> bool {
    lines.iter().any(|(x1, y1, x2, y2)| {
        ((*x1 - a.0).abs() < 1e-9
            && (*y1 - a.1).abs() < 1e-9
            && (*x2 - b.0).abs() < 1e-9
            && (*y2 - b.1).abs() < 1e-9)
            || ((*x1 - b.0).abs() < 1e-9
                && (*y1 - b.1).abs() < 1e-9
                && (*x2 - a.0).abs() < 1e-9
                && (*y2 - a.1).abs() < 1e-9)
    })
}

fn curves_app() -> (Application, SessionState) {
    let mut b = base_builder();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(-10.0, 0.0),
            end: point(10.0, 0.0),
        },
        1,
    ))
    .unwrap();
    // Fully inside the r=8 boundary: copied as an exact CIRCLE.
    b.insert_entity(model_circle(2, 0.0, 0.0, 5.0)).unwrap();
    // Center (6,0) r=4: sampled points k=14..=50 (37 points) are inside the
    // r=8 disc, giving 36 inside chords plus 2 boundary-crossing clipped
    // chords = 38 copies.
    b.insert_entity(model_circle(3, 6.0, 0.0, 4.0)).unwrap();
    // Center (4,0) r=6, sweep pi/2: 16 sampled chords; only k=14..=16 points
    // are inside, so 2 inside chords plus 1 clipped crossing chord = 3 copies.
    b.insert_entity(model_arc(
        4,
        4.0,
        0.0,
        6.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    ))
    .unwrap();
    // Fully outside the boundary: no copy and not counted in detail_approx.
    b.insert_entity(model_arc(
        5,
        20.0,
        0.0,
        5.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    ))
    .unwrap();
    b.insert_entity(model_point(6, 0.0, 0.0)).unwrap();
    b.insert_entity(model_point(7, 8.0, 0.0)).unwrap();
    b.insert_entity(model_point(8, 9.0, 0.0)).unwrap();
    let (app, session, _) = app_from_builder(b);
    (app, session)
}

#[test]
fn circle_detail_clips_circles_and_arcs_and_copies_inside_or_boundary_points() {
    let (mut app, mut session) = curves_app();
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = sheet(&app);
    let before = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let entities_before = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entities()
        .count();
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 8.0).expect("circle detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "base + detail viewports");
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert_eq!(
        lines.len(),
        38 + 3 + 1,
        "r=4 partial circle 38 + arc 3 + line 1"
    );
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                x * x + y * y <= 64.0 + 1e-6,
                "clipped line copy endpoint outside the r=8 disc: ({x}, {y})"
            );
        }
    }
    // The crossing model line keeps its historical clip to (-8,0)-(8,0).
    assert!(has_line(&lines, (-8.0, 0.0), (8.0, 0.0)));

    // The fully inside r=5 circle is copied as one exact CIRCLE entity and
    // adds no sampled chords.
    let ring_lines: Vec<(f64, f64, f64, f64)> = lines
        .iter()
        .filter(|(x1, y1, x2, y2)| {
            (x1 * x1 + y1 * y1 - 25.0).abs() < 1e-9 && (x2 * x2 + y2 * y2 - 25.0).abs() < 1e-9
        })
        .copied()
        .collect();
    assert!(
        ring_lines.is_empty(),
        "the exact circle adds no line chords"
    );
    let exact_circle = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle {
                center,
                normal,
                radius,
            } if (*radius - 5.0).abs() < 1e-12 => Some((entity.clone(), *center, *normal, *radius)),
            _ => None,
        })
        .expect("exact CIRCLE copy");
    assert_eq!(
        (exact_circle.1.x, exact_circle.1.y, exact_circle.1.z),
        (0.0, 0.0, 0.0)
    );
    assert_eq!(
        (exact_circle.2.x, exact_circle.2.y, exact_circle.2.z),
        (0.0, 0.0, 1.0)
    );
    assert_eq!(exact_circle.3, 5.0);
    assert_eq!(exact_circle.0.object.type_key, "AcDbCircle");
    assert_eq!(exact_circle.0.space, SpaceId::Model);
    assert_eq!(exact_circle.0.layer, layer);
    assert_eq!(exact_circle.0.draw_order, 8000 + 42 + 2);

    // The r=4 circle centered (6,0) is cut by the disc: 38 clipped chords.
    let partial: Vec<(f64, f64, f64, f64)> = lines
        .iter()
        .filter(|(x1, y1, x2, y2)| {
            let on_circle = |x: f64, y: f64| ((x - 6.0).powi(2) + y * y - 16.0).abs() < 1e-6;
            on_circle(*x1, *y1) || on_circle(*x2, *y2)
        })
        .copied()
        .collect();
    assert_eq!(partial.len(), 38, "r=4 circle cut by the r=8 disc");
    assert!(
        partial.iter().all(|(x1, y1, x2, y2)| {
            !((x1 - 10.0).abs() < 1e-9 && y1.abs() < 1e-9)
                && !((x2 - 10.0).abs() < 1e-9 && y2.abs() < 1e-9)
        }),
        "the outside (10,0) sample of the r=4 circle is dropped"
    );

    // The r=6 arc centered (4,0) contributes its 3 inside chords only.
    let arc: Vec<(f64, f64, f64, f64)> = lines
        .iter()
        .filter(|(x1, y1, x2, y2)| {
            let on_arc = |x: f64, y: f64| ((x - 4.0).powi(2) + y * y - 36.0).abs() < 1e-6;
            on_arc(*x1, *y1) || on_arc(*x2, *y2)
        })
        .copied()
        .collect();
    assert_eq!(arc.len(), 3, "r=6 arc clipped by the r=8 disc");

    // POINTs: (0,0) inside and (8,0) on the boundary are copied; (9,0) is not.
    let points = detail_points(&drawing, layer);
    assert_eq!(points.len(), 2, "inside and on-boundary points only");
    assert!(points.contains(&(0.0, 0.0)));
    assert!(points.contains(&(8.0, 0.0)));
    assert!(!points.contains(&(9.0, 0.0)));
    let point_rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter(|entity| matches!(entity.geometry, SemanticGeometry::Point(_)))
        .collect();
    assert_eq!(point_rows.len(), 2);
    for entity in &point_rows {
        assert_eq!(entity.object.type_key, "AcDbPoint");
        assert_eq!(entity.space, SpaceId::Model);
        if let SemanticGeometry::Point(position) = &entity.geometry {
            assert_eq!(position.z, 0.0, "copied point depth is flattened");
        }
    }

    // Two exact CIRCLE entities are on the detail layer: the copied model r=5
    // circle and the r=8 boundary; the crossing circle and the arc stay LINE
    // approximations.
    let mut circles: Vec<(f64, f64, f64)> = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .filter_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { center, radius, .. } => Some((center.x, center.y, *radius)),
            _ => None,
        })
        .collect();
    circles.sort_by(|left, right| left.2.total_cmp(&right.2));
    assert_eq!(circles, vec![(0.0, 0.0, 5.0), (0.0, 0.0, 8.0)]);

    // Draw order: 42 line copies (8000..8041), 2 points (8042, 8043), the
    // exact r=5 CIRCLE (8044), the boundary CIRCLE (8045) and the DETAIL A
    // label (8046).
    let mut point_orders: Vec<i64> = point_rows.iter().map(|entity| entity.draw_order).collect();
    point_orders.sort();
    assert_eq!(point_orders, vec![8000 + 42, 8000 + 43]);
    let border = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .find(|entity| {
            matches!(&entity.geometry, SemanticGeometry::Circle { radius, .. } if (*radius - 8.0).abs() < 1e-12)
        })
        .expect("boundary circle");
    assert_eq!(border.draw_order, 8000 + 42 + 2 + 1);
    let label = drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, position, .. } if text == "DETAIL A" => {
                Some((entity.clone(), *position))
            }
            _ => None,
        })
        .expect("DETAIL A label");
    assert_eq!(label.0.layer, LayerId(0));
    assert_eq!(label.0.space, SpaceId::Paper(layout_id));
    assert_eq!(label.0.draw_order, 8000 + 42 + 2 + 2);

    // Diagnostics: detail_created counts the 47 detail rows (42 line copies
    // + 2 points + 1 exact circle copy + boundary circle + DETAIL A);
    // detail_approx counts the 2 curves that contributed at least one line
    // segment (the partial circle and the partial arc; the exact circle is not
    // approximated).
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(
        outcome.diagnostics[0].message.contains("(47 rows)"),
        "{}",
        outcome.diagnostics[0].message
    );
    assert!(outcome.diagnostics[0]
        .message
        .contains("(2 rows: boundary circle and A label)"));
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert_eq!(
        outcome.diagnostics[1].message,
        "DETAILVIEW: copied 2 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations"
    );
    // 47 detail rows + parent marker circle + marker A label.
    assert_eq!(outcome.objects.len(), 49);
    assert_eq!(
        drawing.revision(),
        Revision(before.0 + 1),
        "one transaction"
    );
    // The parent marker stays 2 rows (boundary CIRCLE + A label).
    let mark_layer = drawing
        .layers()
        .find(|layer| layer.name.starts_with("DETAILMARK_"))
        .expect("detail marker layer")
        .id;
    assert_eq!(
        drawing
            .entities()
            .filter(|entity| entity.layer == mark_layer)
            .count(),
        2
    );
    assert_eq!(layout.viewports[0].layer_overrides.get(&layer), Some(&true));
    assert_eq!(layout.viewports[1].layer_overrides.get(&layer), None);

    // One undo removes the whole detail (copies, points, border, label, marker).
    execute(&mut app, &mut session, CommandId::Undo);
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    assert_eq!(drawing.layout(layout_id).expect("sheet").viewports.len(), 1);
    assert_eq!(drawing.entities().count(), entities_before);
}

#[test]
fn point_only_detail_succeeds_without_the_approx_diagnostic() {
    let mut b = base_builder();
    b.insert_entity(model_point(1, 2.0, 3.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 5.0).expect("point detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    assert_eq!(detail_points(&drawing, layer), vec![(2.0, 3.0)]);
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .collect();
    assert_eq!(rows.len(), 2, "one copied POINT + boundary CIRCLE");
    assert!(rows
        .iter()
        .any(|entity| matches!(entity.geometry, SemanticGeometry::Circle { .. })));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.detail_approx"));
    // copied point + boundary circle + DETAIL A + marker circle + marker A.
    assert_eq!(outcome.objects.len(), 5);
}

#[test]
fn rect_boundary_clips_a_circle_and_copies_points_inside_or_on_the_rectangle() {
    let mut b = base_builder();
    b.insert_entity(model_circle(1, 0.0, 0.0, 10.0)).unwrap();
    b.insert_entity(model_point(2, 0.0, 0.0)).unwrap();
    b.insert_entity(model_point(3, 8.0, 0.0)).unwrap();
    b.insert_entity(model_point(4, 20.0, 20.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_rect(&mut app, &mut session, -8.0, -8.0, 8.0, 8.0).expect("rect detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(
        lines.len() > 4,
        "four boundary edges plus clipped circle copies, got {}",
        lines.len()
    );
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                (-8.0 - 1e-6..=8.0 + 1e-6).contains(&x) && (-8.0 - 1e-6..=8.0 + 1e-6).contains(&y),
                "clipped line copy endpoint outside the rectangle: ({x}, {y})"
            );
        }
    }
    let mut points = detail_points(&drawing, layer);
    points.sort_by(|left, right| left.partial_cmp(right).unwrap());
    assert_eq!(points, vec![(0.0, 0.0), (8.0, 0.0)]);
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert!(outcome.diagnostics[1]
        .message
        .contains("1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s)"));
}

#[test]
fn rotated_ellipse_boundary_clips_a_circle_and_copies_points_inside_or_on_it() {
    let angle = 45.0_f64.to_radians();
    let rim = (10.0 * angle.cos(), 10.0 * angle.sin());
    let mut b = base_builder();
    b.insert_entity(model_circle(1, 0.0, 0.0, 6.0)).unwrap();
    b.insert_entity(model_point(2, 1.0, 1.0)).unwrap();
    b.insert_entity(model_point(3, rim.0, rim.1)).unwrap();
    b.insert_entity(model_point(4, -4.0, 4.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_ellipse(&mut app, &mut session, 0.0, 0.0, 10.0, 5.0, 45.0)
        .expect("rotated ellipse detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(!lines.is_empty(), "the circle is clipped to LINE copies");
    let (sin, cos) = angle.sin_cos();
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            let u = (x * cos + y * sin) / 10.0;
            let v = (-x * sin + y * cos) / 5.0;
            assert!(
                u * u + v * v <= 1.0 + 1e-6,
                "clipped line copy endpoint outside the rotated ellipse: ({x}, {y})"
            );
        }
    }
    let points = detail_points(&drawing, layer);
    assert_eq!(points.len(), 2, "inside and on-rim points only");
    assert!(points
        .iter()
        .any(|(x, y)| (x - 1.0).abs() < 1e-9 && (y - 1.0).abs() < 1e-9));
    assert!(points
        .iter()
        .any(|(x, y)| (x - rim.0).abs() < 1e-9 && (y - rim.1).abs() < 1e-9));
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert!(outcome.diagnostics[1]
        .message
        .contains("1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s)"));
}

fn u_shape() -> Vec<[f64; 2]> {
    vec![
        [10.0, 10.0],
        [70.0, 10.0],
        [70.0, 50.0],
        [55.0, 50.0],
        [55.0, 25.0],
        [25.0, 25.0],
        [25.0, 50.0],
        [10.0, 50.0],
    ]
}

#[test]
fn concave_polygon_boundary_clips_a_circle_and_copies_points_inside_or_on_edges() {
    let mut b = base_builder();
    b.insert_entity(model_circle(1, 20.0, 35.0, 8.0)).unwrap();
    b.insert_entity(model_point(2, 17.0, 35.0)).unwrap();
    b.insert_entity(model_point(3, 25.0, 35.0)).unwrap();
    b.insert_entity(model_point(4, 40.0, 35.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let shape = u_shape();
    let outcome = detail_poly(&mut app, &mut session, shape.clone()).expect("concave poly detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(
        lines.len() > 8,
        "eight boundary edges plus clipped circle copies, got {}",
        lines.len()
    );
    for (x1, y1, x2, y2) in &lines {
        for (x, y) in [(*x1, *y1), (*x2, *y2)] {
            assert!(
                crate::app_drawing_detail_poly::point_in_or_on_polygon((x, y), &shape),
                "clipped line copy endpoint outside the polygon: ({x}, {y})"
            );
        }
    }
    let mut points = detail_points(&drawing, layer);
    points.sort_by(|left, right| left.partial_cmp(right).unwrap());
    assert_eq!(
        points,
        vec![(17.0, 35.0), (25.0, 35.0)],
        "strictly inside and on-edge points only (the notch point is dropped)"
    );
    assert_eq!(outcome.diagnostics.len(), 2);
    assert_eq!(outcome.diagnostics[1].code, "drawing.detail_approx");
    assert!(outcome.diagnostics[1]
        .message
        .contains("1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s)"));
}

#[test]
fn line_and_polyline_detail_keeps_the_output_and_adds_no_approx_diagnostic() {
    let mut b = base_builder();
    b.insert_entity(ent(
        1,
        SemanticGeometry::Line {
            start: point(-5.0, 0.0),
            end: point(5.0, 0.0),
        },
        1,
    ))
    .unwrap();
    b.insert_entity(ent(
        2,
        SemanticGeometry::Polyline {
            points: vec![point(-4.0, 2.0), point(4.0, 2.0), point(4.0, 4.0)],
            bulges: Vec::new(),
            closed: false,
            width: 0.0,
        },
        2,
    ))
    .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 6.0).expect("detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert_eq!(
        lines.len(),
        3,
        "one line copy + two fully inside polyline segment copies"
    );
    assert!(has_line(&lines, (-5.0, 0.0), (5.0, 0.0)));
    assert!(has_line(&lines, (-4.0, 2.0), (4.0, 2.0)));
    assert!(has_line(&lines, (4.0, 2.0), (4.0, 4.0)));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(!outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "drawing.detail_approx"));
    let rows: Vec<&DbEntity> = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .collect();
    assert_eq!(rows.len(), 4, "3 line copies + boundary CIRCLE");
    let border = rows
        .iter()
        .find(|entity| matches!(entity.geometry, SemanticGeometry::Circle { .. }))
        .expect("boundary circle");
    assert_eq!(border.draw_order, 8003);
    let label_order = drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } if text == "DETAIL A" => Some(entity.draw_order),
            _ => None,
        })
        .expect("DETAIL A label");
    assert_eq!(label_order, 8004);
}
