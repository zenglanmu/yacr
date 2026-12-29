
fn spline_raw(
    degree: u32,
    knots: Vec<f64>,
    control_points: Vec<Point3>,
    weights: Vec<f64>,
    closed: bool,
) -> SemanticGeometry {
    SemanticGeometry::Spline {
        degree,
        knots,
        control_points,
        weights,
        closed,
    }
}

/// The flattened control points of `points` under one authored view direction.
fn flattened_projection(direction: &str, points: &[Point3]) -> Vec<Point3> {
    points
        .iter()
        .map(|point| {
            let (x, y) = projected(direction, *point);
            point3(x, y, 0.0)
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
fn assert_spline(
    geometry: &SemanticGeometry,
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
    closed: bool,
    what: &str,
) {
    let SemanticGeometry::Spline {
        degree: got_degree,
        knots: got_knots,
        control_points: got_points,
        weights: got_weights,
        closed: got_closed,
    } = geometry
    else {
        panic!("{what}: expected SPLINE, got {geometry:?}");
    };
    assert_eq!(*got_degree, degree, "{what}: degree");
    assert_eq!(got_knots.as_slice(), knots, "{what}: knots");
    assert_eq!(
        got_points.len(),
        control_points.len(),
        "{what}: control point count"
    );
    for (index, (got, want)) in got_points.iter().zip(control_points.iter()).enumerate() {
        assert!(
            close(got.x, want.x) && close(got.y, want.y) && got.z == 0.0 && want.z == 0.0,
            "{what}: control point {index}: got {got:?}, want flattened {want:?}"
        );
    }
    assert_eq!(got_weights.as_slice(), weights, "{what}: weights");
    assert_eq!(*got_closed, closed, "{what}: closed");
}

#[test]
fn drawview_top_keeps_an_xy_spline_exact() {
    let control_points = vec![
        point3(0.0, 0.0, 0.0),
        point3(2.0, 4.0, 0.0),
        point3(4.0, 0.0, 0.0),
    ];
    let weights = vec![1.0, 1.0, 1.0];
    let knots = cad_geometry::clamped_uniform_knots(3, 2);
    let source = spline_raw(
        2,
        knots.clone(),
        control_points.clone(),
        weights.clone(),
        false,
    );
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbSpline", source, 7)]);
    make_sheet(&mut app, &mut session);
    let base_entities = drawing(&app).entities().count();
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("DRAWVIEW FRONT");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1, "top XY spline copy");
    assert_eq!(top[0].object.type_key, "AcDbSpline");
    assert_eq!(top[0].draw_order, 7);
    assert_spline(
        &top[0].geometry,
        2,
        &knots,
        &control_points,
        &weights,
        false,
        "top XY spline",
    );
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1, "front edge-on spline copy");
    assert_spline(
        &front[0].geometry,
        2,
        &knots,
        &flattened_projection("FRONT", &control_points),
        &weights,
        false,
        "front XY spline",
    );
    assert_eq!(
        drawing_ref.entities().count(),
        base_entities + 2,
        "one source plus exactly the two projected copies"
    );
}

#[test]
fn drawview_front_projects_spline_control_points_and_flattens_depth() {
    // XY spline: TOP keeps the control polygon, FRONT collapses model y to 0.
    let xy_points = vec![
        point3(1.0, 2.0, 0.0),
        point3(3.0, 4.0, 0.0),
        point3(5.0, 2.0, 0.0),
    ];
    let xy_knots = cad_geometry::clamped_uniform_knots(3, 2);
    let xy_source = spline_raw(2, xy_knots.clone(), xy_points.clone(), vec![1.0; 3], false);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbSpline", xy_source, 1)]);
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
    assert_spline(
        &top[0].geometry,
        2,
        &xy_knots,
        &flattened_projection("TOP", &xy_points),
        &[1.0; 3],
        false,
        "XY top spline",
    );
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_spline(
        &front[0].geometry,
        2,
        &xy_knots,
        &[
            point3(1.0, 0.0, 0.0),
            point3(3.0, 0.0, 0.0),
            point3(5.0, 0.0, 0.0),
        ],
        &[1.0; 3],
        false,
        "XY front spline",
    );

    // 3D spline (z != 0): TOP drops model z, FRONT keeps paper (x, model z).
    let points = vec![
        point3(1.0, 2.0, 5.0),
        point3(3.0, 4.0, 6.0),
        point3(5.0, 2.0, 7.0),
    ];
    let knots = cad_geometry::clamped_uniform_knots(3, 2);
    let source = spline_raw(2, knots.clone(), points.clone(), vec![1.0; 3], false);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbSpline", source, 1)]);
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
    assert_spline(
        &top[0].geometry,
        2,
        &knots,
        &[
            point3(1.0, 2.0, 0.0),
            point3(3.0, 4.0, 0.0),
            point3(5.0, 2.0, 0.0),
        ],
        &[1.0; 3],
        false,
        "3D top spline",
    );
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_spline(
        &front[0].geometry,
        2,
        &knots,
        &[
            point3(1.0, 5.0, 0.0),
            point3(3.0, 6.0, 0.0),
            point3(5.0, 7.0, 0.0),
        ],
        &[1.0; 3],
        false,
        "3D front spline",
    );
}

#[test]
fn drawview_side_elevations_map_spline_control_points() {
    let points = vec![
        point3(1.0, 2.0, 3.0),
        point3(4.0, -5.0, 6.0),
        point3(7.0, 8.0, -9.0),
    ];
    let knots = cad_geometry::clamped_uniform_knots(3, 2);
    for (direction, layer) in [
        ("RIGHT", "VIEW_RIGHT"),
        ("LEFT", "VIEW_LEFT"),
        ("BACK", "VIEW_BACK"),
        ("BOTTOM", "VIEW_BOTTOM"),
    ] {
        let source = spline_raw(2, knots.clone(), points.clone(), vec![1.0; 3], false);
        let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbSpline", source, 1)]);
        make_sheet(&mut app, &mut session);
        run(
            &mut app,
            &mut session,
            CommandId::DrawView,
            drawview(direction),
        )
        .expect("DRAWVIEW direction");
        let drawing_ref = drawing(&app);
        let rows = layer_entities(drawing_ref, layer);
        assert_eq!(rows.len(), 1, "{direction}: one spline copy");
        assert_eq!(rows[0].object.type_key, "AcDbSpline", "{direction}");
        assert_spline(
            &rows[0].geometry,
            2,
            &knots,
            &flattened_projection(direction, &points),
            &[1.0; 3],
            false,
            direction,
        );
        let top = layer_entities(drawing_ref, "VIEW_TOP");
        assert_eq!(top.len(), 1, "{direction}: top copy");
        assert_spline(
            &top[0].geometry,
            2,
            &knots,
            &flattened_projection("TOP", &points),
            &[1.0; 3],
            false,
            &format!("{direction} top"),
        );
    }
}

#[test]
fn drawview_keeps_an_edge_on_degenerate_spline_as_a_spline() {
    // All control points share x = 5; the FRONT projection collapses every
    // control point onto (5, 0). The copy is still a SPLINE (no skip, no
    // sampling, no diagnostic).
    let points = vec![
        point3(5.0, 0.0, 0.0),
        point3(5.0, 4.0, 0.0),
        point3(5.0, 8.0, 0.0),
    ];
    let knots = cad_geometry::clamped_uniform_knots(3, 2);
    let source = spline_raw(2, knots.clone(), points.clone(), vec![1.0; 3], false);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbSpline", source, 1)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("degenerate edge-on spline still produces a view");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");

    let drawing_ref = drawing(&app);
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1, "degenerate spline is not skipped");
    assert_eq!(front[0].object.type_key, "AcDbSpline");
    let collapsed = vec![
        point3(5.0, 0.0, 0.0),
        point3(5.0, 0.0, 0.0),
        point3(5.0, 0.0, 0.0),
    ];
    assert_spline(
        &front[0].geometry,
        2,
        &knots,
        &collapsed,
        &[1.0; 3],
        false,
        "degenerate front spline",
    );
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1);
    assert_spline(
        &top[0].geometry,
        2,
        &knots,
        &points,
        &[1.0; 3],
        false,
        "degenerate top spline",
    );
}

