#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn configuration_create_rename_and_delete_round_trip_without_an_undo_step() {
    let (mut app, mut session) = configured_app();
    assert_eq!(undo_depth(&app), 0);

    // Create an empty child of `small`. The table is stored data: one revision,
    // one ChangeSet, but no history step (no configuration-table patch type).
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigCreate {
            name: "Wide wall".into(),
            parent: Some("small".into()),
        }),
    )
    .expect("create");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert!(outcome.changes.is_some(), "the write publishes a ChangeSet");
    assert_eq!(
        undo_depth(&app),
        0,
        "a configuration-table edit is not undoable"
    );
    assert!(!app.can_undo(&DocumentId(1)));
    let drawing = stored_drawing(&app);
    let configs = drawing.param_configs();
    assert_eq!(
        configs.get("Wide wall").expect("created").parent.as_deref(),
        Some("small")
    );
    assert_eq!(stored_drawing(&app).active_configuration(), None);

    // Rename it; the parent link follows.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigRename {
            name: "Wide wall".into(),
            next: "Wide wall 2".into(),
        }),
    )
    .expect("rename");
    let drawing = stored_drawing(&app);
    let configs = drawing.param_configs();
    assert!(configs.get("Wide wall").is_none());
    assert_eq!(
        configs
            .get("Wide wall 2")
            .expect("renamed")
            .parent
            .as_deref(),
        Some("small")
    );

    // Activate it, then refuse deleting the active configuration.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("Wide wall 2".into()),
        }),
    )
    .expect("activate");
    assert_eq!(
        stored_drawing(&app).active_configuration(),
        Some("Wide wall 2")
    );
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigDelete {
            name: "Wide wall 2".into(),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.config_active"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "the refusal writes nothing");
    assert!(stored_drawing(&app)
        .param_configs()
        .get("Wide wall 2")
        .is_some());

    // A configuration another row names as parent is refused too.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigDelete {
            name: "small".into(),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.config_has_children"),
        "got {error:?}"
    );

    // A childless, inactive configuration deletes, still without an undo step.
    let before = revision(&app);
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigDelete {
            name: "hide".into(),
        }),
    )
    .expect("delete hide");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert!(stored_drawing(&app).param_configs().get("hide").is_none());
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn creating_a_configuration_with_an_unknown_parent_is_refused() {
    let (mut app, mut session) = configured_app();
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigCreate {
            name: "orphan".into(),
            parent: Some("missing".into()),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("param.unknown_config"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before);
    assert!(stored_drawing(&app).param_configs().get("orphan").is_none());
}
