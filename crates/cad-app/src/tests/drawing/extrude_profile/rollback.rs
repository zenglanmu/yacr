//! `ROLLBACK` / `ROLLFORWARD`: the applied chain is capped at a marker and
//! rebuilt; clearing the marker rebuilds everything.

use super::*;

fn chain_app() -> (Application, SessionState, Arc<Mutex<Vec<CutCall>>>) {
    let (app, mut session, calls) = cut_app();
    session.feature_history = vec![
        crate::FeatureHistoryRow {
            order: 0,
            operation: cad_db::FeatureOperation::Extrude,
            target: EntityId(TARGET_BODY),
            inputs: [LINE_A, LINE_B, LINE_C, LINE_D]
                .into_iter()
                .map(EntityId)
                .collect(),
            value: Some(5.0),
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        },
        crate::FeatureHistoryRow {
            order: 1,
            operation: cad_db::FeatureOperation::BooleanSubtract,
            target: EntityId(TARGET_BODY),
            inputs: [LINE_A, LINE_B, LINE_C, LINE_D]
                .into_iter()
                .map(EntityId)
                .collect(),
            value: Some(2.0),
            suppressed: false,
            symmetric: false,
            opening: None,
            loft_closed: None,
            sweep_twist: None,
            sweep_twist_law: None,
        },
    ];
    (app, session, calls)
}

#[test]
fn rollback_rebuilds_only_the_base_and_rollforward_restores_the_cut() {
    let (mut app, mut session, calls) = chain_app();
    let before = revision(&app);
    let undo_before = app
        .history
        .get(&DocumentId(1))
        .map(cad_history::History::undo_depth)
        .unwrap_or(0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("rollback");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "feature.rolled_back"));
    assert_eq!(session.feature_rollback.len(), 1);
    assert_eq!(session.feature_rollback[0].order, 0);
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    assert_eq!(
        app.history
            .get(&DocumentId(1))
            .map(cad_history::History::undo_depth)
            .unwrap_or(0),
        undo_before + 1
    );
    let rolled = calls.lock().unwrap().clone();
    assert_eq!(rolled.len(), 1, "only the base extrude ran: {rolled:?}");
    assert!(
        matches!(
            &rolled[0],
            CutCall::Extrude { curves: 4, direction, distance, .. }
                if *direction == p3(0.0, 0.0, 1.0) && *distance == 5.0
        ),
        "{rolled:?}"
    );
    // ROLLFORWARD rebuilds the full chain and clears the marker.
    execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect("rollforward");
    assert!(session.feature_rollback.is_empty());
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        4,
        "rollback base + full-chain base/cutter/subtract: {calls:?}"
    );
    assert_eq!(calls[3], CutCall::Subtract);
}

#[test]
fn rollback_refuses_tail_missing_orders_empty_history_and_unknown_forward() {
    let (mut app, mut session, _) = chain_app();
    let tail = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(1),
    )
    .expect_err("tail");
    assert!(
        format!("{tail}").contains("feature.rollback_tail"),
        "{tail}"
    );
    let missing = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(9),
    )
    .expect_err("missing");
    assert!(
        format!("{missing}").contains("feature.rollback_missing"),
        "{missing}"
    );
    let forward = execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect_err("not rolled");
    assert!(
        format!("{forward}").contains("feature.rollback_not_rolled"),
        "{forward}"
    );

    let (mut app, mut session, _) = chain_app();
    session.feature_history.clear();
    let empty = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect_err("empty");
    assert!(
        format!("{empty}").contains("feature.rollback_empty"),
        "{empty}"
    );
}

#[test]
fn rollback_handles_two_bodies_and_refuses_a_marker_before_a_base() {
    let mut entities = rectangle(0.0);
    entities.push(exact_target(TARGET_BODY));
    entities.push(exact_target(TARGET_BODY + 1));
    let (mut app, mut session) = app_with(entities);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeCutModeler {
        calls: calls.clone(),
    })));
    let row = |order: u32, operation, target: u128| crate::FeatureHistoryRow {
        order,
        operation,
        target: EntityId(target),
        inputs: [LINE_A, LINE_B, LINE_C, LINE_D]
            .into_iter()
            .map(EntityId)
            .collect(),
        value: Some(if order.is_multiple_of(2) { 5.0 } else { 2.0 }),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    };
    session.feature_history = vec![
        row(0, cad_db::FeatureOperation::Extrude, TARGET_BODY),
        row(1, cad_db::FeatureOperation::BooleanSubtract, TARGET_BODY),
        row(2, cad_db::FeatureOperation::Extrude, TARGET_BODY + 1),
        row(
            3,
            cad_db::FeatureOperation::BooleanSubtract,
            TARGET_BODY + 1,
        ),
    ];
    // A marker before the second body's base is refused.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect_err("before base");
    assert!(
        format!("{error}").contains("feature.rollback_before_base"),
        "{error}"
    );
    // Marker 2 rebuilds the second body to its base; the first body is untouched.
    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(2),
    )
    .expect("rollback");
    assert_eq!(session.feature_rollback.len(), 2);
    assert!(session.feature_rollback.iter().all(|mark| mark.order == 2));
    let rolled = calls.lock().unwrap().clone();
    assert_eq!(
        rolled.len(),
        1,
        "only the second base extrude ran: {rolled:?}"
    );
    execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect("rollforward");
    assert!(session.feature_rollback.is_empty());
    let full = calls.lock().unwrap().clone();
    assert_eq!(
        full.len(),
        4,
        "rollback base + full-chain base/cutter/subtract"
    );
    assert_eq!(full[3], CutCall::Subtract);
}
