
#[test]
fn hidden_rotate_zero_is_identical_to_an_omitted_rotation() {
    let (mut default_app, mut default_session) = make_hidden_rotation_app(hidden_fixture());
    let default_outcome =
        run_hidden_rotated(&mut default_app, &mut default_session, "FRONT", 1.0, None)
            .expect("omitted rotation");
    let (mut zero_app, mut zero_session) = make_hidden_rotation_app(hidden_fixture());
    let zero_outcome =
        run_hidden_rotated(&mut zero_app, &mut zero_session, "FRONT", 1.0, Some(0.0))
            .expect("ROTATE 0");
    assert_eq!(
        default_outcome.diagnostics[0].message, zero_outcome.diagnostics[0].message,
        "ROTATE 0 keeps the exact untouched HIDDEN diagnostic"
    );
    assert_eq!(
        default_outcome.diagnostics[0].code,
        "drawing.view_hidden_created"
    );
    assert!(
        !zero_outcome.diagnostics[0].message.contains("rotated"),
        "no rotation suffix for ROTATE 0"
    );
    assert_eq!(default_outcome.objects, zero_outcome.objects);
    for name in ["VIEW_TOP", "VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
        assert_eq!(
            layer_entities(drawing(&default_app), name),
            layer_entities(drawing(&zero_app), name),
            "{name}: geometry and row identity"
        );
    }
    let default_layout = active_layout(&default_session);
    let zero_layout = active_layout(&zero_session);
    let default_sheet = drawing(&default_app).layout(default_layout).expect("sheet");
    let zero_sheet = drawing(&zero_app).layout(zero_layout).expect("sheet");
    assert_eq!(default_sheet.viewports.len(), zero_sheet.viewports.len());
    for (base, zero) in default_sheet
        .viewports
        .iter()
        .zip(zero_sheet.viewports.iter())
    {
        assert_same_matrix(
            base.model_to_paper.matrix,
            zero.model_to_paper.matrix,
            "ROTATE 0 matrix",
        );
        assert_eq!(base.clip, zero.clip);
    }
    for (app, session, what) in [
        (&default_app, &default_session, "omitted"),
        (&zero_app, &zero_session, "ROTATE 0"),
    ] {
        let layout = active_layout(session);
        for name in ["VIEW_FRONT", "VIEW_HIDDEN_FRONT"] {
            assert!(
                !app.drawing_view_rotations.contains_key(&(
                    DocumentId(1),
                    layout,
                    layer_id(app, name)
                )),
                "{what}: {name} has no record"
            );
        }
        assert!(app.drawing_view_rotations.is_empty(), "{what}: no records");
    }
}

#[test]
fn hidden_rotated_model_items_project_through_the_visible_layer_record() {
    let degrees = 90.0;
    let center = (15.0, 5.0);
    let rotated_start = rotate_about((20.0, 0.0), center, degrees);
    let rotated_end = rotate_about((30.0, 10.0), center, degrees);

    for (layers, what) in [
        (&["VIEW_FRONT"][..], "visible layer"),
        (&["VIEW_HIDDEN_FRONT"][..], "hidden layer"),
        (
            &["VIEW_FRONT", "VIEW_HIDDEN_FRONT"][..],
            "both paired layers",
        ),
    ] {
        let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
        run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(degrees))
            .expect("FRONT HIDDEN ROTATE 90");
        let mut ids = Vec::new();
        for name in layers {
            let entity = layer_entities(drawing(&app), name)
                .into_iter()
                .find(|entity| matches!(entity.geometry, SemanticGeometry::Line { .. }))
                .unwrap_or_else(|| panic!("{what}: {name} has no LINE copy"));
            ids.push(entity.id.0);
        }
        let transform = viewport_transform(&app, &session, 1);
        let ((ax, ay), (bx, by), (tx, ty)) = expected_dimension_line(
            &transform,
            point3(rotated_start.0, rotated_start.1, 0.0),
            point3(rotated_end.0, rotated_end.1, 0.0),
        );
        let before_count = entity_count(&app);
        let before_revision = revision(&app);
        select(&mut session, &ids);
        let outcome = run(
            &mut app,
            &mut session,
            CommandId::DrawModelItems,
            CommandPayload::None,
        )
        .unwrap_or_else(|error| panic!("DRAWMODELITEMS {what}: {error}"));
        assert_eq!(outcome.objects.len(), 4, "{what}: one linear dimension");
        assert_eq!(entity_count(&app), before_count + 4, "{what}");
        assert_eq!(revision(&app), Revision(before_revision.0 + 1), "{what}");
        let written = written_entities(&app, &outcome);
        assert_has_line(&written, (ax, ay), (bx, by), what);
        assert_has_text(&written, "14.14", (tx, ty), what);
        assert_inside(&written, &transform, what);
        let diagnostic = &outcome.diagnostics[0];
        assert_eq!(diagnostic.code, "drawing.model_items", "{what}");
        assert!(
            diagnostic.message.contains("wrote 1 linear dimension(s)"),
            "{what}: {}",
            diagnostic.message
        );
        // The true model length stays 14.14: only the placement rotates.
        let unrotated_transform = {
            let (mut plain_app, mut plain_session) = make_hidden_rotation_app(hidden_fixture());
            run_hidden_rotated(&mut plain_app, &mut plain_session, "FRONT", 1.0, None)
                .expect("plain hidden FRONT");
            let plain_transform = viewport_transform(&plain_app, &plain_session, 1);
            let ((ux, uy), (vx, vy), _) = expected_dimension_line(
                &plain_transform,
                point3(20.0, 0.0, 0.0),
                point3(30.0, 10.0, 0.0),
            );
            (ux, uy, vx, vy)
        };
        assert!(
            !(close(ax, unrotated_transform.0)
                && close(ay, unrotated_transform.1)
                && close(bx, unrotated_transform.2)
                && close(by, unrotated_transform.3)),
            "{what}: the dimension lands on the rotated copy, not the old projection"
        );
        run(
            &mut app,
            &mut session,
            CommandId::Undo,
            CommandPayload::None,
        )
        .expect("undo model items");
        assert_eq!(entity_count(&app), before_count, "{what}: one undo step");
        run(
            &mut app,
            &mut session,
            CommandId::Redo,
            CommandPayload::None,
        )
        .expect("redo model items");
        assert_eq!(entity_count(&app), before_count + 4, "{what}: redo");
    }
}

