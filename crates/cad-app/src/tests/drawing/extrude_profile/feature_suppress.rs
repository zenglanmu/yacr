//! `FEATURESUPPRESS` / `FEATUREUNSUPPRESS`: one applied feature's target is
//! hidden by display transparency, the body is rebuilt from the base through
//! the rows before the first suppressed row, and the history row's flag follows
//! undo/redo.

use super::*;
use cad_domain::EntityTransparency;

fn toggle(id: CommandId, order: u32, suppressed: bool) -> (CommandId, CommandPayload) {
    (id, CommandPayload::FeatureToggle { order, suppressed })
}

fn run(app: &mut Application, session: &mut SessionState, id: CommandId, payload: CommandPayload) {
    execute(app, session, id, payload).expect("feature suppression command");
}

#[test]
fn suppressing_an_extrude_hides_its_body_and_undo_restores_it() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    let _ = with_modeler(&mut app);
    set_distance(&mut session, 5.0);
    let (id, payload) = command_with_refs(refs());
    let outcome = execute(&mut app, &mut session, id, payload).expect("extrude");
    let body = EntityId(outcome.objects[0].0);
    let before = revision(&app);
    let undo_before = app.history[&DocumentId(1)].undo_depth();

    run(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        toggle(CommandId::FeatureSuppress, 0, true).1,
    );
    assert_eq!(revision(&app).0, before.0 + 1, "one revision");
    assert_eq!(app.history[&DocumentId(1)].undo_depth(), undo_before + 1);
    assert!(session.feature_history[0].suppressed);
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(matches!(
        state.attributes.transparency,
        EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        !session.feature_history[0].suppressed,
        "undo clears the flag"
    );
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(matches!(
        state.attributes.transparency,
        EntityTransparency::ByLayer
    ));
}

#[test]
fn unsuppress_restores_the_display_state_and_rejects_unknown_orders() {
    let (mut app, mut session) = app_with(rectangle(0.0));
    let _ = with_modeler(&mut app);
    set_distance(&mut session, 5.0);
    let (id, payload) = command_with_refs(refs());
    let outcome = execute(&mut app, &mut session, id, payload).expect("extrude");
    let body = EntityId(outcome.objects[0].0);
    run(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        toggle(CommandId::FeatureSuppress, 0, true).1,
    );
    run(
        &mut app,
        &mut session,
        CommandId::FeatureUnsuppress,
        toggle(CommandId::FeatureUnsuppress, 0, false).1,
    );
    assert!(!session.feature_history[0].suppressed);
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(matches!(
        state.attributes.transparency,
        EntityTransparency::ByLayer
    ));
    let missing = execute(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        toggle(CommandId::FeatureSuppress, 9, true).1,
    )
    .expect_err("no such feature");
    assert!(
        format!("{missing}").contains("feature.suppress_missing"),
        "{missing}"
    );
}

fn chain_with_cut() -> (Application, SessionState, Arc<Mutex<Vec<CutCall>>>) {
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
fn suppressing_a_downstream_cut_rebuilds_the_base_and_unsuppressing_replays_the_chain() {
    let (mut app, mut session, calls) = chain_with_cut();
    let body = EntityId(TARGET_BODY);
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);

    run(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        toggle(CommandId::FeatureSuppress, 1, true).1,
    );
    assert_eq!(revision(&app).0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), undo_before + 1, "one undo step");
    assert!(session.feature_history[1].suppressed);
    assert!(
        !session.feature_history[0].suppressed,
        "the base row stays active"
    );
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(matches!(
        state.attributes.transparency,
        EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));
    {
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            1,
            "the suppressed cut only rebuilds the base extrude: {calls:?}"
        );
        assert!(
            matches!(
                &calls[0],
                CutCall::Extrude { curves: 4, distance, .. } if *distance == 5.0
            ),
            "{calls:?}"
        );
    }

    run(
        &mut app,
        &mut session,
        CommandId::FeatureUnsuppress,
        toggle(CommandId::FeatureUnsuppress, 1, false).1,
    );
    assert!(!session.feature_history[1].suppressed);
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(matches!(
        state.attributes.transparency,
        EntityTransparency::ByLayer
    ));
    {
        let calls = calls.lock().unwrap().clone();
        assert_eq!(
            calls.len(),
            4,
            "unsuppressing replays the base extrude and the cut: {calls:?}"
        );
        assert!(
            matches!(
                &calls[1],
                CutCall::Extrude { curves: 4, distance, .. } if *distance == 5.0
            ),
            "{calls:?}"
        );
        assert!(
            matches!(
                &calls[2],
                CutCall::Extrude { curves: 4, distance, .. } if *distance == 2.0
            ),
            "{calls:?}"
        );
        assert!(matches!(&calls[3], CutCall::Subtract), "{calls:?}");
    }
}

