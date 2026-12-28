//! `FEATUREEDIT`: parametric rebuild of one applied EXTRUDE.

use super::*;

#[test]
fn feature_edit_reruns_the_extrude_and_updates_the_history_row() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    let calls = with_modeler(&mut app);
    set_distance(&mut session, 5.0);
    let (id, payload) = command_with_refs(refs());
    let outcome = execute(&mut app, &mut session, id, payload).expect("initial extrude");
    let body = EntityId(outcome.objects[0].0);
    assert_eq!(session.feature_history.len(), 1);
    assert_eq!(session.feature_history[0].value, Some(5.0));
    let before_revision = revision(&app);
    let undo_before = app.history[&DocumentId(1)].undo_depth();

    let edited = execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 9.0,
            mode: None,
        }),
    )
    .expect("the extrude rebuilds");
    assert_eq!(edited.objects, vec![ObjectId(body.0)]);
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(
        app.history[&DocumentId(1)].undo_depth(),
        undo_before + 1,
        "one undo step"
    );
    assert_eq!(session.feature_history[0].value, Some(9.0));
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 2, "the kernel ran again");
    assert!((calls[1].distance - 9.0).abs() < 1e-9);
    assert!((calls[1].direction.z - 1.0).abs() < 1e-9);
    assert_eq!(calls[1].curves, 4, "the same four profile rows");
    let stored = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(body)
        .expect("the body still exists");
    assert!(matches!(stored.geometry, SemanticGeometry::Body3d(_)));
}

#[test]
fn feature_edit_refuses_missing_orders_and_non_extrude_rows() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    let _ = with_modeler(&mut app);
    let missing = execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 4,
            value: 3.0,
            mode: None,
        }),
    )
    .expect_err("no such feature");
    assert!(
        format!("{missing}").contains("feature.edit_missing"),
        "{missing}"
    );

    set_distance(&mut session, 5.0);
    let (id, payload) = command_with_refs(refs());
    let outcome = execute(&mut app, &mut session, id, payload).expect("extrude");
    session.feature_history[0].operation = cad_db::FeatureOperation::Fillet;
    let unsupported = execute(
        &mut app,
        &mut session,
        CommandId::FeatureEdit,
        CommandPayload::FeatureEdit(crate::FeatureEditInput {
            order: 0,
            value: 3.0,
            mode: None,
        }),
    )
    .expect_err("fillet has no rebuild evaluator");
    assert!(
        format!("{unsupported}").contains("feature.edit_unsupported"),
        "{unsupported}"
    );
    let _ = outcome;
}
