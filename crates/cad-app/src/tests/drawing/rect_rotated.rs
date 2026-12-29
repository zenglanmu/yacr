
#[test]
fn rect_rotated_ellipse_and_poly_boundaries_copy_inside_and_approximate_crossing_ellipses() {
    // Rectangle boundary: the axis-aligned ellipse inside / crossing.
    for (cx, exact) in [(0.0, true), (8.0, false)] {
        let (mut app, mut session) = app_with(&[xy_ellipse(1, cx, 0.0, 5.0, 0.5)]);
        let outcome =
            detail_rect(&mut app, &mut session, -10.0, -10.0, 10.0, 10.0).expect("rect ellipse");
        let drawing = drawing_of(&app);
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        if exact {
            assert_eq!(lines.len(), 4, "only the four boundary edges");
            let copy = exact_ellipse(&drawing, layer, cx, 0.0, (5.0, 0.0), 0.5, 0.0, TAU);
            assert_eq!(copy.object.type_key, "AcDbEllipse");
            assert_eq!(copy.draw_order, 8000);
            assert!(approx_message(&outcome).is_none());
            assert!(outcome.diagnostics[0].message.contains("(6 rows)"));
        } else {
            assert!(lines.len() > 4, "four edges plus clipped chords");
            for (x1, y1, x2, y2) in &lines {
                for (x, y) in [(*x1, *y1), (*x2, *y2)] {
                    assert!(
                        (-10.0 - 1e-6..=10.0 + 1e-6).contains(&x)
                            && (-10.0 - 1e-6..=10.0 + 1e-6).contains(&y),
                        "clipped chord endpoint outside the rectangle: ({x}, {y})"
                    );
                }
            }
            assert_eq!(ellipse_count(&drawing, layer), 0);
            assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_ELLIPSE));
        }
    }

    // Rotated elliptical boundary: source ellipses share the boundary's 30°
    // major direction; the centre 0 copy is inside, the centre 16 copy crosses.
    let angle = std::f64::consts::FRAC_PI_6;
    let direction = (angle.cos(), angle.sin());
    for (offset, exact) in [(0.0, true), (16.0, false)] {
        let source = model_ellipse(
            1,
            offset * direction.0,
            offset * direction.1,
            z_normal(),
            (8.0 * direction.0, 8.0 * direction.1, 0.0),
            0.5,
            0.0,
            TAU,
        );
        let (mut app, mut session) = app_with(&[source]);
        let outcome = detail_ellipse(&mut app, &mut session, 0.0, 0.0, 20.0, 10.0, 30.0)
            .expect("ellipse-boundary detail");
        let drawing = drawing_of(&app);
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        if exact {
            assert!(
                lines.is_empty(),
                "only the exact copy and boundary ellipses"
            );
            let copy = exact_ellipse(
                &drawing,
                layer,
                0.0,
                0.0,
                (8.0 * direction.0, 8.0 * direction.1),
                0.5,
                0.0,
                TAU,
            );
            assert_eq!(copy.object.type_key, "AcDbEllipse");
            assert_eq!(copy.draw_order, 8000);
            assert_eq!(ellipse_count(&drawing, layer), 2, "copy + boundary");
            assert!(approx_message(&outcome).is_none());
            assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
        } else {
            assert!(
                !lines.is_empty(),
                "the crossing ellipse is clipped to chords"
            );
            assert_eq!(
                ellipse_count(&drawing, layer),
                1,
                "the boundary ellipse only; the crossing source is approximated"
            );
            assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_ELLIPSE));
        }
    }

    // Polygon boundary (square): inside exact / crossing approximation.
    for (cx, exact) in [(0.0, true), (8.0, false)] {
        let (mut app, mut session) = app_with(&[xy_ellipse(1, cx, 0.0, 5.0, 0.5)]);
        let outcome = detail_poly(
            &mut app,
            &mut session,
            vec![[-10.0, -10.0], [10.0, -10.0], [10.0, 10.0], [-10.0, 10.0]],
        )
        .expect("poly ellipse");
        let drawing = drawing_of(&app);
        let layer = detail_layer(&drawing);
        let lines = detail_lines(&drawing, layer);
        if exact {
            assert_eq!(lines.len(), 4, "only the four polygon edges");
            let copy = exact_ellipse(&drawing, layer, cx, 0.0, (5.0, 0.0), 0.5, 0.0, TAU);
            assert_eq!(copy.object.type_key, "AcDbEllipse");
            assert_eq!(copy.draw_order, 8000);
            assert!(approx_message(&outcome).is_none());
            assert!(outcome.diagnostics[0].message.contains("(6 rows)"));
        } else {
            assert!(lines.len() > 4, "four edges plus clipped chords");
            assert_eq!(ellipse_count(&drawing, layer), 0);
            assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_ELLIPSE));
        }
    }
}

