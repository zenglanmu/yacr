#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::TableKind;

#[test]
pub(crate) fn configuration_parent_writes_the_link_without_an_undo_step() {
    let (mut app, mut session) = configured_app();
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(stored_drawing(&app).active_configuration(), None);

    // Reparent `qonly` under `small`: one revision, one configurations-table
    // ChangeSet, no history step.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigParent {
            name: "qonly".into(),
            parent: Some("small".into()),
        }),
    )
    .expect("reparent");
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
            .get("qonly")
            .expect("qonly")
            .parent
            .as_deref(),
        Some("small")
    );
    assert_eq!(
        drawing.param_configs().get("small").expect("small").parent,
        None,
        "the parent's own parent is untouched"
    );
    assert_eq!(
        drawing.active_configuration(),
        None,
        "the stored link does not change the active selection"
    );

    // Setting the same parent again is a no-op: no revision, no ChangeSet, and
    // the admitted no-op diagnostic.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigParent {
            name: "qonly".into(),
            parent: Some("small".into()),
        }),
    )
    .expect("a repeated parent is admitted");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "param.unchanged"));
    assert_eq!(undo_depth(&app), 0);

    // `None` clears the link, again as one stored table edit.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigParent {
            name: "qonly".into(),
            parent: None,
        }),
    )
    .expect("clear parent");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    let changes = outcome.changes.expect("the clear publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert_eq!(
        stored_drawing(&app)
            .param_configs()
            .get("qonly")
            .expect("qonly")
            .parent,
        None
    );
    assert_eq!(undo_depth(&app), 0);

    // Clearing an absent parent is a no-op too.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigParent {
            name: "qonly".into(),
            parent: None,
        }),
    )
    .expect("clearing an absent parent is admitted");
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    assert!(outcome
        .diagnostics
        .iter()
        .any(|diagnostic| diagnostic.code == "param.unchanged"));
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn configuration_parent_refuses_unknown_self_and_cycle_without_writes() {
    let (mut app, mut session) = configured_app();
    let link = |name: &str, parent: Option<&str>| {
        CommandPayload::Param(crate::ParamOp::ConfigParent {
            name: name.into(),
            parent: parent.map(str::to_string),
        })
    };

    let before = revision(&app);
    for (payload, code) in [
        (link("missing", Some("small")), "param.unknown_config"),
        (link("qonly", Some("missing")), "param.unknown_config"),
        (link("small", Some("small")), "param.config_cycle"),
    ] {
        let error = execute(&mut app, &mut session, CommandId::Param, payload).unwrap_err();
        assert!(format!("{error:?}").contains(code), "got {error:?}");
    }
    assert_eq!(revision(&app), before, "every refusal writes nothing");
    let drawing = stored_drawing(&app);
    assert_eq!(
        drawing.param_configs().get("small").expect("small").parent,
        None
    );
    assert_eq!(
        drawing.param_configs().get("qonly").expect("qonly").parent,
        None
    );
    assert_eq!(undo_depth(&app), 0);

    // qonly -> small is valid; making small a child of qonly would close the
    // cycle and is refused before anything is committed.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        link("qonly", Some("small")),
    )
    .expect("link qonly under small");
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        link("small", Some("qonly")),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.config_cycle"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "the cycle refusal writes nothing");
    let drawing = stored_drawing(&app);
    assert_eq!(
        drawing.param_configs().get("small").expect("small").parent,
        None
    );
    assert_eq!(
        drawing
            .param_configs()
            .get("qonly")
            .expect("qonly")
            .parent
            .as_deref(),
        Some("small"),
        "the stored valid link is unchanged"
    );
    assert_eq!(undo_depth(&app), 0);
}
