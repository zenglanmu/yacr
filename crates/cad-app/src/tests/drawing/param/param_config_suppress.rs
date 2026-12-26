#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::TableKind;

#[test]
pub(crate) fn configuration_suppress_writes_a_suppression_without_an_undo_step() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    assert_eq!(radius(&app, 1), 20.0, "the base table is in force");
    assert_eq!(undo_depth(&app), 0);

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSuppress {
            name: "small".into(),
            seq,
        }),
    )
    .expect("suppress r in small");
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
    let small = drawing.param_configs().get("small").expect("small");
    assert!(small.suppressed.contains(&seq));
    assert_eq!(
        small.overrides.get(&seq),
        Some(&Expr::Num(5.0)),
        "the stored override coexists with the suppression"
    );
    assert_eq!(
        drawing.active_configuration(),
        None,
        "the stored suppression does not change the active selection"
    );

    // Activating the configuration derives the suppression: the override is
    // hidden and the binding keeps its last-good geometry.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("activate small");
    let drawing = stored_drawing(&app);
    let status = drawing.param_config_status().expect("status");
    assert!(status.suppressed.contains(&seq));
    assert!(!status.overridden.contains(&seq));
    assert!(
        drawing.param_values().expect("values").get(seq).is_none(),
        "a suppressed row has no effective value"
    );
    assert_eq!(
        radius(&app, 1),
        20.0,
        "the binding keeps last-good geometry"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn configuration_unsuppress_removes_the_suppression_and_is_a_no_op_when_absent() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "s");
    assert!(stored_drawing(&app)
        .param_configs()
        .get("hide")
        .expect("hide")
        .suppressed
        .contains(&seq));

    // Suppressing an already suppressed row is admitted with no revision bump.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSuppress {
            name: "hide".into(),
            seq,
        }),
    )
    .expect("the duplicate suppression is admitted");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "param.unchanged"));
    assert_eq!(undo_depth(&app), 0);

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnsuppress {
            name: "hide".into(),
            seq,
        }),
    )
    .expect("unsuppress s");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert!(outcome.changes.is_some());
    assert!(stored_drawing(&app)
        .param_configs()
        .get("hide")
        .expect("hide")
        .suppressed
        .is_empty());
    assert_eq!(undo_depth(&app), 0);

    // A second unsuppress has nothing to remove: no revision, no ChangeSet.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnsuppress {
            name: "hide".into(),
            seq,
        }),
    )
    .expect("a no-op unsuppress is admitted");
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
        CommandPayload::Param(crate::ParamOp::ConfigSuppress {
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
        CommandPayload::Param(crate::ParamOp::ConfigSuppress {
            name: "hide".into(),
            seq: ParamSeq(9),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_reference"),
        "got {error:?}"
    );
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnsuppress {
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
        CommandPayload::Param(crate::ParamOp::ConfigUnsuppress {
            name: "hide".into(),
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
pub(crate) fn configuration_suppression_wins_over_an_override_and_unsuppress_restores_it() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");

    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSuppress {
            name: "small".into(),
            seq,
        }),
    )
    .expect("suppress r in small");
    {
        let drawing = stored_drawing(&app);
        let small = drawing.param_configs().get("small").expect("small");
        assert!(small.suppressed.contains(&seq));
        assert_eq!(
            small.overrides.get(&seq),
            Some(&Expr::Num(5.0)),
            "the override is kept, never cleared by suppression"
        );
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("activate small");
    {
        let drawing = stored_drawing(&app);
        assert!(drawing
            .param_config_status()
            .expect("status")
            .suppressed
            .contains(&seq));
        assert!(
            drawing.param_values().expect("values").get(seq).is_none(),
            "suppression wins over the coexisting override"
        );
    }
    assert_eq!(
        radius(&app, 1),
        20.0,
        "the suppressed parameter keeps the last-good geometry"
    );

    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnsuppress {
            name: "small".into(),
            seq,
        }),
    )
    .expect("unsuppress r in small");
    // The stored table edit does not re-derive geometry; re-select the config.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config { name: None }),
    )
    .expect("base table");
    assert_eq!(radius(&app, 1), 20.0);
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("activate small again");
    let drawing = stored_drawing(&app);
    let status = drawing.param_config_status().expect("status");
    assert!(status.overridden.contains(&seq));
    assert!(!status.suppressed.contains(&seq));
    assert_eq!(
        radius(&app, 1),
        5.0,
        "the retained override becomes effective again"
    );
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn a_child_override_re_enables_a_parent_suppression_and_unset_returns_to_it() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "s");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigCreate {
            name: "child".into(),
            parent: Some("hide".into()),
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
    {
        let drawing = stored_drawing(&app);
        assert!(drawing
            .param_config_status()
            .expect("status")
            .suppressed
            .contains(&seq));
        assert!(
            drawing.param_values().expect("values").get(seq).is_none(),
            "the child inherits the parent suppression"
        );
    }

    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "child".into(),
            seq,
            expr: Expr::Num(11.0),
        }),
    )
    .expect("child override");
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
    {
        let drawing = stored_drawing(&app);
        let status = drawing.param_config_status().expect("status");
        assert!(status.overridden.contains(&seq));
        assert!(!status.suppressed.contains(&seq));
        assert_eq!(
            drawing
                .param_values()
                .expect("values")
                .get(seq)
                .map(|value| value.value),
            Some(11.0)
        );
    }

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
    let drawing = stored_drawing(&app);
    assert!(drawing
        .param_config_status()
        .expect("status")
        .suppressed
        .contains(&seq));
    assert!(
        drawing.param_values().expect("values").get(seq).is_none(),
        "unset returns to the parent suppression"
    );
    assert_eq!(undo_depth(&app), 0);
}