#[test]
fn ellipse_touching_or_just_outside_the_margin_falls_back_to_approximation() {
    // Inscribed in the r=5 circle: the t=0 point (5,0) sits exactly on the
    // boundary, so the margin test fails and the ellipse is approximated.
    for major in [5.0, 5.001] {
        let (mut app, mut session) = app_with(&[xy_ellipse(1, 0.0, 0.0, major, 0.5)]);
        let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 5.0)
            .expect("touching ellipse is approximated");
        let drawing = drawing_of(&app);
        let layer = detail_layer(&drawing);
        assert!(
            !detail_lines(&drawing, layer).is_empty(),
            "major {major}: clipped chords remain"
        );
        assert_eq!(ellipse_count(&drawing, layer), 0);
        assert_eq!(approx_message(&outcome), Some(ONE_APPROXIMATED_ELLIPSE));
    }
    // Clear of the margin (5 - 1e-6): copied exactly.
    let (mut app, mut session) = app_with(&[xy_ellipse(1, 0.0, 0.0, 4.999, 0.5)]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 5.0).expect("inside ellipse");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    assert!(detail_lines(&drawing, layer).is_empty());
    let copy = exact_ellipse(&drawing, layer, 0.0, 0.0, (4.999, 0.0), 0.5, 0.0, TAU);
    assert_eq!(copy.object.type_key, "AcDbEllipse");
    assert!(approx_message(&outcome).is_none());
}

#[test]
fn non_xy_ellipses_and_invalid_parameters_are_skipped() {
    // Tilted plane normal (0, 1/√2, 1/√2): skipped even though the XY image
    // would overlap the boundary.
    let tilted_normal = Point3 {
        x: 0.0,
        y: std::f64::consts::FRAC_1_SQRT_2,
        z: std::f64::consts::FRAC_1_SQRT_2,
    };
    let tilted = model_ellipse(1, 0.0, 0.0, tilted_normal, (5.0, 0.0, 0.0), 0.5, 0.0, TAU);
    let mut b = base_builder();
    b.insert_entity(tilted).unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    let error = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect_err("tilted skip");
    assert!(
        format!("{error}").contains("drawing.detail_empty"),
        "{error}"
    );
    assert!(!app.workspace.documents[&DocumentId(1)]
        .drawing
        .layers()
        .any(|layer| layer.name.starts_with("DETAIL_")));

    // Normal +Z but a major axis with a Z component: not an XY-plane ellipse.
    let out_of_plane_major = model_ellipse(1, 0.0, 0.0, z_normal(), (5.0, 0.0, 1.0), 0.5, 0.0, TAU);
    let (mut app, mut session) = app_with(&[out_of_plane_major]);
    let error =
        detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect_err("out-of-plane major skip");
    assert!(format!("{error}").contains("drawing.detail_empty"));

    // Invalid parameters are skipped without copying or counting; a normal
    // model LINE inside the boundary is still copied.
    let mut b = base_builder();
    b.insert_entity(model_line(1, (-1.0, 0.0), (1.0, 0.0)))
        .unwrap();
    b.insert_entity(model_ellipse(
        2,
        0.0,
        0.0,
        z_normal(),
        (5.0, 0.0, 0.0),
        0.5,
        0.0,
        TAU,
    ))
    .unwrap();
    let (mut app, mut session, _) = app_from_builder(b);
    execute(&mut app, &mut session, CommandId::MakeDrawing);
    // The valid ellipse is exact; now build the invalid-only cases.
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("mixed ellipse");
    assert!(approx_message(&outcome).is_none());

    let invalid = [
        model_ellipse(1, 0.0, 0.0, z_normal(), (5.0, 0.0, 0.0), 0.0, 0.0, TAU),
        model_ellipse(1, 0.0, 0.0, z_normal(), (5.0, 0.0, 0.0), -0.5, 0.0, TAU),
        model_ellipse(1, f64::NAN, 0.0, z_normal(), (5.0, 0.0, 0.0), 0.5, 0.0, TAU),
        model_ellipse(1, 0.0, 0.0, z_normal(), (0.0, 0.0, 0.0), 0.5, 0.0, TAU),
        model_ellipse(1, 0.0, 0.0, z_normal(), (5.0, 0.0, 0.0), 0.5, 0.0, f64::NAN),
        model_ellipse(1, 0.0, 0.0, z_normal(), (5.0, 0.0, 0.0), 0.5, f64::NAN, TAU),
        model_ellipse(1, 0.0, 0.0, z_normal(), (5.0, 0.0, 0.0), 0.5, 0.0, 0.0),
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
            .expect_err("invalid ellipse is skipped");
        assert!(
            format!("{error}").contains("drawing.detail_empty"),
            "{error}"
        );
    }

    // Mixed skewed ellipse + LINE: the line is copied, the ellipse skipped.
    let tilted = model_ellipse(1, 0.0, 0.0, tilted_normal, (5.0, 0.0, 0.0), 0.5, 0.0, TAU);
    let (mut app, mut session) = app_with(&[tilted, model_line(2, (-1.0, 0.0), (1.0, 0.0))]);
    let outcome = detail_circle(&mut app, &mut session, 0.0, 0.0, 10.0).expect("mixed skip");
    let drawing = drawing_of(&app);
    let layer = detail_layer(&drawing);
    assert_eq!(detail_lines(&drawing, layer).len(), 1);
    assert_eq!(ellipse_count(&drawing, layer), 0);
    assert!(approx_message(&outcome).is_none());
    // 1 LINE copy + boundary CIRCLE + DETAIL A.
    assert!(outcome.diagnostics[0].message.contains("(3 rows)"));
}

