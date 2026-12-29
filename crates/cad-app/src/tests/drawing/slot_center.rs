
#[test]
fn slot_center_and_arm_options_follow_the_slot_radius() {
    let (mut app, mut session) = application_with_document();
    let made = run_slot(
        &mut app,
        &mut session,
        p3(0.0, 0.0, 0.0),
        p3(10.0, 4.0, 0.0),
        4.0,
    )
    .expect("SLOT");
    let ids: Vec<u128> = made.objects.iter().map(|object| object.0).collect();

    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Center, None),
    )
    .expect("slot center");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(5.0, 2.0, 0.0), 0.2);

    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(
            crate::SlotCenterMode::Ends,
            Some(crate::CenterArm::Absolute(3.0)),
        ),
    )
    .expect("slot ends absolute arm");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length 3 drawing units"
    );
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(0.0, 0.0, 0.0), 3.0);
    assert_cross(&geometries, p3(10.0, 4.0, 0.0), 3.0);

    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(
            crate::SlotCenterMode::Center,
            Some(crate::CenterArm::Factor(0.25)),
        ),
    )
    .expect("slot center factor arm");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length is 0.25 x the source radius"
    );
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(5.0, 2.0, 0.0), 0.5);

    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = model_count(&app);
    for arm in [
        crate::CenterArm::Absolute(0.0),
        crate::CenterArm::Absolute(f64::NAN),
        crate::CenterArm::Factor(-0.5),
        crate::CenterArm::Factor(f64::INFINITY),
    ] {
        select(&mut session, &ids);
        let error = run_mark(
            &mut app,
            &mut session,
            slot_payload(crate::SlotCenterMode::Ends, Some(arm)),
        )
        .expect_err("bad slot arm");
        assert!(
            error.to_string().contains("centermark.invalid_arm"),
            "{error}"
        );
        assert_eq!(revision(&app), before_revision);
        assert_eq!(undo_depth(&app), before_depth);
        assert_eq!(model_count(&app), before_count);
    }
}

#[test]
fn slot_marks_on_a_sheet_write_paper_lines_with_layer_zero_order_805_and_z_zero() {
    let paper = slot_entities(
        p3(10.0, 20.0, 5.0),
        p3(30.0, 20.0, 5.0),
        4.0,
        SpaceId::Paper(LayoutId(1)),
        LayerId(0),
        1,
    );
    let ids: Vec<u128> = paper.iter().map(|entity| entity.id.0).collect();
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], Some(LayoutId(1)), paper);
    let layout = LayoutId(1);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);

    select(&mut session, &[ids[3], ids[0], ids[2], ids[1]]);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect("slot ends paper");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_depth + 1);
    assert_eq!(entity_count(&app), before_count + 4);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    assert_paper_line_rows(&app, &outcome, layout);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(10.0, 20.0, 0.0), 0.2);
    assert_cross(&geometries, p3(30.0, 20.0, 0.0), 0.2);

    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(
            crate::SlotCenterMode::Center,
            Some(crate::CenterArm::Factor(0.25)),
        ),
    )
    .expect("slot center paper");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length is 0.25 x the source radius"
    );
    assert_paper_line_rows(&app, &outcome, layout);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(20.0, 20.0, 0.0), 0.5);
    assert_eq!(revision(&app), Revision(before_revision.0 + 2));
    assert_eq!(undo_depth(&app), before_depth + 2);
    assert_eq!(entity_count(&app), before_count + 6);
    undo(&mut app, &mut session);
    assert_eq!(entity_count(&app), before_count + 4);
    undo(&mut app, &mut session);
    assert_eq!(entity_count(&app), before_count);
    assert_eq!(undo_depth(&app), before_depth);
}

