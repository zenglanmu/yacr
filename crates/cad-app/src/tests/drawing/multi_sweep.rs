
#[test]
fn a_multi_sweep_base_replays_without_a_modeler_until_a_downstream_operation_needs_one() {
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    session.feature_history.push(cut_row(1, body));
    // No modeler is injected: the analytic multi-segment sweep base replays,
    // and only the released downstream cut fails.
    toggle(&mut app, &mut session, true, 1).expect("the downstream cut suppresses");
    assert!(session.feature_history[1].suppressed);
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "the multi-segment base replays analytically without a modeler"
    );
    let before = revision(&app);
    let error = toggle(&mut app, &mut session, false, 1)
        .expect_err("releasing the cut needs the solid modeler");
    let text = refusal_text(error);
    assert!(
        text.contains("unsupported-runtime: solid-modeler"),
        "{text}"
    );
    assert_eq!(revision(&app), before, "a missing modeler changes nothing");
    assert!(
        session.feature_history[1].suppressed,
        "the failed release keeps the cut suppressed"
    );
}

#[test]
fn deleting_a_sweep_base_or_a_downstream_cut_rebuilds_from_the_recorded_inputs() {
    let (mut app, mut session, body, base_brep) = sweep_base(45.0, 1.0, true, false);
    session.feature_history.push(cut_row(1, body));

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect("the downstream cut deletes");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert_eq!(session.feature_history.len(), 1, "the cut row is gone");
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "deleting the cut leaves the direct sweep geometry"
    );

    let before_revision = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 0 }),
    )
    .expect("the sweep base deletes");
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
    assert_eq!(revision(&app).0, before_revision.0 + 1);
}

#[test]
fn reordering_downstream_rows_on_a_sweep_chain_replays_the_chain() {
    // A single straight sweep is an axis-aligned box, so the downstream SHELL
    // row can replay on top of it exactly like the Loft chain fixture.
    let (mut app, mut session, body, _base_brep) = sweep_base(0.0, 0.0, false, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));
    session.feature_history.push(shell_row(2, body));

    let error = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 0,
            new_order: 1,
        }),
    )
    .expect_err("the sweep base is the chain anchor");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.reorder_base:"), "{text}");
    assert!(
        text.contains("base extrude, revolve, loft or sweep row"),
        "{text}"
    );
    assert!(calls.lock().unwrap().is_empty());

    let before = revision(&app);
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
    assert_eq!(revision(&app).0, before.0 + 1);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls,
        vec![
            RebuildCall::Extrude {
                curves: 4,
                distance: 5.0,
            },
            RebuildCall::Primitive,
            RebuildCall::Subtract,
            RebuildCall::Extrude {
                curves: 4,
                distance: 2.0,
            },
            RebuildCall::Subtract,
        ],
        "sweep base + shell replay + cut replay, in the swapped order: {calls:?}"
    );
}

#[test]
fn rollback_and_rollforward_replay_the_sweep_base_chain() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 1.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));

    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("roll back to the sweep base");
    assert_eq!(
        session.feature_rollback,
        vec![crate::FeatureRollbackMark {
            target: body,
            order: 0
        }]
    );
    assert!(
        calls.lock().unwrap().is_empty(),
        "only the analytic sweep base ran"
    );
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "rollback to the sweep base restores the direct sweep geometry"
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
        "rollforward replays the sweep base + downstream cut: {calls:?}"
    );
}

#[test]
fn feature_edit_refuses_a_sweep_row_with_zero_writes() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 1.0, true, false);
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
    .expect_err("a sweep has no editable distance or angle");
    let text = refusal_text(error);
    assert!(text.starts_with("feature.edit_unsupported:"), "{text}");
    assert!(
        text.contains("sweep has no editable distance or angle"),
        "{text}"
    );
    assert_eq!(
        revision(&app),
        before,
        "FEATUREEDIT on sweep writes nothing"
    );
    assert_eq!(undo_depth(&app), undo, "no undo entry is created");
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(session.feature_history.len(), 2);
    assert_eq!(
        session.feature_history[0].operation,
        FeatureOperation::Sweep
    );
    assert_eq!(session.feature_history[0].sweep_twist, Some(90.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(1.0));
    assert_eq!(exact_brep(&app, body), base_brep);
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
fn a_legacy_sweep_row_missing_twist_settings_refuses_rebuild_with_zero_writes() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 1.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));

    // Missing sweep_twist: suppressing the downstream cut refuses.
    session.feature_history[0].sweep_twist = None;
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "feature.sweep_settings_missing:",
    );

    // Missing sweep_twist_law: deleting the downstream cut refuses the same way.
    session.feature_history[0].sweep_twist = Some(90.0);
    session.feature_history[0].sweep_twist_law = None;
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect_err("deleting the cut replays the legacy sweep base");
    let text = refusal_text(error);
    assert!(
        text.starts_with("feature.sweep_settings_missing:"),
        "{text}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(session.feature_history.len(), 2);
    assert!(calls.lock().unwrap().is_empty());

    // Both missing: rolling back to the base refuses and leaves no marker.
    session.feature_history[0].sweep_twist = None;
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect_err("rolling back to the legacy sweep base refuses");
    let text = refusal_text(error);
    assert!(
        text.starts_with("feature.sweep_settings_missing:"),
        "{text}"
    );
    assert_eq!(revision(&app), before);
    assert!(session.feature_rollback.is_empty());
    assert!(calls.lock().unwrap().is_empty());
}

#[test]
fn invalid_sweep_twist_values_refuse_rebuild_with_zero_writes() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 1.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));

    // A non-finite twist comes from a hand-built session row (the archive
    // decoder already refuses non-finite numbers) and is refused by name.
    session.feature_history[0].sweep_twist = Some(f64::NAN);
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.twist_range:",
    );

    // An unknown law number is refused by the shared twist-law parser.
    session.feature_history[0].sweep_twist = Some(90.0);
    session.feature_history[0].sweep_twist_law = Some(3.0);
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.twist_law:",
    );
}

#[test]
fn a_sweep_base_with_unrestorable_inputs_refuses_rebuild_with_zero_writes() {
    // Only the open path: no closed profile is left to sweep.
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));
    session.feature_history[0].inputs = vec![EntityId(PATH)];
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.profile_missing:",
    );

    // A face sub-element profile was recorded only as its parent body's id:
    // the history path reads the body entity and refuses it by name instead of
    // rebuilding a different geometry.
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));
    session.feature_history[0].inputs = vec![EntityId(BODY_INPUT), EntityId(PATH)];
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.unsupported_entity:",
    );

    // A recorded input that no longer exists is refused as a changed selection.
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    let calls = with_modeler(&mut app);
    session.feature_history.push(cut_row(1, body));
    session.feature_history[0].inputs = vec![EntityId(PROFILE), EntityId(999_999)];
    assert_suppress_cut_refused(
        &mut app,
        &mut session,
        &calls,
        body,
        &base_brep,
        "sweep.selection_changed:",
    );
}

#[test]
fn a_sweep_base_suppress_keeps_the_display_only_fallback() {
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0, true, false);
    let calls = with_modeler(&mut app);
    let before = revision(&app);

    toggle(&mut app, &mut session, true, 0).expect("the sweep base suppresses display-only");
    assert_eq!(revision(&app).0, before.0 + 1);
    assert!(calls.lock().unwrap().is_empty());
    assert!(session.feature_history[0].suppressed);
    assert!(matches!(
        transparency(&app, body),
        cad_domain::EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "suppressing the base leaves the geometry as-is"
    );
}