#[test]
fn drawview_preserves_closed_and_rational_spline_data() {
    let points = vec![
        point3(2.0, 0.0, 0.0),
        point3(4.0, -2.0, 0.0),
        point3(6.0, 0.0, 0.0),
        point3(4.0, 2.0, 0.0),
    ];
    let weights = vec![1.0, 2.0, 1.0, 1.0];
    let knots = cad_geometry::clamped_uniform_knots(4, 3);
    let source = spline_raw(3, knots.clone(), points.clone(), weights.clone(), true);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbSpline", source, 1)]);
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
    assert_eq!(top[0].object.type_key, "AcDbSpline");
    assert_spline(
        &top[0].geometry,
        3,
        &knots,
        &points,
        &weights,
        true,
        "closed rational top spline",
    );
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1);
    assert_eq!(front[0].object.type_key, "AcDbSpline");
    assert_spline(
        &front[0].geometry,
        3,
        &knots,
        &flattened_projection("FRONT", &points),
        &weights,
        true,
        "closed rational front spline",
    );
}

#[test]
fn drawview_accepts_a_spline_only_model_and_fits_both_projections() {
    let points = vec![
        point3(10.0, 20.0, 0.0),
        point3(12.0, 24.0, 0.0),
        point3(14.0, 20.0, 0.0),
    ];
    let knots = cad_geometry::clamped_uniform_knots(3, 2);
    let source = spline_raw(2, knots.clone(), points.clone(), vec![1.0; 3], false);
    let (mut app, mut session) = sheet_app(vec![entity(1, "AcDbSpline", source, 1)]);
    make_sheet(&mut app, &mut session);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("a spline-only model produces a view (not drawing.view_empty)");
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 1, "top copy");
    assert_eq!(top[0].object.type_key, "AcDbSpline");
    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 1, "front copy");
    assert_eq!(front[0].object.type_key, "AcDbSpline");

    let layout = drawing_ref.layouts().next().expect("sheet");
    assert_eq!(layout.viewports.len(), 2, "top + side viewports");
    // Top control-hull bounds: x 10..14, y 20..24. Front: x 10..14, y 0..0.
    assert_view_centered(&layout.viewports[0], (12.0, 22.0), "spline-only top fit");
    assert_view_centered(&layout.viewports[1], (12.0, 0.0), "spline-only front fit");
}