#[test]
fn centerline_on_rotated_hidden_pair_copies_still_maps_the_pair_viewport() {
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(90.0))
        .expect("FRONT HIDDEN ROTATE 90");
    // The FRONT box square (0..10)^2 rotates about (15,5) to x 10..20,
    // y -10..0. Select one visible and one hidden horizontal edge at y=0 and
    // y=-10; the centerline is the y=-5 mid line between x=10 and x=20.
    let visible_line = copy_line_id(&app, "VIEW_FRONT", (20.0, 0.0, 0.0), (10.0, 0.0, 0.0));
    let hidden_line = copy_line_id(
        &app,
        "VIEW_HIDDEN_FRONT",
        (10.0, -10.0, 0.0),
        (20.0, -10.0, 0.0),
    );
    let transform = viewport_transform(&app, &session, 1);
    let start = transform.model_to_paper(point3(10.0, -5.0, 0.0));
    let end = transform.model_to_paper(point3(20.0, -5.0, 0.0));
    let layout = active_layout(&session);
    let before_count = entity_count(&app);
    select(&mut session, &[visible_line, hidden_line]);
    let outcome = center_line(&mut app, &mut session)
        .unwrap_or_else(|error| panic!("CENTERLINE on rotated hidden pair: {error}"));
    assert_eq!(outcome.objects.len(), 1, "one paper centerline");
    assert_eq!(entity_count(&app), before_count + 1);
    let written = written_entities(&app, &outcome);
    assert_eq!(written[0].layer, LayerId(0));
    assert_eq!(written[0].space, SpaceId::Paper(layout));
    assert_eq!(written[0].draw_order, 805);
    assert_has_line(
        &written,
        (start.x, start.y),
        (end.x, end.y),
        "rotated hidden pair centerline",
    );
}

