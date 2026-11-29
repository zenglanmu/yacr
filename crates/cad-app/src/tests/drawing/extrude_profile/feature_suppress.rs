//! `FEATURESUPPRESS` / `FEATUREUNSUPPRESS`: one applied feature's target is
//! hidden by display transparency and the history row's flag follows undo/redo.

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
