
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
