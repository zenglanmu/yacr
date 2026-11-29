#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn param_config_switches_the_overlay_without_an_undo_step() {
    let (mut app, mut session) = configured_app();
    assert_eq!(radius(&app, 1), 20.0, "the base table is in force");
    assert_eq!(undo_depth(&app), 0);

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("config small");
    assert_eq!(radius(&app, 1), 5.0, "the overlay re-derives the geometry");
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "the derived geometry is one revision"
    );
    assert!(
        outcome.changes.is_some(),
        "the revision publishes a ChangeSet"
    );
    assert_eq!(undo_depth(&app), 0, "config selection is not undoable");
    assert!(!app.can_undo(&DocumentId(1)));
    assert_eq!(
        stored_drawing(&app).active_configuration(),
        Some("small"),
        "the runtime overlay is active"
    );

    // Same name is a no-op: no revision, no ChangeSet.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("same config");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "param.unchanged"));

    // An unknown name is refused before anything mutates.
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("nope".into()),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_config"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(radius(&app, 1), 5.0, "the active overlay is unchanged");

    // Clearing the overlay returns to the base table.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config { name: None }),
    )
    .expect("base config");
    assert_eq!(radius(&app, 1), 20.0);
    assert_eq!(stored_drawing(&app).active_configuration(), None);
}
#[test]
pub(crate) fn a_value_edit_refuses_a_parameter_the_active_config_overrides_or_suppresses() {
    let (mut app, mut session) = configured_app();
    session.selection.replace([ref_of(1)]);

    // `qonly` overrides `q`, not `r`: editing `r` still changes the base row and
    // the derived geometry.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("qonly".into()),
        }),
    )
    .expect("qonly");
    set_property(&mut app, &mut session, "param.r", "30").expect("r is inherited");
    assert_eq!(radius(&app, 1), 30.0);
    assert_eq!(
        stored_drawing(&app)
            .parameters()
            .get_by_name("r")
            .expect("the base row exists")
            .expr,
        Expr::Num(30.0)
    );

    // `small` overrides `r`: the base row edit would not change the derived
    // value, so it is refused by name and writes nothing.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("small");
    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = set_property(&mut app, &mut session, "param.r", "35").unwrap_err();
    let text = format!("{error:?}");
    assert!(text.contains("param.config_override"), "got {text}");
    assert!(
        text.contains("overridden by configuration small"),
        "got {text}"
    );
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(undo_depth(&app), depth);
    assert_eq!(radius(&app, 1), 5.0, "the overlay value is unchanged");
    assert_eq!(
        stored_drawing(&app)
            .parameters()
            .get_by_name("r")
            .expect("the base row exists")
            .expr,
        Expr::Num(30.0),
        "the base row is not rewritten"
    );

    // A suppressed parameter is the same named refusal with its own word.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("hide".into()),
        }),
    )
    .expect("hide");
    let error = set_property(&mut app, &mut session, "param.s", "9").unwrap_err();
    let text = format!("{error:?}");
    assert!(text.contains("param.config_override"), "got {text}");
    assert!(
        text.contains("suppressed by configuration hide"),
        "got {text}"
    );
}
#[test]
pub(crate) fn binding_an_insert_refuses_with_no_evaluator() {
    let (mut app, mut session) = insert_app();
    create(&mut app, &mut session, "k", ParamKind::Length, 3.0);
    let seq = seq_of(&app, "k");
    session.selection.replace([ref_of(1)]);

    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = bind(
        &mut app,
        &mut session,
        vec![("scale".into(), Expr::Ref(seq))],
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.no_evaluator"),
        "P1 defers the Insert evaluator, got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), depth);
    assert!(stored_drawing(&app).param_bindings(EntityId(1)).is_none());
}
