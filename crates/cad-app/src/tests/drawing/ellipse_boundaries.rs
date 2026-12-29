
#[test]
fn ellipse_boundaries_copy_inside_circles_exactly_for_axis_aligned_and_rotated_forms() {
    for angle_deg in [0.0, 45.0] {
        let mut b = base_builder();
        b.insert_entity(model_circle(1, 0.0, 0.0, 5.0)).unwrap();
        let (mut app, mut session, _) = app_from_builder(b);
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let outcome = detail_ellipse(&mut app, &mut session, 0.0, 0.0, 20.0, 10.0, angle_deg)
            .expect("ellipse detail");
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let layer = detail_layer(&drawing);
        assert!(
            detail_lines(&drawing, layer).is_empty(),
            "angle {angle_deg}: the exact CIRCLE adds no chords"
        );
        let exact = drawing
            .entities()
            .filter(|entity| entity.layer == layer)
            .find_map(|entity| match &entity.geometry {
                SemanticGeometry::Circle { center, radius, .. }
                    if center.x.abs() < 1e-12
                        && center.y.abs() < 1e-12
                        && (*radius - 5.0).abs() < 1e-12 =>
                {
                    Some(entity.clone())
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("angle {angle_deg}: exact CIRCLE copy"));
        assert_eq!(exact.object.type_key, "AcDbCircle");
        assert_eq!(exact.layer, layer);
        assert_eq!(exact.space, SpaceId::Model);
        assert_eq!(exact.draw_order, 8000);
        assert_eq!(outcome.diagnostics.len(), 1);
        assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
        assert!(approx_message(&outcome).is_none());
    }
}

#[test]
fn ellipse_boundaries_keep_a_circle_crossing_them_as_chords() {
    for angle_deg in [0.0, 45.0] {
        let mut b = base_builder();
        b.insert_entity(model_circle(1, 0.0, 0.0, 12.0)).unwrap();
        let (mut app, mut session, _) = app_from_builder(b);
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let outcome = detail_ellipse(&mut app, &mut session, 0.0, 0.0, 20.0, 10.0, angle_deg)
            .expect("ellipse detail");
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        assert!(
            !lines.is_empty(),
            "angle {angle_deg}: the crossing circle is clipped to chords"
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
        assert!(
            drawing
                .entities()
                .filter(|entity| entity.layer == layer)
                .all(|entity| !matches!(entity.geometry, SemanticGeometry::Circle { .. })),
            "angle {angle_deg}: the crossing circle is not copied exactly"
        );
        assert_eq!(
            approx_message(&outcome),
            Some("DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations")
        );
    }
}

#[test]
fn polygon_boundary_copies_a_contained_circle_and_approximates_touching_or_crossing_ones() {
    let square = || vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]];
    for (cx, expect_exact) in [(0.0, true), (5.0, false), (9.0, false)] {
        let mut b = base_builder();
        b.insert_entity(model_circle(1, cx, 0.0, 5.0)).unwrap();
        let (mut app, mut session, _) = app_from_builder(b);
        execute(&mut app, &mut session, CommandId::MakeDrawing);
        let shape = square();
        let outcome = detail_poly(&mut app, &mut session, shape.clone()).expect("poly detail");
        let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        let circles: Vec<DbEntity> = drawing
            .entities()
            .filter(|entity| entity.layer == layer)
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Circle { .. }))
            .cloned()
            .collect();
        if expect_exact {
            assert_eq!(lines.len(), 4, "cx {cx}: four boundary edges only");
            assert_eq!(circles.len(), 1, "cx {cx}: one exact CIRCLE copy");
            assert_eq!(circles[0].object.type_key, "AcDbCircle");
            assert_eq!(circles[0].space, SpaceId::Model);
            assert_eq!(circles[0].layer, layer);
            assert_eq!(circles[0].draw_order, 8000);
            match &circles[0].geometry {
                SemanticGeometry::Circle { center, radius, .. } => {
                    assert_eq!((center.x, center.y), (0.0, 0.0));
                    assert_eq!(*radius, 5.0);
                }
                other => panic!("expected a CIRCLE, got {other:?}"),
            }
            assert!(approx_message(&outcome).is_none());
        } else {
            assert!(
                lines.len() > 4,
                "cx {cx}: four boundary edges plus clipped circle chords, got {}",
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
            assert!(
                circles.is_empty(),
                "cx {cx}: the touching/crossing circle is not copied exactly"
            );
            assert_eq!(
                approx_message(&outcome),
                Some(
                    "DETAILVIEW: copied 1 CIRCLE/ARC/ELLIPSE/SPLINE curve(s) as clipped line-segment approximations"
                )
            );
        }
    }
}

