//! `FEATUREEDIT` on an extrude-cut chain: rebuild the base extrude, re-run the
//! downstream cut (recomputing its reach), one revision/one undo step.

use super::*;

fn seeded() -> (Application, SessionState, Arc<Mutex<Vec<CutCall>>>) {
    let (app, mut session, calls) = cut_app();
    session.selection = SelectionSet::from_refs(refs());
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
        },
    ];
    (app, session, calls)
}

#[test]
fn editing_a_cut_rebuilds_the_base_and_updates_the_row() {
    let (mut app, mut session, calls) = seeded();
    let before = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 1,
            value: 4.0,
        }),
    )
    .expect("cut rebuild");
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    assert_eq!(session.feature_history[1].value, Some(4.0));
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base extrude + cutter extrude + subtract");
    assert_eq!(calls[2], CutCall::Subtract);
    let CutCall::Extrude { distance, .. } = calls[1] else {
        panic!("second call is the cutter");
    };
    assert!((distance - 4.0).abs() < 1e-9, "{distance}");
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        revision(&app).0,
        before.0 + 2,
        "undo commits its own revision"
    );
}

#[test]
fn editing_the_base_extrude_recomputes_the_downstream_cut() {
    let (mut app, mut session, calls) = seeded();
    execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 9.0,
        }),
    )
    .expect("base rebuild");
    assert_eq!(session.feature_history[0].value, Some(9.0));
    assert!(
        session.feature_history[1]
            .value
            .is_some_and(|value| value > 0.0),
        "the cut reach is recomputed"
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract");
    let CutCall::Extrude { distance, .. } = calls[0] else {
        panic!("base extrude first");
    };
    assert!((distance - 9.0).abs() < 1e-9, "base {distance}");
    let CutCall::Extrude { distance, .. } = calls[1] else {
        panic!("cut extrude second");
    };
    assert!(distance > 0.0, "recomputed cut reach {distance}");
    assert_eq!(calls[2], CutCall::Subtract);
}