#[test]
fn mixed_exact_curve_sources_and_approximations_keep_order_and_count_only_approx() {
    let (mut app, mut session) = app_with(&[
        model_circle(1, 0.0, 0.0, 3.0),
        model_arc(2, 8.0, 0.0, 5.0, FRAC_PI_2, PI),
        xy_ellipse(3, 0.0, 0.0, 4.0, 0.5),
        model_arc(4, 8.0, 0.0, 5.0, -FRAC_PI_2, PI),
        xy_ellipse(5, 8.0, 0.0, 5.0, 0.5),
        model_point(6, 1.0, 1.0),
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
    let exact_arc_row = rows
        .iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Arc {
                radius,
                start,
                sweep,
                ..
            } if (*radius - 5.0).abs() < 1e-12
                && (*start - FRAC_PI_2).abs() < 1e-12
                && (*sweep - PI).abs() < 1e-12 =>
            {
                Some(*entity)
            }
            _ => None,
        })
        .expect("exact ARC copy");
    let exact_ellipse_row = exact_ellipse(&drawing, layer, 0.0, 0.0, (4.0, 0.0), 0.5, 0.0, TAU);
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
    // ELLIPSE, boundary CIRCLE, then the DETAIL A label.
    let base = 8000 + lines.len() as i64;
    assert_eq!(exact_circle.draw_order, base + 1);
    assert_eq!(exact_arc_row.draw_order, base + 2);
    assert_eq!(exact_ellipse_row.draw_order, base + 3);
    assert_eq!(border.draw_order, base + 4);
    assert_eq!(label_order(&drawing), base + 5);
    // lines + point + 3 exact curves + boundary CIRCLE + DETAIL A label.
    let detail_rows = lines.len() + 1 + 3 + 1 + 1;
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
    assert_eq!(outcome.diagnostics[1].message, TWO_APPROXIMATED_ELLIPSES);
    assert_eq!(
        rows.iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Arc { .. }))
            .count(),
        1,
        "only the inside half arc is an exact ARC"
    );
    assert_eq!(
        rows.iter()
            .filter(|entity| matches!(entity.geometry, SemanticGeometry::Ellipse { .. }))
            .count(),
        1,
        "only the inside ellipse is an exact ELLIPSE"
    );
}
