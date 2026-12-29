
#[test]
fn drawview_projects_partial_ellipse_arcs_with_the_same_mapping_as_arcs() {
    let s = std::f64::consts::FRAC_1_SQRT_2;
    let ratio = 0.5 * s;
    let start = std::f64::consts::FRAC_PI_6;
    let sweep = std::f64::consts::FRAC_PI_2;
    let source = ellipse_geometry(
        (4.0, 5.0, 6.0),
        (0.0, s, s),
        (3.0, 0.0, 0.0),
        0.5,
        start,
        sweep,
    );
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &top[0].geometry,
        (4.0, 5.0),
        (3.0, 0.0),
        ratio,
        start,
        sweep,
        "tilted partial TOP",
    );
    assert_arc_matches_projection(&source, &top[0].geometry, "TOP", "tilted partial TOP");
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_eq!(front[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &front[0].geometry,
        (4.0, 6.0),
        (3.0, 0.0),
        ratio,
        -start,
        -sweep,
        "tilted partial FRONT",
    );
    assert_arc_matches_projection(&source, &front[0].geometry, "FRONT", "tilted partial FRONT");

    // BOTTOM mirrors a paper-plane partial ellipse: start -> -start, sweep -> -sweep.
    let flat = xy_ellipse((10.0, 20.0, 0.0), 8.0, 0.5, start, sweep);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", flat.clone(), 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("BOTTOM"),
    )
    .expect("DRAWVIEW BOTTOM");
    let drawing_ref = drawing(&app);
    let bottom = layer_entities(drawing_ref, "VIEW_BOTTOM");
    assert_eq!(bottom.len(), 1);
    assert_eq!(bottom[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &bottom[0].geometry,
        (10.0, -20.0),
        (8.0, 0.0),
        0.5,
        -start,
        -sweep,
        "flat partial BOTTOM",
    );
    assert_arc_matches_projection(&flat, &bottom[0].geometry, "BOTTOM", "flat partial BOTTOM");

    // FRONT (edge-on) spans the projected parameter range, including interior
    // extremes.
    for (start, sweep, lo, hi) in [
        (
            std::f64::consts::FRAC_PI_6,
            std::f64::consts::FRAC_PI_2,
            -4.0,
            4.0 * 3.0_f64.sqrt(),
        ),
        (
            std::f64::consts::FRAC_PI_4 * 3.0,
            std::f64::consts::FRAC_PI_2,
            -8.0,
            -4.0 * 2.0_f64.sqrt(),
        ),
    ] {
        let flat = xy_ellipse((10.0, 20.0, 0.0), 8.0, 0.5, start, sweep);
        let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", flat, 1)]);
        make_sheet(&mut app, &mut session);
        run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview("FRONT"),
        )
        .expect("DRAWVIEW FRONT");
        let drawing_ref = drawing(&app);
        let front = layer_entities(drawing_ref, "VIEW_FRONT");
        assert_eq!(front.len(), 1);
        assert_eq!(front[0].object.type_key, "AcDbLine");
        assert_segment(
            &front[0].geometry,
            ((10.0 + lo, 0.0), (10.0 + hi, 0.0)),
            &format!("flat partial FRONT start {start} sweep {sweep}"),
        );
    }
}

