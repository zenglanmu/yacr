
#[test]
fn suppressing_a_downstream_cut_rebuilds_the_revolve_base_and_unsuppressing_replays_it() {
    let (mut app, mut session, calls) = seeded_chain(true);
    let body = EntityId(TARGET_BODY);
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);

    run_toggle(&mut app, &mut session, true, 1).expect("the downstream cut suppresses");
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert!(session.feature_history[1].suppressed);
    assert!(!session.feature_history[0].suppressed);
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));
    {
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            1,
            "suppressing the cut rebuilds the revolve base only: {calls:?}"
        );
        match &calls[0] {
            RebuildCall::Revolve {
                profile,
                origin,
                axis,
                angle,
            } => {
                assert_eq!(profile.len(), 4, "the axis stays out of the profile");
                assert_eq!(*origin, p(0.0, 0.0, 0.0));
                assert_eq!(*axis, p(0.0, 1.0, 0.0));
                assert!((*angle - std::f64::consts::TAU).abs() < 1e-12, "{angle}");
            }
            other => panic!("expected the revolve base, got {other:?}"),
        }
    }

    run_toggle(&mut app, &mut session, false, 1).expect("the cut unsuppresses");
    assert!(!session.feature_history[1].suppressed);
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::ByLayer
    ));
    {
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            4,
            "unsuppressing replays revolve + cutter + subtract: {calls:?}"
        );
        assert!(
            matches!(&calls[1], RebuildCall::Revolve { .. }),
            "{calls:?}"
        );
        assert!(
            matches!(
                &calls[2],
                RebuildCall::Extrude { curves: 4, distance, .. } if (*distance - 2.0).abs() < 1e-9
            ),
            "{calls:?}"
        );
        assert_eq!(calls[3], RebuildCall::Subtract);
    }
}

#[test]
fn editing_the_revolve_base_keeps_the_downstream_cut() {
    let (mut app, mut session, calls) = seeded_chain(true);
    run_edit(&mut app, &mut session, 0, 90.0).expect("the revolve base edits");
    assert_eq!(session.feature_history[0].value, Some(90.0));
    assert_eq!(
        session.feature_history[1].value,
        Some(2.0),
        "the blind cut depth is preserved"
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        3,
        "revolve base + cutter extrude + subtract: {calls:?}"
    );
    assert!(
        matches!(&calls[0], RebuildCall::Revolve { angle, .. } if (*angle - std::f64::consts::FRAC_PI_2).abs() < 1e-12),
        "{calls:?}"
    );
    assert!(matches!(
        &calls[1],
        RebuildCall::Extrude { curves: 4, distance, .. } if (*distance - 2.0).abs() < 1e-9
    ));
    assert_eq!(calls[2], RebuildCall::Subtract);
}

#[test]
fn suppressing_the_revolve_base_is_display_only_and_releasing_it_replays_the_chain() {
    let (mut app, mut session, calls) = seeded_chain(true);
    let body = EntityId(TARGET_BODY);
    let before_geometry = body_geometry(&app, body);

    run_toggle(&mut app, &mut session, true, 0).expect("the base row suppresses");
    assert!(session.feature_history[0].suppressed);
    assert!(
        calls.lock().unwrap().is_empty(),
        "suppressing the base row is display-only"
    );
    assert_eq!(
        body_geometry(&app, body),
        before_geometry,
        "the stored body is not rebuilt"
    );
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));

    run_toggle(&mut app, &mut session, false, 0).expect("the base row unsuppresses");
    assert!(!session.feature_history[0].suppressed);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        3,
        "releasing the base with a downstream row replays the full chain: {calls:?}"
    );
    assert!(
        matches!(&calls[0], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
    assert!(
        matches!(&calls[1], RebuildCall::Extrude { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[2], RebuildCall::Subtract);
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::ByLayer
    ));
}

#[test]
fn suppressing_a_downstream_shell_rebuilds_the_revolve_base() {
    let (mut app, mut session) = app_with(app_entities(), &[AXIS]);
    let calls = with_modeler(&mut app);
    session.feature_history = vec![
        row(
            0,
            FeatureOperation::Revolve,
            profile_inputs(true),
            Some(360.0),
        ),
        shell_row(1, Some("-Y")),
    ];
    run_toggle(&mut app, &mut session, true, 1).expect("the shell suppresses");
    {
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            1,
            "the suppressed shell rebuilds the revolve base only: {calls:?}"
        );
        assert!(
            matches!(&calls[0], RebuildCall::Revolve { .. }),
            "{calls:?}"
        );
    }
    run_toggle(&mut app, &mut session, false, 1).expect("the shell unsuppresses");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        4,
        "revolve base + cavity primitive + subtract: {calls:?}"
    );
    assert!(
        matches!(&calls[1], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[2], RebuildCall::Primitive);
    assert_eq!(calls[3], RebuildCall::Subtract);
}

