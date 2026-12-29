
#[test]
fn rollback_and_rollforward_rebuild_the_recorded_side_opening() {
    let (mut app, mut session, modeler, _) = base_with_side_shell(0, true);
    execute(
        &mut app,
        &mut session,
        CommandId::Rollback,
        CommandPayload::Rollback(0),
    )
    .expect("ROLLBACK");
    assert_eq!(
        session.feature_history[1].operation,
        FeatureOperation::Shell
    );
    assert_eq!(session.feature_history[1].opening.as_deref(), Some("+X"));
    assert_eq!(
        modeler.primitives.lock().expect("primitive log").len(),
        1,
        "the rolled-back shell is not evaluated"
    );
    assert_eq!(*modeler.extrudes.lock().expect("extrude log"), 2);

    execute(
        &mut app,
        &mut session,
        CommandId::RollForward,
        CommandPayload::None,
    )
    .expect("ROLLFORWARD");
    assert_eq!(session.feature_history[1].opening.as_deref(), Some("+X"));
    assert_eq!(
        modeler.primitives.lock().expect("primitive log").len(),
        2,
        "rolling forward replays the cavity"
    );
    assert_cavity(&modeler, "+X", DEFAULT_WALL);
}
