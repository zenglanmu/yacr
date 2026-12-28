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
            mode: None,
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
fn editing_the_base_extrude_keeps_the_downstream_blind_depth() {
    let (mut app, mut session, calls) = seeded();
    execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 9.0,
            mode: None,
        }),
    )
    .expect("base rebuild");
    assert_eq!(session.feature_history[0].value, Some(9.0));
    assert_eq!(
        session.feature_history[1].value,
        Some(2.0),
        "the blind depth is preserved"
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract");
    let CutCall::Extrude { distance, .. } = calls[0] else {
        panic!("base extrude first");
    };
    assert!((distance - 9.0).abs() < 1e-9, "base {distance}");
    let CutCall::Extrude {
        distance,
        direction,
        ..
    } = calls[1]
    else {
        panic!("cut extrude second");
    };
    assert!(
        (distance - 2.0).abs() < 1e-9,
        "the blind cut keeps its recorded depth, got {distance}"
    );
    assert!(
        (direction.z - 1.0).abs() < 1e-9,
        "the rebuilt target is above the profile: {direction:?}"
    );
    assert_eq!(calls[2], CutCall::Subtract);
}

#[test]
fn editing_the_base_extrude_recomputes_a_through_all_downstream_cut() {
    let (mut app, mut session, calls) = seeded();
    session.feature_history[1].value = None;
    execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 9.0,
            mode: None,
        }),
    )
    .expect("base rebuild");
    assert_eq!(session.feature_history[0].value, Some(9.0));
    assert_eq!(
        session.feature_history[1].value, None,
        "a through-all row keeps no recorded depth"
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 3, "base + cutter + subtract");
    let CutCall::Extrude { distance, .. } = calls[0] else {
        panic!("base extrude first");
    };
    assert!((distance - 9.0).abs() < 1e-9, "base {distance}");
    let CutCall::Extrude {
        distance,
        direction,
        ..
    } = calls[1]
    else {
        panic!("cut extrude second");
    };
    // The fake modeler answers every extrusion with the unit box z in [0, 1];
    // the profile sits at z = 0, so the margin is 1 and the through-all reach
    // is 1 + 1 = 2, recomputed from the rebuilt body.
    assert!(
        (distance - 2.0).abs() < 1e-9,
        "through-all reach {distance}"
    );
    assert!(
        (direction.z - 1.0).abs() < 1e-9,
        "the rebuilt target is above the profile: {direction:?}"
    );
    assert_eq!(calls[2], CutCall::Subtract);
}

#[test]
fn editing_the_base_refuses_an_invalid_recorded_blind_depth() {
    for bad in [-1.0, 0.0, f64::NAN, f64::INFINITY, 1_000_000.1] {
        let (mut app, mut session, calls) = seeded();
        session.feature_history[1].value = Some(bad);
        let before = revision(&app);
        let error = execute(
            &mut app,
            &mut session,
            CommandId::FeatureEdit,
            CommandPayload::FeatureEdit(crate::FeatureEditInput {
                order: 0,
                value: 9.0,
                mode: None,
            }),
        )
        .expect_err("an invalid recorded blind depth is refused");
        let text = refusal_text(error);
        assert!(
            text.starts_with("extrudecut.depth_invalid:"),
            "{bad}: {text}"
        );
        assert_eq!(revision(&app), before, "{bad} must not write");
        assert_eq!(
            session.feature_history[1].value.map(f64::to_bits),
            Some(bad.to_bits()),
            "{bad} keeps the recorded row"
        );
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            1,
            "{bad}: only the base extrusion ran before refusing"
        );
    }
}