#[test]
fn slot_marks_on_projected_copy_geometry_write_paper_and_leave_copies_untouched() {
    let model = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Model,
        LayerId(0),
        10,
    );
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, model);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "BOTTOM");
    let layer = layer_id(&app, "VIEW_BOTTOM");
    let copies = copy_entities(&app, layer);
    assert_eq!(copies.len(), 4);
    let ids: Vec<u128> = copies.iter().map(|entity| entity.id.0).collect();
    let layout = layout_of(&session);
    let transform = supported_viewport(&app, &session, 1);
    let mut expected_centers = Vec::new();
    let mut expected_radius = 0.0;
    for copy in &copies {
        if let SemanticGeometry::Arc { center, radius, .. } = &copy.geometry {
            let raw_center = transform.model_to_paper(*center);
            let paper_center = p3(raw_center.x, raw_center.y, 0.0);
            let edge = transform.model_to_paper(p3(center.x + *radius, center.y, center.z));
            let paper_radius = (edge.x - paper_center.x).hypot(edge.y - paper_center.y);
            expected_centers.push(paper_center);
            expected_radius = paper_radius;
        }
    }
    assert_eq!(expected_centers.len(), 2);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);

    select(&mut session, &[ids[3], ids[1], ids[0], ids[2]]);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect("copy slot ends");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(undo_depth(&app), before_depth + 1);
    assert_eq!(entity_count(&app), before_count + 4);
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    assert_paper_line_rows(&app, &outcome, layout);
    let geometries = created_geometries(&app, &outcome);
    let arm = expected_radius * 0.10;
    for center in &expected_centers {
        assert_cross(&geometries, *center, arm);
    }
    for before in &copies {
        let after = drawing(&app)
            .entity(before.id)
            .expect("copy row stays present");
        assert_eq!(after.geometry, before.geometry);
        assert_eq!(after.layer, before.layer);
        assert_eq!(after.space, before.space);
        assert_eq!(after.draw_order, before.draw_order);
    }

    let midpoint = p3(
        (expected_centers[0].x + expected_centers[1].x) * 0.5,
        (expected_centers[0].y + expected_centers[1].y) * 0.5,
        0.0,
    );
    select(&mut session, &ids);
    let outcome = run_mark(
        &mut app,
        &mut session,
        slot_payload(
            crate::SlotCenterMode::Center,
            Some(crate::CenterArm::Factor(0.5)),
        ),
    )
    .expect("copy slot center");
    assert_eq!(outcome.objects.len(), 2);
    assert_eq!(
        outcome.diagnostics[0].message,
        "CENTERMARK: arm length is 0.5 x the source radius"
    );
    assert_paper_line_rows(&app, &outcome, layout);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, midpoint, expected_radius * 0.5);
}

