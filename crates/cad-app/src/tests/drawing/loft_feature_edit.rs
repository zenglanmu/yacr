
#[test]
fn loft_feature_edit_completes_a_legacy_row_and_survives_suppress_rollback() {
    let (mut app, mut session, body, open_base) = loft_base(false);
    session.feature_history[0].loft_closed = None;
    session.feature_history.push(cut_row(1, body));
    let calls = with_modeler(&mut app);

    let closed_brep = {
        feature_edit_mode(
            &mut app,
            &mut session,
            0,
            crate::FeatureEditMode::Loft { closed: true },
        )
        .expect("a legacy loft row is completed and rebuilt");
        assert_eq!(session.feature_history[0].loft_closed, Some(true));
        assert_eq!(*calls.lock().unwrap(), cut_calls());
        let brep = exact_brep(&app, body);
        assert_ne!(brep, open_base);
        brep
    };

    calls.lock().unwrap().clear();
    toggle(&mut app, &mut session, true, 1).expect("suppress cut");
    assert!(
        calls.lock().unwrap().is_empty(),
        "only the analytic loft ran"
    );
    assert_eq!(session.feature_history[0].loft_closed, Some(true));
    assert_eq!(exact_brep(&app, body), closed_brep);

    toggle(&mut app, &mut session, false, 1).expect("unsuppress cut");
    assert_eq!(
        *calls.lock().unwrap(),
        cut_calls(),
        "unsuppress replays the closed loft base + cut"
    );
    assert_eq!(session.feature_history[0].loft_closed, Some(true));

    calls.lock().unwrap().clear();
    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("rollback to the loft base");
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(session.feature_history[0].loft_closed, Some(true));
    assert_eq!(exact_brep(&app, body), closed_brep);

    execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect("roll forward");
    assert_eq!(
        *calls.lock().unwrap(),
        cut_calls(),
        "rollforward replays the closed loft base + cut"
    );
    assert_eq!(session.feature_history[0].loft_closed, Some(true));
    assert_eq!(exact_brep(&app, body), closed_brep);
}