#[test]
fn appending_a_second_rotated_hidden_view_keeps_earlier_geometry_and_refits_every_band() {
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(30.0))
        .expect("FRONT HIDDEN ROTATE 30");
    let front_visible = layer_entities(drawing(&app), "VIEW_FRONT");
    let front_hidden = layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT");
    let outcome = run_hidden_rotated(&mut app, &mut session, "RIGHT", 1.0, Some(45.0))
        .expect("RIGHT HIDDEN ROTATE 45");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_FRONT"),
        front_visible,
        "the earlier rotated visible layer is untouched"
    );
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT"),
        front_hidden,
        "the earlier rotated hidden layer is untouched"
    );
    let layout_id = active_layout(&session);
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, layer_id(&app, "VIEW_FRONT")))
            .copied(),
        Some((30.0, (15.0, 5.0)))
    );
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, layer_id(&app, "VIEW_RIGHT")))
            .copied(),
        Some((45.0, (5.0, 5.0)))
    );
    assert_eq!(app.drawing_view_rotations.len(), 2);
    let sheet = drawing(&app).layout(layout_id).expect("sheet").clone();
    assert_eq!(sheet.viewports.len(), 3);
    let region = crate::app_drawing_sheet::layout_view_region(drawing(&app), layout_id);
    let clips = crate::app_drawing_sheet::projected_view_clips(region, 3);
    for (index, viewport) in sheet.viewports.iter().enumerate() {
        assert_eq!(clip_bounds(&viewport.clip), clips[index], "band {index}");
    }
    let expected = [
        ("VIEW_TOP", vec!["VIEW_TOP"]),
        ("VIEW_FRONT", vec!["VIEW_FRONT", "VIEW_HIDDEN_FRONT"]),
        ("VIEW_RIGHT", vec!["VIEW_RIGHT", "VIEW_HIDDEN_RIGHT"]),
    ];
    for (index, (what, names)) in expected.into_iter().enumerate() {
        let (min, max) = combined_bounds(&app, &names);
        let fit = crate::app_drawing_view::fit_transform_scaled(
            min,
            max,
            clips[index].0,
            clips[index].1,
            1.0,
        );
        assert_same_matrix(
            sheet.viewports[index].model_to_paper.matrix,
            fit.matrix,
            &format!("refit {what}"),
        );
    }
    let top_id = layer_id(&app, "VIEW_TOP");
    let front_id = layer_id(&app, "VIEW_FRONT");
    let front_hidden_id = layer_id(&app, "VIEW_HIDDEN_FRONT");
    let right_id = layer_id(&app, "VIEW_RIGHT");
    let right_hidden_id = layer_id(&app, "VIEW_HIDDEN_RIGHT");
    assert!(!frozen(&sheet.viewports[0], top_id));
    assert!(frozen(&sheet.viewports[0], front_id));
    assert!(frozen(&sheet.viewports[0], right_id));
    assert!(!frozen(&sheet.viewports[1], front_id));
    assert!(!frozen(&sheet.viewports[1], front_hidden_id));
    assert!(frozen(&sheet.viewports[1], right_id));
    assert!(!frozen(&sheet.viewports[2], right_id));
    assert!(!frozen(&sheet.viewports[2], right_hidden_id));
    assert!(frozen(&sheet.viewports[2], front_id));
    assert!(frozen(&sheet.viewports[2], top_id));
}

#[test]
fn plain_and_hidden_views_append_each_other_without_losing_rotations() {
    // Rotated HIDDEN first, then a plain DRAWVIEW: the plain path keeps its
    // old layer/diagnostic and the persisted rotation record drives the refit
    // of the earlier rotated pair.
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(90.0))
        .expect("FRONT HIDDEN ROTATE 90");
    let front_visible = layer_entities(drawing(&app), "VIEW_FRONT");
    let front_hidden = layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT");
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        drawview("RIGHT"),
    )
    .expect("plain RIGHT after rotated HIDDEN FRONT");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_created");
    assert!(outcome.diagnostics[0].message.contains("VIEW_RIGHT"));
    assert!(!has_layer(&app, "VIEW_HIDDEN_RIGHT"));
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_FRONT"),
        front_visible,
        "rotated visible layer untouched"
    );
    assert_eq!(
        layer_entities(drawing(&app), "VIEW_HIDDEN_FRONT"),
        front_hidden,
        "rotated hidden layer untouched"
    );
    let layout_id = active_layout(&session);
    assert_eq!(
        app.drawing_view_rotations
            .get(&(DocumentId(1), layout_id, layer_id(&app, "VIEW_FRONT")))
            .copied(),
        Some((90.0, (15.0, 5.0)))
    );
    assert!(
        !app.drawing_view_rotations.contains_key(&(
            DocumentId(1),
            layout_id,
            layer_id(&app, "VIEW_RIGHT")
        )),
        "a plain appended view has no rotation record"
    );

    // Plain view first, then a rotated HIDDEN append: the plain layer and its
    // viewport semantics stay, and the new pair records its own centre.
    let (mut app2, mut session2) = make_hidden_rotation_app(hidden_fixture());
    run(
        &mut app2,
        &mut session2,
        CommandId::DrawView,
        drawview("FRONT"),
    )
    .expect("plain FRONT");
    let plain_front = layer_entities(drawing(&app2), "VIEW_FRONT");
    let outcome = run_hidden_rotated(&mut app2, &mut session2, "RIGHT", 1.0, Some(45.0))
        .expect("RIGHT HIDDEN ROTATE 45 after plain FRONT");
    assert_eq!(outcome.diagnostics[0].code, "drawing.view_hidden_created");
    assert_eq!(
        layer_entities(drawing(&app2), "VIEW_FRONT"),
        plain_front,
        "the plain view copies are untouched"
    );
    let layout2 = active_layout(&session2);
    assert_eq!(
        app2.drawing_view_rotations
            .get(&(DocumentId(1), layout2, layer_id(&app2, "VIEW_RIGHT")))
            .copied(),
        Some((45.0, (5.0, 5.0)))
    );
    assert_eq!(
        drawing(&app2)
            .layout(layout2)
            .expect("sheet")
            .viewports
            .len(),
        3
    );
    assert!(has_layer(&app2, "VIEW_HIDDEN_RIGHT"));
}

