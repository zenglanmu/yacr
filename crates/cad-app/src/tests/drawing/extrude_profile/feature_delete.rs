//! `FEATUREDELETE`: remove a downstream row by rebuilding, or remove the base
//! row's body and every row for that target.
//!
//! The entity half is one revision / one undo step; the history-row removal is
//! session metadata, so undo restores the geometry but not the rows.

use super::*;

fn row(order: u32, operation: cad_db::FeatureOperation, value: f64) -> crate::FeatureHistoryRow {
    crate::FeatureHistoryRow {
        order,
        operation,
        target: EntityId(TARGET_BODY),
        inputs: [LINE_A, LINE_B, LINE_C, LINE_D]
            .into_iter()
            .map(EntityId)
            .collect(),
        value: Some(value),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    }
}

fn chain() -> (Application, SessionState, Arc<Mutex<Vec<CutCall>>>) {
    let (app, mut session, calls) = cut_app();
    session.selection = SelectionSet::from_refs(refs());
    session.feature_history = vec![
        row(0, cad_db::FeatureOperation::Extrude, 5.0),
        row(1, cad_db::FeatureOperation::BooleanSubtract, 2.0),
    ];
    (app, session, calls)
}

fn body_geometry(app: &Application, id: EntityId) -> SemanticGeometry {
    app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity(id)
        .expect("the target body exists")
        .geometry
        .clone()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(cad_history::History::undo_depth)
        .unwrap_or(0)
}

#[test]
fn deleting_a_cut_row_rebuilds_the_remaining_chain_and_undo_restores_the_body() {
    let (mut app, mut session, calls) = chain();
    let body = EntityId(TARGET_BODY);
    let before_geometry = body_geometry(&app, body);
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect("the downstream cut row deletes");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.deleted"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert_eq!(session.feature_history.len(), 1, "the cut row is gone");
    assert_eq!(session.feature_history[0].order, 0);
    let calls = calls.lock().unwrap().clone();
    assert_eq!(calls.len(), 1, "only the base extrude reran: {calls:?}");
    assert!(
        matches!(
            &calls[0],
            CutCall::Extrude { curves: 4, direction, distance, .. }
                if *direction == p3(0.0, 0.0, 1.0) && *distance == 5.0
        ),
        "{calls:?}"
    );
    assert!(matches!(
        body_geometry(&app, body),
        SemanticGeometry::Body3d(_)
    ));

    // Undo restores the pre-delete geometry; the removed row stays removed.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        body_geometry(&app, body),
        before_geometry,
        "undo restores the previous body"
    );
    assert!(
        session.feature_history.iter().all(|row| row.order != 1),
        "the history row is session metadata and stays deleted"
    );
}

#[test]
fn deleting_the_base_row_removes_the_body_and_every_row_for_that_target() {
    let (mut app, mut session, _) = chain();
    let body = EntityId(TARGET_BODY);
    let before_geometry = body_geometry(&app, body);
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 0 }),
    )
    .expect("the base extrude deletes");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "feature.deleted")
        .expect("the success names the body and row count");
    assert!(
        diagnostic.message.contains(&TARGET_BODY.to_string()),
        "{}",
        diagnostic.message
    );
    assert!(diagnostic.message.contains('2'), "{}", diagnostic.message);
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
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert_eq!(
        body_geometry(&app, body),
        before_geometry,
        "undo restores the body"
    );
    assert!(
        session.feature_history.is_empty(),
        "the removed rows stay removed"
    );
}

#[test]
fn deleting_missing_orders_stale_targets_or_without_a_modeler_writes_nothing() {
    let (mut app, mut session, _) = chain();
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);

    let missing = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 9 }),
    )
    .expect_err("no such applied feature");
    assert!(
        format!("{missing}").contains("feature.delete_missing"),
        "{missing}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "no revision");
    assert_eq!(undo_depth(&app), undo_before, "no undo");
    assert_eq!(session.feature_history.len(), 2, "the rows are untouched");

    session.feature_history.push(crate::FeatureHistoryRow {
        order: 2,
        operation: cad_db::FeatureOperation::Extrude,
        target: EntityId(4242),
        inputs: Vec::new(),
        value: Some(1.0),
        suppressed: false,
        symmetric: false,
        opening: None,
        loft_closed: None,
        sweep_twist: None,
        sweep_twist_law: None,
    });
    let stale = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 2 }),
    )
    .expect_err("the row's target body is gone");
    assert!(
        format!("{stale}").contains("feature.delete_missing"),
        "{stale}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "no revision");
    assert_eq!(undo_depth(&app), undo_before, "no undo");

    session.feature_history.truncate(2);
    app.set_solid_modeler(None);
    let no_modeler = execute(
        &mut app,
        &mut session,
        CommandId::FeatureDelete,
        CommandPayload::FeatureDelete(crate::FeatureOrderInput { order: 1 }),
    )
    .expect_err("a downstream rebuild needs the modeler");
    assert!(
        format!("{no_modeler}").contains("solid-modeler"),
        "{no_modeler}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "no revision");
    assert_eq!(undo_depth(&app), undo_before, "no undo");
    assert_eq!(session.feature_history.len(), 2, "the rows are untouched");
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(TARGET_BODY))
            .is_some(),
        "the body is untouched"
    );
}