#[test]
fn sweep_feature_edit_sets_twist_and_law_and_changes_the_geometry() {
    let (mut app, mut session, body, base_brep) = sweep_base(0.0, 0.0);
    session.feature_history.push(sweep_cut_row(1, body));
    let calls = with_modeler(&mut app);
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let outcome = feature_edit_mode(
        &mut app,
        &mut session,
        0,
        crate::FeatureEditMode::Sweep {
            twist: 90.0,
            law: 1,
        },
    )
    .expect("SWEEP TWIST/LAW edits the applied sweep");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.edited"
                && diagnostic
                    .message
                    .contains("rebuilt sweep order 0 with twist 90 and law 1")),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), before_undo + 1, "one undo step");
    assert_eq!(session.feature_history[0].sweep_twist, Some(90.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(1.0));
    assert_eq!(
        *calls.lock().unwrap(),
        cut_calls(),
        "the downstream cut replays after the analytic sweep base"
    );
    let law_one_brep = exact_brep(&app, body);
    assert_ne!(
        law_one_brep, base_brep,
        "twisting the sweep changes the rebuilt geometry"
    );

    calls.lock().unwrap().clear();
    feature_edit_mode(
        &mut app,
        &mut session,
        0,
        crate::FeatureEditMode::Sweep {
            twist: 90.0,
            law: 2,
        },
    )
    .expect("eased law");
    assert_eq!(session.feature_history[0].sweep_twist, Some(90.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(2.0));
    let eased_brep = exact_brep(&app, body);
    assert_ne!(
        eased_brep, law_one_brep,
        "the twist law changes the intermediate stations and the geometry"
    );

    calls.lock().unwrap().clear();
    feature_edit_mode(
        &mut app,
        &mut session,
        0,
        crate::FeatureEditMode::Sweep {
            twist: 90.0,
            law: 1,
        },
    )
    .expect("back to per-segment law");
    assert_eq!(
        exact_brep(&app, body),
        law_one_brep,
        "the sweep rebuild is deterministic"
    );

    calls.lock().unwrap().clear();
    feature_edit_mode(
        &mut app,
        &mut session,
        0,
        crate::FeatureEditMode::Sweep { twist: 0.0, law: 0 },
    )
    .expect("untwisted linear sweep");
    assert_eq!(session.feature_history[0].sweep_twist, Some(0.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(0.0));
    assert_eq!(
        exact_brep(&app, body),
        base_brep,
        "returning to 0/0 restores the original sweep geometry"
    );
}

#[test]
fn sweep_feature_edit_completes_legacy_settings_and_survives_suppress_rollback() {
    let (mut app, mut session, body, base_brep) = sweep_base(90.0, 1.0);
    session.feature_history[0].sweep_twist = None;
    session.feature_history[0].sweep_twist_law = None;
    session.feature_history.push(sweep_cut_row(1, body));
    let calls = with_modeler(&mut app);

    feature_edit_mode(
        &mut app,
        &mut session,
        0,
        crate::FeatureEditMode::Sweep {
            twist: 45.0,
            law: 2,
        },
    )
    .expect("a legacy sweep row is completed and rebuilt");
    assert_eq!(session.feature_history[0].sweep_twist, Some(45.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(2.0));
    assert_eq!(*calls.lock().unwrap(), cut_calls());
    let stated_brep = exact_brep(&app, body);
    assert_ne!(
        stated_brep, base_brep,
        "the completed edit changes geometry"
    );

    calls.lock().unwrap().clear();
    toggle(&mut app, &mut session, true, 1).expect("suppress cut");
    assert!(
        calls.lock().unwrap().is_empty(),
        "only the analytic sweep ran"
    );
    assert_eq!(session.feature_history[0].sweep_twist, Some(45.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(2.0));
    assert_eq!(exact_brep(&app, body), stated_brep);

    toggle(&mut app, &mut session, false, 1).expect("unsuppress cut");
    assert_eq!(
        *calls.lock().unwrap(),
        cut_calls(),
        "unsuppress replays the sweep base + cut"
    );
    assert_eq!(session.feature_history[0].sweep_twist, Some(45.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(2.0));

    calls.lock().unwrap().clear();
    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("rollback to the sweep base");
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(session.feature_history[0].sweep_twist, Some(45.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(2.0));
    assert_eq!(exact_brep(&app, body), stated_brep);

    execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect("roll forward");
    assert_eq!(
        *calls.lock().unwrap(),
        cut_calls(),
        "rollforward replays the sweep base + cut"
    );
    assert_eq!(session.feature_history[0].sweep_twist, Some(45.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(2.0));
    assert_eq!(exact_brep(&app, body), stated_brep);

    // A row missing only the law is also completed by the both-keyword edit.
    session.feature_history[0].sweep_twist = Some(30.0);
    session.feature_history[0].sweep_twist_law = None;
    calls.lock().unwrap().clear();
    feature_edit_mode(
        &mut app,
        &mut session,
        0,
        crate::FeatureEditMode::Sweep {
            twist: 30.0,
            law: 0,
        },
    )
    .expect("the law is completed");
    assert_eq!(session.feature_history[0].sweep_twist, Some(30.0));
    assert_eq!(session.feature_history[0].sweep_twist_law, Some(0.0));
}

#[test]
fn feature_edit_modes_refuse_wrong_rows_and_invalid_sweep_values_without_writing() {
    let (mut app, mut session, body, base_brep) = loft_base(false);
    session.feature_history.push(cut_row(1, body));
    let calls = with_modeler(&mut app);
    let history_before = session.feature_history.clone();
    let before_revision = revision(&app);
    let before_undo = undo_depth(&app);

    let assert_loft_refused = |app: &mut Application,
                               session: &mut SessionState,
                               calls: &Arc<Mutex<Vec<RebuildCall>>>,
                               order: u32,
                               mode: crate::FeatureEditMode,
                               needle: &str| {
        let error =
            feature_edit_mode(app, session, order, mode).expect_err("the loft edit is refused");
        let text = refusal_text(error);
        assert!(needle.is_empty() || text.contains(needle), "{text}");
        assert_eq!(revision(app), before_revision, "{needle}: zero writes");
        assert_eq!(undo_depth(app), before_undo, "{needle}: no undo step");
        assert!(
            calls.lock().unwrap().is_empty(),
            "{needle}: no modeler call"
        );
        assert_eq!(
            session.feature_history, history_before,
            "{needle}: row kept"
        );
        assert_eq!(exact_brep(app, body), base_brep, "{needle}: geometry kept");
    };

    // The numeric form keeps the exact historical loft refusal.
    let error = feature_edit_value(&mut app, &mut session, 0, 3.0)
        .expect_err("numeric FEATUREEDIT still refuses a loft row");
    let text = refusal_text(error);
    assert_eq!(
        text,
        "feature.edit_unsupported: loft has no editable distance or angle"
    );
    assert_eq!(revision(&app), before_revision);
    assert_eq!(undo_depth(&app), before_undo);
    assert!(calls.lock().unwrap().is_empty());

    assert_loft_refused(
        &mut app,
        &mut session,
        &calls,
        0,
        crate::FeatureEditMode::Sweep {
            twist: 90.0,
            law: 1,
        },
        "feature.edit_unsupported: SWEEP settings can only edit a sweep base row",
    );
    assert_loft_refused(
        &mut app,
        &mut session,
        &calls,
        1,
        crate::FeatureEditMode::Loft { closed: true },
        "feature.edit_unsupported: LOFT settings can only edit a loft base row",
    );
    assert_loft_refused(
        &mut app,
        &mut session,
        &calls,
        99,
        crate::FeatureEditMode::Loft { closed: true },
        "feature.edit_missing",
    );

    let (mut sweep_app, mut sweep_session, sweep_body, sweep_brep) = sweep_base(90.0, 1.0);
    sweep_session
        .feature_history
        .push(sweep_cut_row(1, sweep_body));
    let sweep_calls = with_modeler(&mut sweep_app);
    let sweep_history_before = sweep_session.feature_history.clone();
    let sweep_revision = revision(&sweep_app);
    let sweep_undo = undo_depth(&sweep_app);

    let assert_sweep_refused = |app: &mut Application,
                                session: &mut SessionState,
                                calls: &Arc<Mutex<Vec<RebuildCall>>>,
                                order: u32,
                                mode: crate::FeatureEditMode,
                                needle: &str| {
        let error =
            feature_edit_mode(app, session, order, mode).expect_err("the sweep edit is refused");
        let text = refusal_text(error);
        assert!(needle.is_empty() || text.contains(needle), "{text}");
        assert_eq!(revision(app), sweep_revision, "{needle}: zero writes");
        assert_eq!(undo_depth(app), sweep_undo, "{needle}: no undo step");
        assert!(
            calls.lock().unwrap().is_empty(),
            "{needle}: no modeler call"
        );
        assert_eq!(
            session.feature_history, sweep_history_before,
            "{needle}: row kept"
        );
        assert_eq!(
            exact_brep(app, sweep_body),
            sweep_brep,
            "{needle}: geometry kept"
        );
    };

    let error = feature_edit_value(&mut sweep_app, &mut sweep_session, 0, 3.0)
        .expect_err("numeric FEATUREEDIT still refuses a sweep row");
    assert_eq!(
        refusal_text(error),
        "feature.edit_unsupported: sweep has no editable distance or angle"
    );
    assert_eq!(revision(&sweep_app), sweep_revision);
    assert_eq!(undo_depth(&sweep_app), sweep_undo);
    assert!(sweep_calls.lock().unwrap().is_empty());

    assert_sweep_refused(
        &mut sweep_app,
        &mut sweep_session,
        &sweep_calls,
        0,
        crate::FeatureEditMode::Loft { closed: true },
        "feature.edit_unsupported: LOFT settings can only edit a loft base row",
    );
    assert_sweep_refused(
        &mut sweep_app,
        &mut sweep_session,
        &sweep_calls,
        1,
        crate::FeatureEditMode::Sweep {
            twist: 45.0,
            law: 2,
        },
        "feature.edit_unsupported: SWEEP settings can only edit a sweep base row",
    );
    assert_sweep_refused(
        &mut sweep_app,
        &mut sweep_session,
        &sweep_calls,
        99,
        crate::FeatureEditMode::Sweep {
            twist: 45.0,
            law: 2,
        },
        "feature.edit_missing",
    );
    for bad_twist in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 3600.1, -3600.1] {
        assert_sweep_refused(
            &mut sweep_app,
            &mut sweep_session,
            &sweep_calls,
            0,
            crate::FeatureEditMode::Sweep {
                twist: bad_twist,
                law: 1,
            },
            "sweep.twist_range:",
        );
    }
    assert_sweep_refused(
        &mut sweep_app,
        &mut sweep_session,
        &sweep_calls,
        0,
        crate::FeatureEditMode::Sweep {
            twist: 45.0,
            law: 3,
        },
        "sweep.twist_law:",
    );
}

#[test]
fn edited_loft_and_sweep_rows_round_trip_through_the_history_table() {
    let (mut app, mut session, body, _) = loft_base(false);
    session.feature_history[0].loft_closed = None;
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let before = crate::feature_history::to_json(&session.feature_history, drawing.as_ref());
    assert!(before[0].get("loft_closed").is_none());
    session.feature_history.push(cut_row(1, body));
    let _calls = with_modeler(&mut app);
    feature_edit_mode(
        &mut app,
        &mut session,
        0,
        crate::FeatureEditMode::Loft { closed: true },
    )
    .expect("loft edit");
    let drawing = app.workspace.documents[&DocumentId(1)].drawing.clone();
    let encoded = crate::feature_history::to_json(&session.feature_history, drawing.as_ref());
    assert_eq!(encoded[0]["operation"], "loft");
    assert_eq!(encoded[0]["loft_closed"], serde_json::json!(true));
    let decoded = crate::feature_history::from_json(&encoded).expect("decode loft history");
    assert_eq!(decoded[0].loft_closed, Some(true));
    assert_eq!(decoded[0].operation, FeatureOperation::Loft);
    let live = crate::feature_history::live_rows(&decoded, drawing.as_ref());
    assert_eq!(live[0].loft_closed, Some(true));

    let (mut sweep_app, mut sweep_session, sweep_body, _) = sweep_base(90.0, 1.0);
    sweep_session.feature_history[0].sweep_twist = None;
    sweep_session.feature_history[0].sweep_twist_law = None;
    let drawing = sweep_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let before = crate::feature_history::to_json(&sweep_session.feature_history, drawing.as_ref());
    assert!(before[0].get("sweep_twist").is_none());
    assert!(before[0].get("sweep_twist_law").is_none());
    sweep_session
        .feature_history
        .push(sweep_cut_row(1, sweep_body));
    let _calls = with_modeler(&mut sweep_app);
    feature_edit_mode(
        &mut sweep_app,
        &mut sweep_session,
        0,
        crate::FeatureEditMode::Sweep {
            twist: 90.0,
            law: 1,
        },
    )
    .expect("sweep edit");
    let drawing = sweep_app.workspace.documents[&DocumentId(1)]
        .drawing
        .clone();
    let encoded = crate::feature_history::to_json(&sweep_session.feature_history, drawing.as_ref());
    assert_eq!(encoded[0]["operation"], "sweep");
    assert_eq!(encoded[0]["sweep_twist"], serde_json::json!(90.0));
    assert_eq!(encoded[0]["sweep_twist_law"], serde_json::json!(1.0));
    let decoded = crate::feature_history::from_json(&encoded).expect("decode sweep history");
    assert_eq!(decoded[0].sweep_twist, Some(90.0));
    assert_eq!(decoded[0].sweep_twist_law, Some(1.0));
    assert_eq!(decoded[0].operation, FeatureOperation::Sweep);
    let live = crate::feature_history::live_rows(&decoded, drawing.as_ref());
    assert_eq!(live[0].sweep_twist, Some(90.0));
    assert_eq!(live[0].sweep_twist_law, Some(1.0));
}