#[test]
fn slot_mode_refuses_front_copy_geometry_without_writing() {
    let model = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Model,
        LayerId(0),
        10,
    );
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, model);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "FRONT");
    let layer = layer_id(&app, "VIEW_FRONT");
    let copies = copy_entities(&app, layer);
    let ids: Vec<u128> = copies.iter().map(|entity| entity.id.0).collect();
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, &ids);
    let error = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Center, None),
    )
    .expect_err("front projection is not a slot");
    assert!(
        error.to_string().contains("centermark.slot_selection"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
}

#[test]
fn slot_mode_refuses_a_hidden_copy_layer_with_the_existing_paper_space_gate() {
    let model = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Model,
        LayerId(0),
        10,
    );
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, model);
    execute(&mut app, &mut session, CommandId::MakeDrawing).expect("MAKEDRAWING");
    drawview(&mut app, &mut session, "BOTTOM");
    let layer = layer_id(&app, "VIEW_BOTTOM");
    let ids: Vec<u128> = copy_entities(&app, layer)
        .iter()
        .map(|entity| entity.id.0)
        .collect();
    execute_payload(
        &mut app,
        &mut session,
        CommandId::SetLayerProperty,
        CommandPayload::DashLayer(DashLayerOps::Off(vec!["VIEW_BOTTOM".into()])),
    )
    .expect("-LAYER OFF VIEW_BOTTOM");
    assert!(!drawing(&app).layer(layer).unwrap().visible);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, &ids);
    let error = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect_err("hidden copy layer");
    assert!(
        error.to_string().contains("centermark.paper_space"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
}

#[test]
fn slot_mode_refuses_every_non_straight_slot_selection_without_writing() {
    let base = || {
        slot_entities(
            p3(0.0, 0.0, 0.0),
            p3(10.0, 0.0, 0.0),
            2.0,
            SpaceId::Model,
            LayerId(0),
            1,
        )
    };

    let entities = base();
    let text = assert_slot_selection_refusal(entities, &[1, 2, 3]);
    assert!(text.contains("has 3 entities"), "{text}");

    let four_lines = vec![
        line_entity(1, p3(0.0, 0.0, 0.0), p3(10.0, 0.0, 0.0), SpaceId::Model),
        line_entity(2, p3(0.0, 2.0, 0.0), p3(10.0, 2.0, 0.0), SpaceId::Model),
        line_entity(3, p3(0.0, 0.0, 0.0), p3(0.0, 2.0, 0.0), SpaceId::Model),
        line_entity(4, p3(10.0, 0.0, 0.0), p3(10.0, 2.0, 0.0), SpaceId::Model),
    ];
    assert_slot_selection_refusal(four_lines, &[1, 2, 3, 4]);

    let four_circles: Vec<DbEntity> = (0u128..4)
        .map(|index| {
            circle_entity(
                index + 1,
                p3(index as f64 * 10.0, 0.0, 0.0),
                1.0,
                SpaceId::Model,
            )
        })
        .collect();
    assert_slot_selection_refusal(four_circles, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Arc { radius, .. } = &mut entities[3].geometry {
        *radius = 1.5;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Arc { sweep, .. } = &mut entities[2].geometry {
        *sweep = std::f64::consts::FRAC_PI_2;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Arc { normal, .. } = &mut entities[2].geometry {
        *normal = p3(1.0, 0.0, 0.0);
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Line { end, .. } = &mut entities[1].geometry {
        end.y += 1.0;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Line { end, .. } = &mut entities[0].geometry {
        end.x = 5.0;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    let start_center = match &entities[2].geometry {
        SemanticGeometry::Arc { center, .. } => *center,
        _ => unreachable!("the fixture arc"),
    };
    if let SemanticGeometry::Arc { center, .. } = &mut entities[3].geometry {
        *center = start_center;
    }
    let text = assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);
    assert!(text.contains("coincide"), "{text}");

    let mut entities = base();
    if let SemanticGeometry::Arc { center, .. } = &mut entities[3].geometry {
        center.z = 1.0;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);

    let mut entities = base();
    if let SemanticGeometry::Line { start, end } = &mut entities[0].geometry {
        start.y += 0.5;
        end.y += 0.5;
    }
    assert_slot_selection_refusal(entities, &[1, 2, 3, 4]);
}

#[test]
fn slot_mode_keeps_the_paper_space_gate_for_a_cross_space_selection() {
    let mut entities = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Paper(LayoutId(1)),
        LayerId(0),
        1,
    );
    entities.push(line_entity(
        99,
        p3(0.0, 0.0, 0.0),
        p3(1.0, 0.0, 0.0),
        SpaceId::Model,
    ));
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], Some(LayoutId(1)), entities);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, &[1, 2, 3, 4, 99]);
    let error = run_mark(
        &mut app,
        &mut session,
        slot_payload(crate::SlotCenterMode::Ends, None),
    )
    .expect_err("mixed selection");
    let text = error.to_string();
    assert!(text.contains("centermark.paper_space"), "{text}");
    assert!(text.contains("entity 99 is not on sheet 1"), "{text}");
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
}

#[test]
fn old_centermark_keeps_circle_semantics_and_never_auto_detects_a_slot() {
    let circles = vec![
        circle_entity(1, p3(0.0, 0.0, 0.0), 10.0, SpaceId::Model),
        circle_entity(2, p3(20.0, 0.0, 2.0), 5.0, SpaceId::Model),
    ];
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, circles);
    let before_revision = revision(&app);
    select(&mut session, &[1, 2]);
    let outcome = run_mark(&mut app, &mut session, CommandPayload::None).expect("bare CENTERMARK");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(revision(&app), Revision(before_revision.0 + 1));
    assert_eq!(outcome.diagnostics[0].code, "centermark.applied");
    assert_eq!(outcome.diagnostics[0].message, DEFAULT_CENTERMARK_MESSAGE);
    let geometries = created_geometries(&app, &outcome);
    assert_cross(&geometries, p3(0.0, 0.0, 0.0), 1.0);
    assert_cross(&geometries, p3(20.0, 0.0, 2.0), 0.5);

    let slot_rows = slot_entities(
        p3(0.0, 0.0, 0.0),
        p3(10.0, 0.0, 0.0),
        2.0,
        SpaceId::Model,
        LayerId(0),
        1,
    );
    let (mut app, mut session) = fixture(&[(LayerId(0), "0", true)], None, slot_rows);
    let before_revision = revision(&app);
    let before_depth = undo_depth(&app);
    let before_count = entity_count(&app);
    select(&mut session, &[1, 2, 3, 4]);
    let error = run_mark(&mut app, &mut session, CommandPayload::None)
        .expect_err("old CENTERMARK without SLOT must refuse the slot rows");
    assert!(
        error.to_string().contains("centermark.unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_depth);
    assert_eq!(entity_count(&app), before_count);
}
