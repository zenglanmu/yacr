//! `FEATUREREORDER`: swap two same-target non-base rows and rebuild.
//!
//! The rebuild replaces the body in one revision / one undo step; the swapped
//! order values are session metadata, so undo restores the geometry but not the
//! order.

use super::*;

fn row(
    order: u32,
    operation: cad_db::FeatureOperation,
    target: u128,
    value: f64,
) -> crate::FeatureHistoryRow {
    crate::FeatureHistoryRow {
        order,
        operation,
        target: EntityId(target),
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
        row(0, cad_db::FeatureOperation::Extrude, TARGET_BODY, 5.0),
        row(
            1,
            cad_db::FeatureOperation::BooleanSubtract,
            TARGET_BODY,
            2.0,
        ),
        row(
            2,
            cad_db::FeatureOperation::BooleanSubtract,
            TARGET_BODY,
            3.0,
        ),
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
fn reordering_two_non_base_rows_swaps_their_orders_and_undo_restores_the_body() {
    let (mut app, mut session, calls) = chain();
    let body = EntityId(TARGET_BODY);
    let before_geometry = body_geometry(&app, body);
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 1,
            new_order: 2,
        }),
    )
    .expect("the two cut rows swap");
    assert_eq!(outcome.objects, vec![ObjectId(body.0)]);
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.reordered"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert_eq!(session.feature_history[1].order, 2, "order 1 moved to 2");
    assert_eq!(session.feature_history[2].order, 1, "order 2 moved to 1");
    let mut orders: Vec<u32> = session
        .feature_history
        .iter()
        .map(|row| row.order)
        .collect();
    orders.sort_unstable();
    assert_eq!(orders, vec![0, 1, 2], "the order set is unchanged");
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        5,
        "base + cutter + subtract + cutter + subtract: {calls:?}"
    );
    assert_eq!(calls[4], CutCall::Subtract);

    // Undo restores the previous geometry; the swapped orders stay swapped.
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
    assert_eq!(
        session.feature_history[1].order, 2,
        "the row order is session metadata and stays swapped"
    );
}

#[test]
fn reordering_a_row_onto_itself_is_an_unchanged_no_op() {
    let (mut app, mut session, calls) = chain();
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);

    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 1,
            new_order: 1,
        }),
    )
    .expect("a self-reorder is a named no-op");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "feature.reorder_unchanged"),
        "{:?}",
        outcome.diagnostics
    );
    assert_eq!(revision(&app).0, before_revision.0, "no revision");
    assert_eq!(undo_depth(&app), undo_before, "no undo");
    assert!(calls.lock().unwrap().is_empty(), "the kernel never ran");
    assert_eq!(session.feature_history[1].order, 1);
    assert_eq!(session.feature_history[2].order, 2);
}

#[test]
fn reordering_refuses_base_rows_cross_target_pairs_and_missing_orders_without_writing() {
    let (mut app, mut session, _) = chain();
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);

    let base = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 0,
            new_order: 1,
        }),
    )
    .expect_err("the base extrude is the chain anchor");
    assert!(format!("{base}").contains("feature.reorder_base"), "{base}");

    let missing = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 1,
            new_order: 9,
        }),
    )
    .expect_err("there is no applied feature at order 9");
    assert!(
        format!("{missing}").contains("feature.reorder_missing"),
        "{missing}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "no revision");
    assert_eq!(undo_depth(&app), undo_before, "no undo");
    assert_eq!(
        session.feature_history[1].order, 1,
        "the rows are untouched"
    );

    // A pair on different targets is refused by name too.
    let mut entities = rectangle(0.0);
    entities.push(exact_target(TARGET_BODY));
    entities.push(exact_target(TARGET_BODY + 1));
    let (mut app, mut session) = app_with(entities);
    let calls = Arc::new(Mutex::new(Vec::new()));
    app.set_solid_modeler(Some(Arc::new(FakeCutModeler {
        calls: calls.clone(),
    })));
    session.feature_history = vec![
        row(0, cad_db::FeatureOperation::Extrude, TARGET_BODY, 5.0),
        row(
            1,
            cad_db::FeatureOperation::BooleanSubtract,
            TARGET_BODY,
            2.0,
        ),
        row(2, cad_db::FeatureOperation::Extrude, TARGET_BODY + 1, 5.0),
        row(
            3,
            cad_db::FeatureOperation::BooleanSubtract,
            TARGET_BODY + 1,
            2.0,
        ),
    ];
    let before_revision = revision(&app);
    let cross = execute(
        &mut app,
        &mut session,
        CommandId::FeatureReorder,
        CommandPayload::FeatureReorder(crate::FeatureReorderInput {
            order: 1,
            new_order: 3,
        }),
    )
    .expect_err("the two rows belong to different targets");
    assert!(
        format!("{cross}").contains("feature.reorder_target"),
        "{cross}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "no revision");
    assert!(undo_depth(&app) == 0, "no undo");
    assert!(calls.lock().unwrap().is_empty(), "the kernel never ran");
}