#[test]
fn deleting_a_revolve_base_row_removes_the_body_and_deleting_a_cut_rebuilds_the_chain() {
    let (mut app, mut session, calls) = seeded_chain(true);
    let body = EntityId(TARGET_BODY);
    let before_revision = revision(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 0 }),
    )
    .expect("the revolve base deletes");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(body)
            .is_none(),
        "the body is deleted"
    );
    assert!(
        session.feature_history.is_empty(),
        "every row for it is gone"
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert!(
        calls.lock().unwrap().is_empty(),
        "deleting the base needs no rebuild"
    );

    let (mut app, mut session, calls) = seeded_chain(true);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect("the downstream cut deletes");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_eq!(session.feature_history.len(), 1, "the cut row is gone");
    assert_eq!(session.feature_history[0].order, 0);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 1, "only the revolve base reran: {calls:?}");
    assert!(
        matches!(&calls[0], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
}

#[test]
fn reordering_downstream_rows_on_a_revolve_chain_replays_the_chain() {
    let (mut app, mut session) = app_with(app_entities(), &[AXIS]);
    let calls = with_modeler(&mut app);
    session.feature_history = vec![
        row(
            0,
            FeatureOperation::Revolve,
            profile_inputs(true),
            Some(360.0),
        ),
        row(
            1,
            FeatureOperation::BooleanSubtract,
            profile_inputs(false),
            Some(2.0),
        ),
        shell_row(2, None),
    ];
    let base = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 0,
            new_order: 1,
        }),
    )
    .expect_err("the revolve base is the chain anchor");
    let text = refusal_text(base);
    assert!(text.starts_with("feature.reorder_base:"), "{text}");
    assert!(
        text.contains("base extrude, revolve, loft or sweep row"),
        "{text}"
    );
    assert!(calls.lock().unwrap().is_empty());

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 1,
            new_order: 2,
        }),
    )
    .expect("the two downstream rows swap");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.reordered"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(session.feature_history[1].order, 2);
    assert_eq!(session.feature_history[2].order, 1);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        5,
        "revolve + shell cavity/subtract + cutter/subtract: {calls:?}"
    );
    assert!(
        matches!(&calls[0], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[1], RebuildCall::Primitive);
    assert_eq!(calls[2], RebuildCall::Subtract);
    assert!(
        matches!(&calls[3], RebuildCall::Extrude { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[4], RebuildCall::Subtract);
}

#[test]
fn rollback_and_rollforward_replay_the_revolve_base_chain() {
    let (mut app, mut session, calls) = seeded_chain(true);
    let body = EntityId(TARGET_BODY);

    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("roll back to the revolve base");
    assert_eq!(
        session.feature_rollback,
        vec![crate::FeatureRollbackMark {
            target: body,
            order: 0
        }]
    );
    let first = calls.lock().unwrap().clone();
    assert_eq!(first.len(), 1, "only the revolve base ran: {first:?}");
    assert!(
        matches!(&first[0], RebuildCall::Revolve { .. }),
        "{first:?}"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect("roll forward");
    assert!(session.feature_rollback.is_empty());
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        4,
        "revolve base + cutter extrude + subtract: {calls:?}"
    );
    assert!(
        matches!(&calls[1], RebuildCall::Revolve { .. }),
        "{calls:?}"
    );
    assert!(
        matches!(&calls[2], RebuildCall::Extrude { .. }),
        "{calls:?}"
    );
    assert_eq!(calls[3], RebuildCall::Subtract);
}

#[test]
fn rollback_refuses_a_marker_before_a_revolve_base() {
    let mut entities = app_entities();
    entities.push(exact_target(TARGET_BODY + 1));
    let (mut app, mut session) = app_with(entities, &[AXIS]);
    let calls = with_modeler(&mut app);
    // Target B (TARGET_BODY) has an extrude base at order 0; target A
    // (TARGET_BODY + 1) revolves at order 5. Marker 3 sits between them.
    let mut rows = vec![
        row(
            0,
            FeatureOperation::Extrude,
            profile_inputs(false),
            Some(5.0),
        ),
        row(
            3,
            FeatureOperation::BooleanSubtract,
            profile_inputs(false),
            Some(2.0),
        ),
        row(
            5,
            FeatureOperation::Revolve,
            profile_inputs(true),
            Some(360.0),
        ),
        row(
            6,
            FeatureOperation::BooleanSubtract,
            profile_inputs(false),
            Some(2.0),
        ),
    ];
    rows[2].target = EntityId(TARGET_BODY + 1);
    rows[3].target = EntityId(TARGET_BODY + 1);
    session.feature_history = rows;
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(3),
    )
    .expect_err("target A's revolve base starts at order 5");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.rollback_before_base:"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(calls.lock().unwrap().is_empty());
}
