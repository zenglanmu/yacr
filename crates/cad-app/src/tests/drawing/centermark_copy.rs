#[test]
fn centermark_on_copy_uses_the_paper_radius_for_arm_options_and_refuses_bad_arms() {
    let mut f = front_circle_fixture();
    let layout = f.layout;
    let center = f.paper_center;
    let radius = f.paper_radius;
    select(&mut f.session, &[f.copy_id]);
    let outcome = center_mark(
        &mut f.app,
        &mut f.session,
        arm_payload(Some(crate::CenterArm::Absolute(5.0))),
    )
    .expect("absolute arm");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length 5 drawing units"
    );
    let entities = created(&f.app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(
        &entities,
        p3(center.x - 5.0, center.y, 0.0),
        p3(center.x + 5.0, center.y, 0.0),
    );
    assert_line(
        &entities,
        p3(center.x, center.y - 5.0, 0.0),
        p3(center.x, center.y + 5.0, 0.0),
    );
    select(&mut f.session, &[f.copy_id]);
    let outcome = center_mark(
        &mut f.app,
        &mut f.session,
        arm_payload(Some(crate::CenterArm::Factor(2.0))),
    )
    .expect("radius factor");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length is 2 x the source radius"
    );
    let arm = radius * 2.0;
    let entities = created(&f.app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(
        &entities,
        p3(center.x - arm, center.y, 0.0),
        p3(center.x + arm, center.y, 0.0),
    );
    assert_line(
        &entities,
        p3(center.x, center.y - arm, 0.0),
        p3(center.x, center.y + arm, 0.0),
    );
    let before_revision = revision(&f.app);
    let depth = undo_depth(&f.app);
    let count = entity_count(&f.app);
    for arm in [
        crate::CenterArm::Absolute(0.0),
        crate::CenterArm::Absolute(f64::NAN),
        crate::CenterArm::Factor(-0.5),
        crate::CenterArm::Factor(f64::INFINITY),
    ] {
        select(&mut f.session, &[f.copy_id]);
        expect_code(
            center_mark(&mut f.app, &mut f.session, arm_payload(Some(arm))),
            "centermark.invalid_arm",
        );
        assert_eq!(revision(&f.app), before_revision);
        assert_eq!(undo_depth(&f.app), depth);
        assert_eq!(entity_count(&f.app), count);
    }
}
#[test]
fn centermark_on_two_same_layer_copy_circles_writes_four_paper_lines() {
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![
            model_circle(1, (10.0, 20.0, 3.0), (0.0, 1.0, 0.0), 10.0),
            model_circle(2, (40.0, 15.0, 5.0), (0.0, 1.0, 0.0), 5.0),
        ],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let first = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (radius - 10.0).abs() <= 1e-6
        )
    });
    let second = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (radius - 5.0).abs() <= 1e-6
        )
    });
    let layout = layout_of(&session);
    let transform = supported_viewport(&app, &session, 1);
    let mut expected = Vec::new();
    for id in [first, second] {
        let copy = copy_entity(&app, id);
        let (center, radius) = match &copy.geometry {
            SemanticGeometry::Circle { center, radius, .. } => (*center, *radius),
            other => panic!("expected a copy circle: {other:?}"),
        };
        expected.push(expected_mark(&transform, center, radius));
    }
    let before_revision = revision(&app);
    let before_count = entity_count(&app);
    let before_depth = undo_depth(&app);
    select(&mut session, &[first, second]);
    let outcome = center_mark(&mut app, &mut session, CommandPayload::None).expect("centermark");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(entity_count(&app), before_count + 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_depth + 1);
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, layout);
    for (_, h_start, h_end, v_start, v_end) in expected {
        assert_line(&entities, h_start, h_end);
        assert_line(&entities, v_start, v_end);
    }
}
#[test]
fn centermark_copy_refusals_keep_the_existing_codes_and_write_nothing() {
    // (a) An ordinary model-space circle: the old `centermark.paper_space` gate.
    let (mut app, mut session) = sheet_with(
        &[(LayerId(0), "0", true)],
        Vec::new(),
        vec![model_circle(1, (5.0, 5.0, 2.0), (0.0, 0.0, 1.0), 10.0)],
    );
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[1]);
    let text = expect_code(
        center_mark(&mut app, &mut session, CommandPayload::None),
        "centermark.paper_space",
    );
    assert!(text.contains("entity 1 is not on sheet 1"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // (b) A copy LINE on the displayed copy layer is not a circle.
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![model_line(1, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0))],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let line_copy = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(&entity.geometry, SemanticGeometry::Line { .. })
    });
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[line_copy]);
    expect_code(
        center_mark(&mut app, &mut session, CommandPayload::None),
        "centermark.unsupported",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // (c) A paper CIRCLE mixed with a copy CIRCLE: refused on the copy row.
    let (mut app, mut session) = sheet_with(
        &[(LayerId(0), "0", true), (LayerId(1), "VIEW_FRONT", true)],
        Vec::new(),
        vec![
            entity_on(
                1,
                LayerId(0),
                SpaceId::Paper(LayoutId(1)),
                "AcDbCircle",
                SemanticGeometry::Circle {
                    center: p3(50.0, 80.0, 0.0),
                    normal: p3(0.0, 0.0, 1.0),
                    radius: 10.0,
                },
            ),
            copy_circle_on(2, LayerId(1), (10.0, 10.0, 0.0), 5.0),
        ],
    );
    let before_revision = revision(&app);
    let count = entity_count(&app);
    for ids in [vec![1u128, 2], vec![2, 1]] {
        select(&mut session, &ids);
        let text = expect_code(
            center_mark(&mut app, &mut session, CommandPayload::None),
            "centermark.paper_space",
        );
        assert!(text.contains("entity 2 is not on sheet 1"), "{text}");
    }
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // (d) Two copy CIRCLEs on different copy layers.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_TOP", true),
        ],
        Vec::new(),
        vec![
            copy_circle_on(2, LayerId(1), (10.0, 10.0, 0.0), 5.0),
            copy_circle_on(3, LayerId(2), (20.0, 20.0, 0.0), 4.0),
        ],
    );
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[2, 3]);
    expect_code(
        center_mark(&mut app, &mut session, CommandPayload::None),
        "centermark.paper_space",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // (e) A hidden copy layer (layer table) keeps the existing refusal.
    let mut f = front_circle_fixture();
    execute_payload(
        &mut f.app,
        &mut f.session,
        CommandId::SetLayerProperty,
        CommandPayload::DashLayer(DashLayerOps::Off(vec!["VIEW_FRONT".into()])),
    )
    .expect("-LAYER OFF VIEW_FRONT");
    assert!(
        !drawing(&f.app)
            .layer(layer_id(&f.app, "VIEW_FRONT"))
            .unwrap()
            .visible
    );
    let before_revision = revision(&f.app);
    let count = entity_count(&f.app);
    let depth = undo_depth(&f.app);
    select(&mut f.session, &[f.copy_id]);
    expect_code(
        center_mark(&mut f.app, &mut f.session, CommandPayload::None),
        "centermark.paper_space",
    );
    assert_eq!(revision(&f.app), before_revision);
    assert_eq!(entity_count(&f.app), count);
    assert_eq!(undo_depth(&f.app), depth);
    // (f) A manual `VIEW_CUSTOM` copy layer with no matching viewport.
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true), (LayerId(1), "VIEW_CUSTOM", true)],
        vec![
            model_circle(1, (0.0, 0.0, 0.0), (0.0, 0.0, 1.0), 5.0),
            copy_circle_on(2, LayerId(1), (10.0, 10.0, 0.0), 5.0),
        ],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[2]);
    expect_code(
        center_mark(&mut app, &mut session, CommandPayload::None),
        "centermark.paper_space",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
}
#[test]
fn centerline_on_front_copy_lines_writes_one_paper_line_and_undoes_once() {
    let mut f = front_lines_fixture();
    let layout = f.layout;
    let before_revision = revision(&f.app);
    let before_count = entity_count(&f.app);
    let before_depth = undo_depth(&f.app);
    let copy_a_before = copy_entity(&f.app, f.copy_a);
    let copy_b_before = copy_entity(&f.app, f.copy_b);
    select(&mut f.session, &[f.copy_a, f.copy_b]);
    let outcome =
        center_line(&mut f.app, &mut f.session, CommandPayload::None).expect("centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 0 and gap 0"
    );
    assert_eq!(entity_count(&f.app), before_count + 1);
    assert_eq!(revision(&f.app), Revision(before_revision.0 + 1));
    assert_eq!(
        undo_depth(&f.app),
        before_depth + 1,
        "one transaction / one undo step"
    );
    let entities = created(&f.app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(&entities, f.paper_start, f.paper_end);
    assert_eq!(
        copy_entity(&f.app, f.copy_a).geometry,
        copy_a_before.geometry
    );
    assert_eq!(
        copy_entity(&f.app, f.copy_b).geometry,
        copy_b_before.geometry
    );
    assert_eq!(copy_entity(&f.app, f.copy_a).space, SpaceId::Model);
    assert_eq!(
        copy_entity(&f.app, f.copy_b).layer,
        layer_id(&f.app, "VIEW_FRONT")
    );
    undo(&mut f.app, &mut f.session);
    assert_eq!(entity_count(&f.app), before_count);
    assert_eq!(undo_depth(&f.app), before_depth);
}
#[test]
fn centerline_on_copy_uses_paper_mm_extension_and_gap() {
    let mut f = front_lines_fixture();
    let layout = f.layout;
    let paper_start = f.paper_start;
    let paper_end = f.paper_end;
    // Overlap `[20, 100]` in FRONT paper mm grows by net = 5 - 2 = 3 at each end.
    select(&mut f.session, &[f.copy_a, f.copy_b]);
    let outcome = center_line(&mut f.app, &mut f.session, options_payload(5.0, 2.0))
        .expect("extension and gap");
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERLINE: one midway LINE across the projection overlap with extension 5 and gap 2"
    );
    let entities = created(&f.app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(
        &entities,
        p3(paper_start.x - 3.0, paper_start.y, 0.0),
        p3(paper_end.x + 3.0, paper_end.y, 0.0),
    );
    let count = entity_count(&f.app);
    let before_revision = revision(&f.app);
    for (extension, gap) in [(-1.0, 0.0), (0.0, f64::NAN), (f64::INFINITY, 0.0)] {
        select(&mut f.session, &[f.copy_a, f.copy_b]);
        expect_code(
            center_line(&mut f.app, &mut f.session, options_payload(extension, gap)),
            "centerline.invalid_option",
        );
        assert_eq!(revision(&f.app), before_revision);
        assert_eq!(entity_count(&f.app), count);
    }
}
#[test]
fn centerline_copy_refusals_keep_the_existing_codes_and_write_nothing() {
    // One copy LINE only, copies from different view layers, a model LINE
    // mixed with a copy LINE.
    let mut f = front_lines_fixture();
    let top_line = copy_line_at_y(&f.app, "VIEW_TOP", 0.0);
    let before_revision = revision(&f.app);
    let count = entity_count(&f.app);
    for (ids, code) in [
        (vec![f.copy_a], "centerline.selection"),
        (vec![f.copy_a, top_line], "centerline.paper_space"),
        (vec![1, f.copy_a], "centerline.paper_space"),
    ] {
        select(&mut f.session, &ids);
        expect_code(
            center_line(&mut f.app, &mut f.session, CommandPayload::None),
            code,
        );
    }
    assert_eq!(revision(&f.app), before_revision);
    assert_eq!(entity_count(&f.app), count);
    // A hidden copy layer.
    execute_payload(
        &mut f.app,
        &mut f.session,
        CommandId::SetLayerProperty,
        CommandPayload::DashLayer(DashLayerOps::Off(vec!["VIEW_FRONT".into()])),
    )
    .expect("-LAYER OFF VIEW_FRONT");
    let before_revision = revision(&f.app);
    let count = entity_count(&f.app);
    let depth = undo_depth(&f.app);
    select(&mut f.session, &[f.copy_a, f.copy_b]);
    expect_code(
        center_line(&mut f.app, &mut f.session, CommandPayload::None),
        "centerline.paper_space",
    );
    assert_eq!(revision(&f.app), before_revision);
    assert_eq!(entity_count(&f.app), count);
    assert_eq!(undo_depth(&f.app), depth);
    // A non-LINE copy mixed with a copy LINE, then two perpendicular copies on
    // the same displayed copy layer (the new angle-bisector path).
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![
            model_line(1, (0.0, 0.0, 10.0), (100.0, 0.0, 10.0)),
            model_line(2, (20.0, 0.0, 30.0), (120.0, 0.0, 30.0)),
            model_line(3, (0.0, 0.0, 0.0), (0.0, 0.0, 50.0)),
            model_circle(4, (10.0, 20.0, 3.0), (0.0, 1.0, 0.0), 5.0),
        ],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let x_copy = copy_line_at_y(&app, "VIEW_FRONT", 10.0);
    let z_copy = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Line { start, end }
                if (start.x - end.x).abs() <= 1e-9 && (start.y - end.y).abs() > 1.0
        )
    });
    let circle_copy = copy_id(&app, "VIEW_FRONT", |entity| {
        matches!(&entity.geometry, SemanticGeometry::Circle { .. })
    });
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[x_copy, circle_copy]);
    expect_code(
        center_line(&mut app, &mut session, CommandPayload::None),
        "centerline.unsupported",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
    // Two perpendicular copies form `normalize(u1 + u2)` through their
    // projected intersection instead of being refused: copy space (0,10) with
    // copies (0,10)→(100,10) and (0,0)→(0,50), bis 45°, endpoints (-5,5)→(50,60).
    let layout = match session.active_space {
        SpaceId::Paper(layout) => layout,
        other => panic!("active space must be a paper sheet: {other:?}"),
    };
    let transform = supported_viewport(&app, &session, 1);
    select(&mut session, &[x_copy, z_copy]);
    let outcome = center_line(&mut app, &mut session, CommandPayload::None)
        .expect("non-parallel copy centerline");
    assert_eq!(outcome.objects.len(), 1);
    assert_eq!(outcome.diagnostics[0].code, "centerline.applied");
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, layout);
    let raw_start = transform.model_to_paper(p3(-5.0, 5.0, 0.0));
    let raw_end = transform.model_to_paper(p3(50.0, 60.0, 0.0));
    assert_line(
        &entities,
        p3(raw_start.x, raw_start.y, 0.0),
        p3(raw_end.x, raw_end.y, 0.0),
    );
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(entity_count(&app), count + 1);
    undo(&mut app, &mut session);
    assert_eq!(entity_count(&app), count);
    // Two copy LINEs on a manual `VIEW_CUSTOM` layer whose viewport does not
    // display it (`MAKEDRAWING` freezes pre-existing copy layers).
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true), (LayerId(1), "VIEW_CUSTOM", true)],
        vec![
            model_line(1, (0.0, 0.0, 0.0), (100.0, 0.0, 0.0)),
            copy_line_on(2, LayerId(1), (0.0, 10.0, 0.0), (100.0, 10.0, 0.0)),
            copy_line_on(3, LayerId(1), (0.0, 30.0, 0.0), (100.0, 30.0, 0.0)),
        ],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[2, 3]);
    expect_code(
        center_line(&mut app, &mut session, CommandPayload::None),
        "centerline.paper_space",
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(entity_count(&app), count);
}
#[test]
fn standard_right_copy_circle_uses_the_right_viewport_for_centermark() {
    // A circle in the YZ plane (normal +X): the `VIEW_RIGHT` copy is a CIRCLE
    // displayed by the third viewport; the top/front copies collapse to lines.
    let (mut app, mut session) = app_with(
        &[(LayerId(0), "0", true)],
        vec![model_circle(1, (10.0, 20.0, 30.0), (1.0, 0.0, 0.0), 4.0)],
    );
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "STANDARD");
    let right_copy = copy_id(&app, "VIEW_RIGHT", |entity| {
        matches!(
            &entity.geometry,
            SemanticGeometry::Circle { radius, .. } if (radius - 4.0).abs() <= 1e-6
        )
    });
    let copy = copy_entity(&app, right_copy);
    let (center, radius) = match &copy.geometry {
        SemanticGeometry::Circle { center, radius, .. } => (*center, *radius),
        other => panic!("the YZ circle must project to a RIGHT circle copy: {other:?}"),
    };
    let layout = layout_of(&session);
    let transform = supported_viewport(&app, &session, 2);
    let (_, h_start, h_end, v_start, v_end) = expected_mark(&transform, center, radius);
    let before_revision = revision(&app);
    let count = entity_count(&app);
    select(&mut session, &[right_copy]);
    let outcome = center_mark(&mut app, &mut session, CommandPayload::None).expect("centermark");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(entity_count(&app), count + 2);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    let entities = created(&app, &outcome);
    assert_paper_created(&entities, layout);
    assert_line(&entities, h_start, h_end);
    assert_line(&entities, v_start, v_end);
}
