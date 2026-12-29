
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