#[test]
fn four_rotated_hidden_side_views_fit_and_the_fifth_is_refused() {
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    let cases = [
        ("FRONT", 10.0, (15.0, 5.0)),
        ("RIGHT", 20.0, (5.0, 5.0)),
        ("BACK", 30.0, (-15.0, 5.0)),
        ("LEFT", 40.0, (-5.0, 5.0)),
    ];
    for (direction, degrees, expected_center) in cases {
        run_hidden_rotated(&mut app, &mut session, direction, 1.0, Some(degrees))
            .unwrap_or_else(|error| panic!("{direction} HIDDEN ROTATE {degrees}: {error}"));
        let layout_id = active_layout(&session);
        assert_eq!(
            app.drawing_view_rotations
                .get(&(
                    DocumentId(1),
                    layout_id,
                    layer_id(&app, &format!("VIEW_{direction}"))
                ))
                .copied(),
            Some((degrees, expected_center)),
            "{direction}: record centre"
        );
    }
    let layout_id = active_layout(&session);
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        5,
        "top + four rotated hidden side views"
    );
    let revision_before = revision(&app);
    let layers_before = drawing(&app).layers().count();
    let error = run_hidden_rotated(&mut app, &mut session, "BOTTOM", 1.0, Some(50.0))
        .expect_err("a fifth side view is refused");
    assert!(format!("{error}").contains("drawing.view_limit"), "{error}");
    assert_eq!(revision(&app), revision_before);
    assert_eq!(drawing(&app).layers().count(), layers_before);
    assert_eq!(
        drawing(&app)
            .layout(layout_id)
            .expect("sheet")
            .viewports
            .len(),
        5
    );
    let error = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(60.0))
        .expect_err("a repeated direction is refused");
    assert!(
        format!("{error}").contains("drawing.view_exists"),
        "{error}"
    );
    assert_eq!(revision(&app), revision_before);
}

#[test]
fn hidden_rotate_refusals_and_invalid_angles_leave_no_write() {
    let (mut app, mut session) = make_hidden_rotation_app(hidden_fixture());
    let layout = active_layout(&session);
    let check_zero_write = |app: &Application, what: &str| {
        assert!(app.drawing_view_rotations.is_empty(), "{what}: no record");
        assert_eq!(
            drawing(app).layout(layout).expect("sheet").viewports.len(),
            1,
            "{what}: viewport count"
        );
    };
    for rotate in [None, Some(30.0)] {
        let revision_before = revision(&app);
        let layers_before = drawing(&app).layers().count();
        let error = run_hidden_rotated(&mut app, &mut session, "STANDARD", 1.0, rotate)
            .expect_err("STANDARD HIDDEN is refused");
        assert!(
            format!("{error}").contains("drawing.view_hidden"),
            "STANDARD hidden rotate {rotate:?}: {error}"
        );
        assert_eq!(revision(&app), revision_before);
        assert_eq!(drawing(&app).layers().count(), layers_before);
        check_zero_write(&app, &format!("STANDARD {rotate:?}"));
    }
    let revision_before = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        CommandId::DrawView,
        CommandPayload::DrawingView(crate::DrawingViewInput {
            direction: "STANDARD".into(),
            scale: 1.0,
            rotate: Some(0.0),
            hidden: false,
        }),
    )
    .expect_err("STANDARD still refuses ROTATE 0");
    assert!(
        format!("{error}").contains("drawing.view_rotate"),
        "{error}"
    );
    assert_eq!(revision(&app), revision_before);
    for rotate in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let error = run_hidden_rotated(&mut app, &mut session, "FRONT", 1.0, Some(rotate))
            .expect_err("non-finite HIDDEN ROTATE is refused");
        assert!(
            format!("{error}").contains("drawing.view_rotate"),
            "{error}"
        );
        assert_eq!(revision(&app), revision_before);
    }
    let error = run_hidden_rotated(&mut app, &mut session, "SIDE", 1.0, Some(30.0))
        .expect_err("unknown direction keeps the old unsupported code");
    assert!(
        format!("{error}").contains("drawing.view_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app), revision_before);
    check_zero_write(&app, "refusals");
}