#[test]
fn drawview_spline_copies_keep_source_order_draw_order_and_class_keys() {
    let spline_points = vec![
        point3(20.0, 0.0, 0.0),
        point3(22.0, 4.0, 0.0),
        point3(24.0, 0.0, 0.0),
    ];
    let spline_knots = cad_geometry::clamped_uniform_knots(3, 2);
    let source_spline = spline_raw(
        2,
        spline_knots.clone(),
        spline_points.clone(),
        vec![1.0; 3],
        false,
    );
    let entities = vec![
        entity(
            1,
            "AcDbLine",
            line_geometry((0.0, 0.0, 0.0), (10.0, 0.0, 0.0)),
            11,
        ),
        entity(2, "AcDbSpline", source_spline, 12),
        entity(
            3,
            "AcDbCircle",
            circle_geometry((30.0, 0.0, 0.0), (0.0, 0.0, 1.0), 2.0),
            13,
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
    assert_eq!(outcome.objects.len(), 6, "3 top + 3 front copies");

    let drawing_ref = drawing(&app);
    let top = layer_entities(drawing_ref, "VIEW_TOP");
    assert_eq!(top.len(), 3);
    assert_eq!(
        top.iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        ["AcDbLine", "AcDbSpline", "AcDbCircle"]
    );
    assert_eq!(
        top.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        [11, 12, 13]
    );
    assert_spline(
        &top[1].geometry,
        2,
        &spline_knots,
        &spline_points,
        &[1.0; 3],
        false,
        "mixed top spline",
    );

    let front = layer_entities(drawing_ref, "VIEW_FRONT");
    assert_eq!(front.len(), 3);
    assert_eq!(
        front
            .iter()
            .map(|row| row.object.type_key.as_str())
            .collect::<Vec<_>>(),
        ["AcDbLine", "AcDbSpline", "AcDbLine"],
        "edge-on circle is a LINE copy; SPLINE keeps its class"
    );
    assert_eq!(
        front.iter().map(|row| row.draw_order).collect::<Vec<_>>(),
        [11, 12, 13]
    );
    assert_spline(
        &front[1].geometry,
        2,
        &spline_knots,
        &flattened_projection("FRONT", &spline_points),
        &[1.0; 3],
        false,
        "mixed front spline",
    );
}