#[test]
fn drawview_ellipse_copies_follow_source_order_keep_draw_order_and_class_keys() {
    let entities = vec![
        entity(
            1,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
            11,
        ),
        entity(
            2,
            "AcDbEllipse",
            xy_ellipse((20.0, 0.0, 0.0), 8.0, 0.5, 0.0, TAU),
            12,
        ),
        entity(
            3,
            "AcDbEllipse",
            xy_ellipse((50.0, 0.0, 0.0), 5.0, 1.0, 0.0, TAU),
            13,
        ),
        entity(
            4,
            "AcDbCircle",
            circle_geometry((70.0, 0.0, 0.0), (0.0, 0.0, 1.0), 2.0),
            14,
        ),
        entity(
            5,
            "AcDbArc",
            arc_geometry(
                (90.0, 0.0, 0.0),
                (0.0, 0.0, 1.0),
                2.0,
                0.0,
                std::f64::consts::FRAC_PI_2,
            ),
            15,
        ),
        entity(
            6,
            "AcDbPoint",
            SemanticGeometry::Point(point3(1.0, 2.0, 3.0)),
            16,
        ),
    ];
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    assert_eq!(outcome.objects.len(), 12, "6 top + 6 front copies");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 6);
    let top_kinds: Vec<&str> = top
        .iter()
        .map(|row| match &row.geometry {
            SemanticGeometry::Line { .. } => "line",
            SemanticGeometry::Ellipse { .. } => "ellipse",
            SemanticGeometry::Circle { .. } => "circle",
            SemanticGeometry::Arc { .. } => "arc",
            SemanticGeometry::Point(_) => "point",
            _ => "other",
        })
        .collect();
    assert_eq!(
        top_kinds,
        ["line", "ellipse", "circle", "circle", "arc", "point"]
    );
    assert_eq!(
        top.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        [11, 12, 13, 14, 15, 16]
    );
    assert_eq!(
        top.iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        [
            "AcDbLine",
            "AcDbEllipse",
            "AcDbCircle",
            "AcDbCircle",
            "AcDbArc",
            "AcDbPoint"
        ]
    );

    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 6);
    assert!(matches!(&front[0].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[1].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[2].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[3].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[4].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[5].geometry, SemanticGeometry::Point(_)));
    assert_eq!(
        front.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        [11, 12, 13, 14, 15, 16]
    );
    assert_eq!(
        front
            .iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        [
            "AcDbLine",
            "AcDbLine",
            "AcDbLine",
            "AcDbLine",
            "AcDbLine",
            "AcDbPoint"
        ],
        "projected ellipses/circles/arcs are classified as LINE copies"
    );
    assert_segment(&front[0].geometry, ((0.0, 0.0), (10.0, 0.0)), "front line");
    assert_segment(
        &front[1].geometry,
        ((12.0, 0.0), (28.0, 0.0)),
        "front ellipse",
    );
    assert_segment(
        &front[2].geometry,
        ((45.0, 0.0), (55.0, 0.0)),
        "front round ellipse",
    );
    assert_segment(
        &front[3].geometry,
        ((68.0, 0.0), (72.0, 0.0)),
        "front circle",
    );
    assert_segment(&front[4].geometry, ((90.0, 0.0), (92.0, 0.0)), "front arc");
    let SemanticGeometry::Point(pointed) = &front[5].geometry else {
        panic!("expected front POINT");
    };
    assert!(close(pointed.x, 1.0) && close(pointed.y, 3.0) && close(pointed.z, 0.0));
}

#[test]
fn drawview_accepts_an_ellipse_only_model_and_fits_both_projections() {
    let source = xy_ellipse((10.0, 20.0, 0.0), 8.0, 0.5, 0.0, TAU);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source, 1)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("an ellipse-only model produces a view (not drawing.view_empty)");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1, "top copy");
    assert_eq!(top[0].object.type_key, "AcDbEllipse");
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1, "front copy");
    assert_eq!(front[0].object.type_key, "AcDbLine");
    assert_segment(
        &front[0].geometry,
        ((2.0, 0.0), (18.0, 0.0)),
        "ellipse-only front",
    );

    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + side viewports");
    // The top layer's ellipse bounds are (2,16)-(18,24); the front layer's
    // line bounds are (2,0)-(18,0).
    assert_view_centered(&layout.viewports[0], (10.0, 20.0), "ellipse-only top fit");
    assert_view_centered(&layout.viewports[1], (10.0, 0.0), "ellipse-only front fit");
}

#[test]
fn drawview_standard_projects_an_xy_ellipse_onto_three_layers() {
    let source = xy_ellipse((10.0, 20.0, 3.0), 8.0, 0.5, 0.0, TAU);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbEllipse", source, 1)]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("STANDARD"),
    )
    .expect("DRAWVIEW STANDARD");
    let drawing_ref = drawing(&app);
    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 3);

    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_eq!(top[0].object.type_key, "AcDbEllipse");
    assert_ellipse(
        &top[0].geometry,
        (10.0, 20.0),
        (8.0, 0.0),
        0.5,
        0.0,
        TAU,
        "standard top ellipse",
    );
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_eq!(front[0].object.type_key, "AcDbLine");
    assert_segment(
        &front[0].geometry,
        ((2.0, 3.0), (18.0, 3.0)),
        "standard front ellipse",
    );
    let right = layer_entities(drawing_ref, "VIEW_RIGHT");
    assert_eq!(right.len(), 1);
    assert_eq!(right[0].object.type_key, "AcDbLine");
    assert_segment(
        &right[0].geometry,
        ((16.0, 3.0), (24.0, 3.0)),
        "standard right ellipse",
    );
    assert_view_centered(
        &layout.viewports[0],
        (10.0, 20.0),
        "ellipse standard top fit",
    );
    assert_view_centered(
        &layout.viewports[1],
        (10.0, 3.0),
        "ellipse standard front fit",
    );
    assert_view_centered(
        &layout.viewports[2],
        (20.0, 3.0),
        "ellipse standard right fit",
    );
}