#[test]
fn undo_after_a_downstream_suppression_restores_the_body_and_clears_the_flag() {
    let (mut app, mut session, calls) = chain_with_cut();
    let body = EntityId(TARGET_BODY);
    let before_geometry = body_geometry(&app, body);
    run(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        toggle(CommandId::FeatureSuppress, 1, true).1,
    );
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "the suppression rebuilt the base only"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    assert!(
        !session.feature_history[1].suppressed,
        "undo clears the suppressed flag from the restored display state"
    );
    assert!(!session.feature_history[0].suppressed);
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(matches!(
        state.attributes.transparency,
        EntityTransparency::ByLayer
    ));
    assert_eq!(
        body_geometry(&app, body),
        before_geometry,
        "undo restores the pre-suppression body entity"
    );
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "undo replays no kernel call"
    );
}

#[test]
fn a_downstream_suppression_without_a_modeler_is_refused_without_writing() {
    let (mut app, mut session, _calls) = chain_with_cut();
    app.set_solid_modeler(None);
    let body = EntityId(TARGET_BODY);
    let before_revision = revision(&app);
    let undo_before = undo_depth(&app);
    let before_geometry = body_geometry(&app, body);
    let before_history = session.feature_history.clone();
    let error = execute(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        toggle(CommandId::FeatureSuppress, 1, true).1,
    )
    .expect_err("a downstream rebuild needs the modeler");
    let text = refusal_text(error);
    assert!(text.contains("solid-modeler"), "{text}");
    assert_eq!(revision(&app).0, before_revision.0, "no revision");
    assert_eq!(undo_depth(&app), undo_before, "no undo");
    assert_eq!(session.feature_history, before_history, "rows untouched");
    assert_eq!(
        body_geometry(&app, body),
        before_geometry,
        "the body is untouched"
    );
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(
        matches!(state.attributes.transparency, EntityTransparency::ByLayer),
        "the refused suppression leaves the display state untouched"
    );

    // The base row keeps the display-only fallback even without a modeler.
    run(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        toggle(CommandId::FeatureSuppress, 0, true).1,
    );
    assert!(session.feature_history[0].suppressed);
    assert!(!session.feature_history[1].suppressed);
    assert_eq!(
        body_geometry(&app, body),
        before_geometry,
        "suppressing the base row is display-only"
    );
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(matches!(
        state.attributes.transparency,
        EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));
}

#[test]
fn releasing_a_base_row_on_a_chain_with_downstream_rows_replays_the_full_chain() {
    let (mut app, mut session, calls) = chain_with_cut();
    let body = EntityId(TARGET_BODY);
    // Suppress the cut: the body is rebuilt through the base only.
    run(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        toggle(CommandId::FeatureSuppress, 1, true).1,
    );
    assert_eq!(calls.lock().unwrap().len(), 1, "base rebuild only");
    // Suppress the base while the cut is still suppressed: display-only.
    run(
        &mut app,
        &mut session,
        CommandId::FeatureSuppress,
        toggle(CommandId::FeatureSuppress, 0, true).1,
    );
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "suppressing the base row does not rebuild"
    );
    // Release the cut while the base row stays suppressed: still no rebuild.
    run(
        &mut app,
        &mut session,
        CommandId::FeatureUnsuppress,
        toggle(CommandId::FeatureUnsuppress, 1, false).1,
    );
    assert_eq!(
        calls.lock().unwrap().len(),
        1,
        "the base row is still the first suppressed row"
    );
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(matches!(
        state.attributes.transparency,
        EntityTransparency::Explicit(opacity) if opacity <= 0.001
    ));
    // Releasing the base leaves no suppressed row; the chain has downstream
    // rows, so the full chain is replayed instead of trusting the old body.
    run(
        &mut app,
        &mut session,
        CommandId::FeatureUnsuppress,
        toggle(CommandId::FeatureUnsuppress, 0, false).1,
    );
    let calls = calls.lock().unwrap().clone();
    assert_eq!(
        calls.len(),
        4,
        "base extrude + cutter extrude + subtract: {calls:?}"
    );
    assert!(
        matches!(
            &calls[1],
            CutCall::Extrude { curves: 4, distance, .. } if *distance == 5.0
        ),
        "{calls:?}"
    );
    assert!(
        matches!(
            &calls[2],
            CutCall::Extrude { curves: 4, distance, .. } if *distance == 2.0
        ),
        "{calls:?}"
    );
    assert!(matches!(&calls[3], CutCall::Subtract), "{calls:?}");
    let state = app.workspace.documents[&DocumentId(1)]
        .drawing
        .entity_display_state(body);
    assert!(matches!(
        state.attributes.transparency,
        EntityTransparency::ByLayer
    ));
    assert!(!session.feature_history[0].suppressed);
    assert!(!session.feature_history[1].suppressed);
}