#[test]
fn a_detail_with_only_an_exact_circle_is_not_empty_and_gets_its_label_and_viewport() {
    let mut b = base_builder();
    b.insert_entity(model_circle(1, 0.0, 0.0, 3.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let layout_id = sheet(&app);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("circle detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layout = drawing.layout(layout_id).expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "base + detail viewports");
    let layer = detail_layer(&drawing);
    let exact = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { radius, .. } if (*radius - 3.0).abs() < 1e-12 => {
                Some(entity.clone())
            }
            _ => None,
        })
        .expect("exact CIRCLE copy");
    assert_eq!(exact.draw_order, 8000);
    let border = drawing
        .entities()
        .filter(|entity| entity.layer == layer)
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { radius, .. } if (*radius - 10.0).abs() < 1e-12 => {
                Some(entity.clone())
            }
            _ => None,
        })
        .expect("boundary circle");
    assert_eq!(border.draw_order, 8001);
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
    assert_eq!(label.0.draw_order, 8002);
    assert_eq!(
        layout.viewports[1].layer_overrides.get(&layer),
        None,
        "the detail viewport shows the detail layer"
    );
    assert_eq!(layout.viewports[0].layer_overrides.get(&layer), Some(&true));
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.detail_created");
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
    assert!(approx_message(&outcome).is_none());
    // exact CIRCLE + boundary CIRCLE + DETAIL A + marker circle + marker A.
    assert_eq!(outcome.objects.len(), 5);
}

#[test]
fn mixed_detail_orders_exact_and_approximated_curves_and_counts_only_approximated_ones() {
    let mut b = base_builder();
    b.insert_entity(model_line(1, (-5.0, 0.0), (5.0, 0.0)))
        .unwrap();
    b.insert_entity(model_circle(2, 0.0, 0.0, 3.0)).unwrap();
    b.insert_entity(model_arc(3, 0.0, 0.0, 2.0, 0.0, 1.0))
        .unwrap();
    b.insert_entity(model_arc(
        4,
        8.0,
        0.0,
        4.0,
        0.0,
        std::f64::consts::FRAC_PI_2,
    ))
    .unwrap();
    b.insert_entity(model_point(5, 1.0, 1.0)).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("mixed detail");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let layer = detail_layer(&drawing);
    let lines = detail_lines(&drawing, layer);
    assert!(
        lines.len() > 1,
        "the model line plus the clipped partial arc chords, got {}",
        lines.len()
    );
    assert_eq!(detail_points(&drawing, layer), vec![(1.0, 1.0)]);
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
            SemanticGeometry::Arc { radius, .. } if (*radius - 2.0).abs() < 1e-12 => Some(*entity),
            _ => None,
        })
        .expect("exact ARC copy");
    let border = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Circle { radius, .. } if (*radius - 10.0).abs() < 1e-12 => {
                Some(*entity)
            }
            _ => None,
        })
        .expect("boundary circle");
    // Order: all segment copies, the point, the exact CIRCLE, the exact ARC,
    // the boundary CIRCLE, then the DETAIL A label.
    let base = 8000 + lines.len() as i64;
    assert_eq!(exact_circle.draw_order, base + 1);
    assert_eq!(exact_arc.draw_order, base + 2);
    assert_eq!(border.draw_order, base + 3);
    let label = drawing
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } if text == "DETAIL A" => Some(entity.draw_order),
            _ => None,
        })
        .expect("DETAIL A label");
    assert_eq!(label, base + 4);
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
}
