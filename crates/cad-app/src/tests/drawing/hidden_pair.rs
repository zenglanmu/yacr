
#[test]
fn hidden_pair_and_other_double_layer_states_keep_the_old_refusals() {
    // Pair + a user third unfrozen copy layer.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_FRONT", true),
            (LayerId(3), "VIEW_EXTRA", true),
        ],
        vec![rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0)])],
        vec![
            model_line_entity(50, (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
            copy_line_entity(62, LayerId(3), (0.0, 20.0), (10.0, 20.0)),
        ],
    );
    select(&mut session, &[60]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "not visible in the active view",
        "DRAWSMARTDIM pair + third unfrozen layer",
    );
    select(&mut session, &[60, 61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterLine),
        center_line_payload(),
        "centerline.paper_space",
        "paper-space LINE selections",
        "CENTERLINE pair + third unfrozen layer",
    );

    // Mismatched pair names.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_RIGHT", true),
        ],
        vec![rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0)])],
        vec![
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
        ],
    );
    select(&mut session, &[60]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "not visible in the active view",
        "DRAWSMARTDIM mismatched pair",
    );
    select(&mut session, &[60, 61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterLine),
        center_line_payload(),
        "centerline.paper_space",
        "paper-space LINE selections",
        "CENTERLINE mismatched pair",
    );

    // A layer-table-hidden hidden layer: the selected hidden copy is refused;
    // the visible layer of the pair still maps and writes its dimension.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_FRONT", false),
        ],
        vec![rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0)])],
        vec![
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
        ],
    );
    select(&mut session, &[61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "not visible in the active view",
        "DRAWSMARTDIM layer-off hidden pair member",
    );
    select(&mut session, &[60, 61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterLine),
        center_line_payload(),
        "centerline.paper_space",
        "paper-space LINE selections",
        "CENTERLINE layer-off hidden pair member",
    );
    select(&mut session, &[60]);
    let before_count = entity_count(&app);
    let outcome = run(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
    )
    .expect("DRAWSMARTDIM visible layer of a pair with its hidden layer off");
    assert_eq!(outcome.objects.len(), 4);
    assert_eq!(entity_count(&app), before_count + 4);
    run(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");

    // Frozen hidden pair member: selecting it is unmapped; the visible member
    // keeps the historical single-layer behavior.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_FRONT", true),
        ],
        vec![rect_viewport(
            ((0.0, 0.0), (100.0, 50.0)),
            &[LayerId(0), LayerId(2)],
        )],
        vec![
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
        ],
    );
    select(&mut session, &[61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "not visible in the active view",
        "DRAWSMARTDIM frozen hidden pair member",
    );
}

#[test]
fn cross_view_plain_view_and_mixed_model_copy_selections_are_refused() {
    // A HIDDEN pair viewport plus a plain VIEW_RIGHT viewport.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_HIDDEN_FRONT", true),
            (LayerId(3), "VIEW_RIGHT", true),
        ],
        vec![
            rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0), LayerId(3)]),
            rect_viewport(
                ((0.0, 60.0), (100.0, 110.0)),
                &[LayerId(0), LayerId(1), LayerId(2)],
            ),
        ],
        vec![
            model_line_entity(50, (0.0, 30.0), (10.0, 30.0)),
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
            copy_line_entity(62, LayerId(3), (0.0, 20.0), (10.0, 20.0)),
        ],
    );
    // Two copies from different views (pair member + plain view).
    select(&mut session, &[60, 62]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "copies from different views",
        "DRAWSMARTDIM hidden pair vs plain view",
    );
    // Model + copy mixed.
    for ids in [[50u128, 60], [60, 50]] {
        select(&mut session, &ids);
        assert_refused(
            &mut app,
            &mut session,
            CommandId::DrawSmartDim,
            CommandPayload::None,
            "drawsmartdim.not_in_view",
            "mixed model and copy geometry",
            "DRAWSMARTDIM model + hidden pair copy",
        );
    }
    // CENTERMARK / CENTERLINE refusals keep the paper-space gate.
    for ids in [[50u128, 60], [60, 62]] {
        select(&mut session, &ids);
        assert_refused(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::CenterMark),
            center_mark_payload(None, None),
            "centermark.paper_space",
            "paper-space CIRCLE/ARC selections",
            "CENTERMARK cross-view/model mix",
        );
        assert_refused(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::CenterLine),
            center_line_payload(),
            "centerline.paper_space",
            "paper-space LINE selections",
            "CENTERLINE cross-view/model mix",
        );
    }

    // Two ordinary single-layer views (VIEW_FRONT + VIEW_RIGHT) stay refused
    // exactly as before the hidden-pair rule.
    let (mut app, mut session) = sheet_with(
        &[
            (LayerId(0), "0", true),
            (LayerId(1), "VIEW_FRONT", true),
            (LayerId(2), "VIEW_RIGHT", true),
        ],
        vec![
            rect_viewport(((0.0, 0.0), (100.0, 50.0)), &[LayerId(0), LayerId(2)]),
            rect_viewport(((0.0, 60.0), (100.0, 110.0)), &[LayerId(0), LayerId(1)]),
        ],
        vec![
            copy_line_entity(60, LayerId(1), (0.0, 0.0), (10.0, 0.0)),
            copy_line_entity(61, LayerId(2), (0.0, 10.0), (10.0, 10.0)),
        ],
    );
    select(&mut session, &[60, 61]);
    assert_refused(
        &mut app,
        &mut session,
        CommandId::DrawSmartDim,
        CommandPayload::None,
        "drawsmartdim.not_in_view",
        "copies from different views",
        "DRAWSMARTDIM two plain views",
    );
    assert_refused(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::CenterLine),
        center_line_payload(),
        "centerline.paper_space",
        "paper-space LINE selections",
        "CENTERLINE two plain views",
    );
}
