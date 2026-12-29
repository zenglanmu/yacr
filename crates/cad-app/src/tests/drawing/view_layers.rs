
#[test]
fn view_layers_without_a_matching_viewport_fall_back_to_the_first_view() {
    // A manual VIEW_* layer on the default MAKEDRAWING sheet: its entity is not
    // a top-level model source and the default viewport freezes VIEW_* layers.
    let mut manual_entities = wide_rectangle();
    let mut manual_copy = ent(
        20,
        SemanticGeometry::Line {
            start: p(0.0, 0.0),
            end: p(10.0, 0.0),
        },
        20,
    );
    manual_copy.layer = LayerId(1);
    manual_entities.push(manual_copy);
    let layers = [(LayerId(0), "0", true), (LayerId(1), "VIEW_CUSTOM", true)];
    let (mut app, mut session) = app_with(&layers, manual_entities.clone());
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let layout = active_layout(&session);
    {
        let drawing = &app.workspace.documents[&DocumentId(1)].drawing;
        let row = drawing.layout(layout).expect("layout");
        assert_eq!(row.viewports.len(), 1);
        assert_eq!(
            row.viewports[0].layer_overrides.get(&LayerId(1)),
            Some(&true),
            "precondition: MAKEDRAWING freezes the existing VIEW_* layer"
        );
    }
    select(&mut session, &[20]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(outcome.objects.len(), 16, "only the layer-0 rectangle");

    let (mut baseline_app, mut baseline_session) = app_with(&layers, manual_entities);
    execute(
        &mut baseline_app,
        &mut baseline_session,
        CommandId::MakeDrawing,
    )
    .expect("MAKEDRAWING");
    select(&mut baseline_session, &[]);
    let baseline = execute(
        &mut baseline_app,
        &mut baseline_session,
        CommandId::DrawModelItems,
    )
    .expect("DRAWMODELITEMS");
    assert_eq!(paper_rows(&app), paper_rows(&baseline_app));
    assert_eq!(
        outcome.diagnostics[0].message,
        baseline.diagnostics[0].message
    );

    // A VIEW_* copy from another sheet: its creating sheet's viewport is not
    // in the active layout, and the new sheet's default viewport freezes it.
    let (mut cross_app, mut cross_session) = app_with(&[(LayerId(0), "0", true)], wide_rectangle());
    execute(&mut cross_app, &mut cross_session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut cross_app, &mut cross_session, "FRONT");
    let sheet_one_top = copy_id(&cross_app, "VIEW_TOP");
    execute(&mut cross_app, &mut cross_session, CommandId::NewSheet).expect("NEWSHEET");
    let second_layout = active_layout(&cross_session);
    let row = cross_app.workspace.documents[&DocumentId(1)]
        .drawing
        .layout(second_layout)
        .expect("second layout");
    assert_eq!(row.viewports.len(), 1, "NEWSHEET has one default viewport");
    assert_eq!(
        row.viewports[0].layer_overrides.get(
            &cross_app.workspace.documents[&DocumentId(1)]
                .drawing
                .layers()
                .find(|layer| layer.name == "VIEW_TOP")
                .expect("VIEW_TOP layer")
                .id
        ),
        Some(&true),
        "precondition: the new sheet freezes existing VIEW_* layers"
    );
    select(&mut cross_session, &[sheet_one_top]);
    let cross_outcome = execute(
        &mut cross_app,
        &mut cross_session,
        CommandId::DrawModelItems,
    )
    .expect("DRAWMODELITEMS falls back to the active sheet's first view");
    assert_eq!(cross_outcome.objects.len(), 16);
    let written = written_entities(&cross_app, &cross_outcome);
    let points = written_points(&written);
    let view = active_transform(&cross_app, &cross_session, 0);
    let ([vx0, vy0], [vx1, vy1]) = view.paper_bounds();
    for (x, y) in &points {
        assert!(
            *x >= vx0 - 1e-6 && *x <= vx1 + 1e-6 && *y >= vy0 - 1e-6 && *y <= vy1 + 1e-6,
            "written point ({x}, {y}) must stay inside the second sheet's viewport"
        );
    }
    assert!(
        cross_outcome.diagnostics[0]
            .message
            .contains(&format!("on layout {}", second_layout.0)),
        "{}",
        cross_outcome.diagnostics[0].message
    );
}

#[test]
fn standard_front_selection_uses_the_second_viewport() {
    let entities = rectangle(10, -50.0, 50.0, -10.0, 10.0);
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "STANDARD");
    let layout = active_layout(&session);
    let row = app.workspace.documents[&DocumentId(1)]
        .drawing
        .layout(layout)
        .expect("layout");
    assert_eq!(row.viewports.len(), 3, "STANDARD has three viewports");
    let front_copy = copy_id(&app, "VIEW_FRONT");
    select(&mut session, &[front_copy]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "the planar rectangle's vertical edges collapse in the standard front view"
    );
    assert_eq!(
        annotation_texts(&app),
        vec!["100.00".to_string()],
        "the standard front view writes the surviving edge's true model length"
    );
    let written = written_entities(&app, &outcome);
    let points = written_points(&written);
    let front = active_transform(&app, &session, 1).paper_bounds();
    let top = active_transform(&app, &session, 0).paper_bounds();
    let right = active_transform(&app, &session, 2).paper_bounds();
    for (x, y) in &points {
        assert!(
            *x <= front.1[0] + 2.0,
            "front-view item x {x} must stay in the lower-left band, not the side band"
        );
        assert!(
            *x < right.0[0],
            "front-view item x {x} must not reach the right viewport"
        );
        assert!(
            *y <= front.1[1] + 2.0 && *y < top.0[1],
            "front-view item y {y} must stay out of the upper-left top viewport"
        );
        assert!(
            *y >= front.0[1] - 2.0,
            "front-view item y {y} must stay in the lower-left band"
        );
    }
    let transform = active_transform(&app, &session, 1);
    let a = transform.model_to_paper(view_point("FRONT", p(-50.0, -10.0)));
    let b = transform.model_to_paper(view_point("FRONT", p(50.0, -10.0)));
    assert_dimension_line(
        &written,
        (a.x, a.y + 6.0),
        (b.x, b.y + 6.0),
        "standard front viewport projection",
    );
}

