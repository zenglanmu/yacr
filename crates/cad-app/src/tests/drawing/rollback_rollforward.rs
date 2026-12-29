
#[test]
fn rollback_and_rollforward_replay_the_loft_base_chain() {
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));

    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("roll back to the loft base");
    assert_eq!(
        session.feature_rollback,
        vec![crate::FeatureRollbackMark {
            target: body,
            order: 0
        }]
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "only the analytical loft base ran"
    );
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "rollback to the loft base restores the direct loft geometry"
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
        calls,
        vec![
            RebuildCall::Extrude {
                curves: 4,
                distance: 2.0,
            },
            RebuildCall::Subtract,
        ],
        "rollforward replays the loft base + downstream cut: {calls:?}"
    );
}

#[test]
fn feature_edit_refuses_a_loft_row_and_keeps_sweep_unsupported_without_writing() {
    let (mut app, mut session, body, base_brep) = loft_base(false);
    session.feature_history.push(cut_row(1, body));
    let calls = with_modeler(&mut app);
    let before = revision(&app);
    let undo = undo_depth(&app);

    let error = execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 3.0,
            mode: None,
        }),
    )
    .expect_err("a loft has no editable distance or angle");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.edit_unsupported:"), "{text}");
    assert!(text.contains("loft"), "{text}");
    assert_eq!(revision(&app), before, "FEATUREEDIT on loft writes nothing");
    assert_eq!(undo_depth(&app), undo, "no undo entry is created");
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(session.feature_history.len(), 2);
    assert_eq!(session.feature_history[0].operation, FeatureOperation::Loft);
    assert_eq!(session.feature_history[0].loft_closed, Some(false));
    assert_eq!(exact_brep(&app, body), base_brep);

    // A SWEEP row has no editable distance or angle either; the explicit
    // refusal names the sweep and leaves the chain untouched.
    let (mut sweep_app, mut sweep_session) = app_with(vec![exact_target(TARGET_BODY)]);
    let sweep_calls = with_modeler(&mut sweep_app);
    sweep_session.feature_history = vec![crate::FeatureHistoryRow {
        order: 0,
        operation: FeatureOperation::Sweep,
        target: EntityId(TARGET_BODY),
        inputs: Vec::new(),
        value: Some(1.0),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }];
    let sweep_before = revision(&sweep_app);
    let error = execute(
        &mut sweep_app,
        &mut sweep_session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 3.0,
            mode: None,
        }),
    )
    .expect_err("a sweep base stays unsupported");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.edit_unsupported:"), "{text}");
    assert!(text.contains("sweep"), "{text}");
    assert_eq!(revision(&sweep_app), sweep_before);
    assert!(sweep_calls.lock().unwrap().is_empty());
}

fn assert_suppress_cut_refused(
    app: &mut Application,
    session: &mut SessionState,
    calls: &Arc<Mutex<Vec<RebuildCall>>>,
    body: EntityId,
    base_brep: &cad_domain::BrepData,
    expected: &str,
) {
    let before = revision(app);
    let undo = undo_depth(app);
    let error = toggle(app, session, true, 1).expect_err(expected);
    let text = refusal_text(error);
    assert!(text.starts_with(expected), "{text}");
    assert_eq!(revision(app), before, "{expected}: zero writes");
    assert_eq!(undo_depth(app), undo, "{expected}: no undo entry");
    assert!(
        calls.lock().unwrap().is_empty(),
        "{expected}: no modeler call"
    );
    assert!(
        !session.feature_history[1].suppressed,
        "{expected}: no flag write"
    );
    assert_eq!(
        exact_brep(app, body),
        base_brep.clone(),
        "{expected}: geometry unchanged"
    );
}

#[test]
fn a_legacy_loft_row_without_loft_closed_refuses_rebuild_with_zero_writes() {
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history[0].loft_closed = None;
    session.feature_history.push(cut_row(1, body));

    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "feature.loft_closed_missing:",
    );

    // Deleting the downstream row and rolling back trigger the same base replay
    // and refuse with the same stable code, still with zero writes.
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect_err("deleting the cut replays the legacy loft base");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.loft_closed_missing:"), "{text}");
    assert_eq!(revision(&app), before);
    assert_eq!(session.feature_history.len(), 2);

    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect_err("rolling back to the legacy loft base refuses");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.loft_closed_missing:"), "{text}");
    assert_eq!(revision(&app), before);
    assert!(session.feature_rollback.is_empty());
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn a_loft_base_with_invalid_profile_inputs_refuses_rebuild_with_zero_writes() {
    // Fewer than two surviving profiles.
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history[0].inputs = vec![EntityId(BASE_A)];
    session.feature_history.push(cut_row(1, body));
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "loft.profile_count:",
    );

    // An input that no longer exists in the drawing.
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history[0].inputs = vec![EntityId(999_999), EntityId(BASE_B)];
    session.feature_history.push(cut_row(1, body));
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "loft.missing:",
    );

    // A closed loft flag with only two sections.
    let (mut app, mut session, body, base_brep) = loft_base(false);
    let calls = with_modeler(&mut app);
    session.feature_history[0].loft_closed = Some(true);
    session.feature_history.push(cut_row(1, body));
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "loft.closed_sections:",
    );
}
