
#[test]
fn drawview_standard_projects_circles_and_arcs_onto_three_layers() {
    let circle = entity(
        1,
        "AcDbCircle",
        circle_geometry((10.0, 20.0, 3.0), (0.0, 0.0, 1.0), 5.0),
        1,
    );
    let arc = entity(
        2,
        "AcDbArc",
        arc_geometry(
            (0.0, 10.0, 0.0),
            (0.0, 0.0, 1.0),
            2.0,
            0.0,
            std::f64::consts::FRAC_PI_2,
        ),
        2,
    );
    let (mut app, mut session) = sheet_app(vec![circle, arc]);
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
    assert_eq!(top.len(), 2);
    match &top[0].geometry {
        SemanticGeometry::Circle { center, radius, .. } => {
            assert!(close(center.x, 10.0) && close(center.y, 20.0) && close(*radius, 5.0))
        }
        other => panic!("standard top circle {other:?}"),
    }
    match &top[1].geometry {
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => assert!(
            close(center.x, 0.0)
                && close(center.y, 10.0)
                && close(*radius, 2.0)
                && close(*start, 0.0)
                && close(*sweep, std::f64::consts::FRAC_PI_2)
        ),
        other => panic!("standard top arc {other:?}"),
    }

    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 2);
    assert_segment(
        &front[0].geometry,
        ((5.0, 3.0), (15.0, 3.0)),
        "standard front circle",
    );
    assert_segment(
        &front[1].geometry,
        ((0.0, 0.0), (2.0, 0.0)),
        "standard front arc",
    );

    let right = layer_entities(drawing_ref, "VIEW_RIGHT");
    assert_eq!(right.len(), 2);
    assert_segment(
        &right[0].geometry,
        ((15.0, 3.0), (25.0, 3.0)),
        "standard right circle",
    );
    assert_segment(
        &right[1].geometry,
        ((10.0, 0.0), (12.0, 0.0)),
        "standard right arc",
    );

    // Each viewport is fit to the bounds of its own projected layer (the top
    // layer's circle/arc bounds and the two line bands).
    assert_view_centered(&layout.viewports[0], (6.5, 16.5), "standard top fit");
    assert_view_centered(&layout.viewports[1], (7.5, 1.5), "standard front fit");
    assert_view_centered(&layout.viewports[2], (17.5, 1.5), "standard right fit");
}

#[test]
fn drawview_accepts_a_circle_only_model_and_still_refuses_an_empty_projection() {
    // A model with only a circle now produces a view (the circle is not
    // skipped as "unsupported curve geometry").
    let circle = entity(
        1,
        "AcDbCircle",
        circle_geometry((5.0, 5.0, 0.0), (0.0, 0.0, 1.0), 2.0),
        1,
    );
    let (mut app, mut session) = sheet_app(vec![circle]);
    make_sheet(&mut app, &mut session);
    run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("circle view");
    let drawing_ref = drawing(&app);
    assert_eq!(layer_entities(drawing_ref, "VIEW_TOP").len(), 1);
    assert_eq!(layer_entities(drawing_ref, "VIEW_FRONT").len(), 1);
    assert_eq!(drawing_ref.layouts().next().unwrap().viewports.len(), 2);

    // A vertical wire edge projects to a point in the top view, which is
    // skipped: with no drawable top geometry the existing `drawing.view_empty`
    // refusal remains.
    let vertical = entity(
        1,
        "AcDbLine",
        line_geometry((0.0, 0.0, 0.0), (0.0, 0.0, 10.0)),
        1,
    );
    let (mut app, mut session) = sheet_app(vec![vertical]);
    make_sheet(&mut app, &mut session);
    let base_entities = drawing(&app).entities().count();
    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect_err("edge-on top projection is empty");
    assert!(
        format!("{error}").contains("drawing.view_empty"),
        "{error:?}"
    );
    let drawing_ref = drawing(&app);
    assert!(!drawing_ref
        .layers()
        .any(|layer| layer.name.starts_with("VIEW_")));
    assert_eq!(drawing_ref.entities().count(), base_entities);
    assert_eq!(drawing_ref.layouts().next().unwrap().viewports.len(), 1);
}

#[test]
fn drawview_curve_copies_follow_source_order_keep_draw_order_and_class_keys() {
    let entities = vec![
        entity(
            1,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
            11,
        ),
        entity(
            2,
            "AcDbCircle",
            circle_geometry((20.0, 0.0, 0.0), (0.0, 0.0, 1.0), 2.0),
            12,
        ),
        entity(
            3,
            "AcDbArc",
            arc_geometry(
                (0.0, 10.0, 0.0),
                (0.0, 0.0, 1.0),
                2.0,
                0.0,
                std::f64::consts::FRAC_PI_2,
            ),
            13,
        ),
        entity(
            4,
            "AcDbPoint",
            SemanticGeometry::Point(point3(1.0, 2.0, 3.0)),
            14,
        ),
    ];
    let (mut app, mut session) = sheet_app(entities);
    make_sheet(&mut app, &mut session);
    let base_entities = drawing(&app).entities().count();
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    assert_eq!(outcome.objects.len(), 8, "4 top + 4 front copies");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 4);
    let top_kinds: Vec<&str> = top
        .iter()
        .map(|row| match &row.geometry {
            SemanticGeometry::Line { .. } => "line",
            SemanticGeometry::Circle { .. } => "circle",
            SemanticGeometry::Arc { .. } => "arc",
            SemanticGeometry::Point(_) => "point",
            _ => "other",
        })
        .collect();
    assert_eq!(top_kinds, ["line", "circle", "arc", "point"]);
    assert_eq!(
        top.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        [11, 12, 13, 14]
    );
    assert_eq!(
        top.iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        ["AcDbLine", "AcDbCircle", "AcDbArc", "AcDbPoint"]
    );

    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 4);
    assert!(matches!(&front[0].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[1].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[2].geometry, SemanticGeometry::Line { .. }));
    assert!(matches!(&front[3].geometry, SemanticGeometry::Point(_)));
    assert_eq!(
        front.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        [11, 12, 13, 14]
    );
    assert_eq!(
        front
            .iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        ["AcDbLine", "AcDbLine", "AcDbLine", "AcDbPoint"],
        "projected circles/arcs are classified as LINE copies"
    );
    assert_segment(&front[0].geometry, ((0.0, 0.0), (10.0, 0.0)), "front line");
    assert_segment(
        &front[1].geometry,
        ((18.0, 0.0), (22.0, 0.0)),
        "front circle",
    );
    assert_segment(&front[2].geometry, ((0.0, 0.0), (2.0, 0.0)), "front arc");
    let SemanticGeometry::Point(pointed) = &front[3].geometry else {
        panic!("expected front POINT");
    };
    assert!(close(pointed.x, 1.0) && close(pointed.y, 3.0) && close(pointed.z, 0.0));

    // One undo removes the projected layers, copies and second viewport.
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let drawing_ref = drawing(&app);
    assert!(!drawing_ref
        .layers()
        .any(|layer| layer.name.starts_with("VIEW_")));
    assert_eq!(drawing_ref.entities().count(), base_entities);
    assert_eq!(drawing_ref.layouts().next().unwrap().viewports.len(), 1);
}