#[test]
fn standard_right_selection_uses_the_third_viewport() {
    let entities = rectangle(10, -10.0, 10.0, -30.0, 30.0);
    let (mut app, mut session) = app_with(&[(LayerId(0), "0", true)], entities);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "STANDARD");
    let right_copy = copy_id(&app, "VIEW_RIGHT");
    select(&mut session, &[right_copy]);
    let outcome =
        execute(&mut app, &mut session, CommandId::DrawModelItems).expect("DRAWMODELITEMS");
    assert_eq!(
        outcome.objects.len(),
        4,
        "the planar rectangle's horizontal edges collapse and the vertical edges \
         overlap in the standard right view"
    );
    assert_eq!(
        annotation_texts(&app),
        vec!["60.00".to_string()],
        "the surviving right-projected edge keeps its true model length"
    );
    let written = written_entities(&app, &outcome);
    let points = written_points(&written);
    let right = active_transform(&app, &session, 2);
    let ([rx0, ry0], [rx1, ry1]) = right.paper_bounds();
    for (x, y) in &points {
        assert!(
            *x >= rx0 - 1e-6 && *x <= rx1 + 1e-6 && *y >= ry0 - 1e-6 && *y <= ry1 + 1e-6,
            "written point ({x}, {y}) must stay inside the right viewport clip"
        );
    }
    let a = right.model_to_paper(view_point("RIGHT", p(10.0, -30.0)));
    let b = right.model_to_paper(view_point("RIGHT", p(10.0, 30.0)));
    assert_dimension_line(
        &written,
        (a.x, a.y + 6.0),
        (b.x, b.y + 6.0),
        "standard right viewport projection",
    );
}
