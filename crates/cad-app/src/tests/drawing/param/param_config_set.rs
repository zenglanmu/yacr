#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::TableKind;

#[test]
pub(crate) fn configuration_set_writes_an_override_without_an_undo_step() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    assert_eq!(radius(&app, 1), 20.0, "the base table is in force");
    assert_eq!(undo_depth(&app), 0);

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "small".into(),
            seq,
            expr: Expr::Num(12.0),
        }),
    )
    .expect("set override");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes.scope.shards.is_empty());
    assert!(!changes.scope.header);
    assert_eq!(
        undo_depth(&app),
        0,
        "a configuration-table edit is not undoable"
    );
    assert!(!app.can_undo(&DocumentId(1)));
    let drawing = stored_drawing(&app);
    assert_eq!(
        drawing
            .param_configs()
            .get("small")
            .expect("small")
            .overrides
            .get(&seq),
        Some(&Expr::Num(12.0))
    );
    assert_eq!(
        drawing.active_configuration(),
        None,
        "the stored override does not change the active selection"
    );

    // Activating the configuration derives the stored override.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("activate small");
    assert_eq!(
        radius(&app, 1),
        12.0,
        "the derived radius follows the stored override"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn configuration_unset_removes_the_override_and_is_a_no_op_when_absent() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    assert_eq!(
        stored_drawing(&app)
            .param_configs()
            .get("small")
            .expect("small")
            .overrides
            .get(&seq),
        Some(&Expr::Num(5.0))
    );
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "small".into(),
            seq,
            expr: Expr::Num(12.0),
        }),
    )
    .expect("set override");

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnset {
            name: "small".into(),
            seq,
        }),
    )
    .expect("unset override");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert!(outcome.changes.is_some());
    assert!(stored_drawing(&app)
        .param_configs()
        .get("small")
        .expect("small")
        .overrides
        .is_empty());
    assert_eq!(undo_depth(&app), 0);

    // A second unset has nothing to remove: no revision, no ChangeSet.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnset {
            name: "small".into(),
            seq,
        }),
    )
    .expect("a no-op unset is admitted");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "param.unchanged"));
    assert_eq!(undo_depth(&app), 0);

    // Unknown configuration and unknown sequence refuse and write nothing.
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnset {
            name: "missing".into(),
            seq,
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_config"),
        "got {error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnset {
            name: "small".into(),
            seq: ParamSeq(9),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_reference"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn a_child_override_wins_over_the_parent_and_unset_returns_to_inheritance() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigCreate {
            name: "child".into(),
            parent: Some("small".into()),
        }),
    )
    .expect("create the child");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("child".into()),
        }),
    )
    .expect("activate the child");
    assert_eq!(
        radius(&app, 1),
        5.0,
        "the child inherits the parent override"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "child".into(),
            seq,
            expr: Expr::Num(9.0),
        }),
    )
    .expect("child override");
    // The stored table edit does not re-derive geometry; the next activation does.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config { name: None }),
    )
    .expect("base table");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("child".into()),
        }),
    )
    .expect("activate the child again");
    assert_eq!(
        radius(&app, 1),
        9.0,
        "the child override wins over the parent"
    );
    assert_eq!(undo_depth(&app), 0);

    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnset {
            name: "child".into(),
            seq,
        }),
    )
    .expect("unset the child override");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config { name: None }),
    )
    .expect("base table");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("child".into()),
        }),
    )
    .expect("activate the child again");
    assert_eq!(
        radius(&app, 1),
        5.0,
        "unset returns to the inherited parent value"
    );
}

#[test]
pub(crate) fn configuration_set_refuses_unknown_names_and_invalid_expressions_without_writes() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");

    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "missing".into(),
            seq,
            expr: Expr::Num(1.0),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_config"),
        "got {error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "small".into(),
            seq: ParamSeq(9),
            expr: Expr::Num(1.0),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_reference"),
        "got {error:?}"
    );
    assert_eq!(
        revision(&app),
        before,
        "the unknown-name refusals write nothing"
    );

    // `ang` is angle-kind: a reference to it cannot override the length `r`.
    create(&mut app, &mut session, "ang", ParamKind::Angle, 1.0);
    let ang = seq_of(&app, "ang");
    let before = revision(&app);
    let before_undo = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "small".into(),
            seq,
            expr: Expr::Ref(ang),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unit_mismatch"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before);
    // Unknown reference inside an expression.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "small".into(),
            seq,
            expr: Expr::Ref(ParamSeq(99)),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_reference"),
        "got {error:?}"
    );
    // A self-reference is a cycle, not a silent base evaluation.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "small".into(),
            seq,
            expr: Expr::Op {
                op: cad_domain::param::BinaryOp::Add,
                lhs: Box::new(Expr::Ref(seq)),
                rhs: Box::new(Expr::Num(1.0)),
            },
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.cycle"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "every refusal writes nothing");
    assert_eq!(
        stored_drawing(&app)
            .param_configs()
            .get("small")
            .expect("small")
            .overrides
            .get(&seq),
        Some(&Expr::Num(5.0)),
        "the original override is untouched"
    );
    assert_eq!(
        undo_depth(&app),
        before_undo,
        "the refusals add no undo step"
    );
}
