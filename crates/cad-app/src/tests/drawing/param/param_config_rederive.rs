#![allow(unused_imports, unused_macros)]
use super::*;
use cad_db::TableKind;
use cad_domain::ymodel::{shard_of, ModelKey};

#[test]
pub(crate) fn configset_and_configunset_on_the_active_configuration_rederive_in_one_revision() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("activate small");
    assert_eq!(radius(&app, 1), 5.0);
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
    .expect("set override on the active configuration");
    assert_eq!(
        revision(&app),
        Revision(before.0 + 1),
        "the table edit and the derived geometry share one revision"
    );
    assert_eq!(radius(&app, 1), 12.0, "geometry follows immediately");
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(
        changes
            .scope
            .shards
            .contains(&(ModelKey::ModelSpace, shard_of(1))),
        "the rewritten element shard is dirty"
    );
    assert!(!changes.scope.header);
    assert!(changes.changes.iter().any(|change| matches!(
        change,
        cad_db::ObjectChange::Update(object, mask)
            if object.0 == 1 && mask.contains(cad_db::ChangeMask::GEOMETRY)
    )));
    assert!(outcome.diagnostics.is_empty());
    assert_eq!(undo_depth(&app), 0, "configuration edits are not undoable");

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
    .expect("unset on the active configuration");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(radius(&app, 1), 20.0, "unset returns to the base value");
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes
        .scope
        .shards
        .contains(&(ModelKey::ModelSpace, shard_of(1))));
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn configsuppress_on_the_active_configuration_keeps_last_good_and_unsuppress_rederives() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("activate small");
    assert_eq!(radius(&app, 1), 5.0);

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
    .expect("suppress the bound parameter");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        radius(&app, 1),
        5.0,
        "a suppressed binding keeps its last-good geometry"
    );
    assert!(outcome.objects.is_empty());
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "param.suppressed"
                && diagnostic.object == Some(ObjectId(1))),
        "the suppressed binding is diagnosed"
    );
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes.scope.shards.is_empty(), "no geometry was rewritten");
    assert!(changes.changes.is_empty());

    // A coexisting override is stored while suppression still wins.
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "small".into(),
            seq,
            expr: Expr::Num(9.0),
        }),
    )
    .expect("set overrides while suppressed");
    assert_eq!(
        radius(&app, 1),
        5.0,
        "the suppressed binding keeps its last-good geometry"
    );

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnsuppress {
            name: "small".into(),
            seq,
        }),
    )
    .expect("unsuppress the bound parameter");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        radius(&app, 1),
        9.0,
        "the retained override applies immediately"
    );
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    assert!(
        outcome.diagnostics.is_empty(),
        "the binding resolves again"
    );
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes
        .scope
        .shards
        .contains(&(ModelKey::ModelSpace, shard_of(1))));
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn configparent_on_the_active_configuration_rederives_immediately() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigCreate {
            name: "Base".into(),
            parent: None,
        }),
    )
    .expect("create Base");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "Base".into(),
            seq,
            expr: Expr::Num(12.0),
        }),
    )
    .expect("Base override");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigUnset {
            name: "small".into(),
            seq,
        }),
    )
    .expect("clear the small override");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigParent {
            name: "small".into(),
            parent: Some("Base".into()),
        }),
    )
    .expect("link small under Base");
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
        "the active child inherits the parent override"
    );

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigParent {
            name: "small".into(),
            parent: None,
        }),
    )
    .expect("detach the active child");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        radius(&app, 1),
        20.0,
        "detaching returns to the base table immediately"
    );
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes
        .scope
        .shards
        .contains(&(ModelKey::ModelSpace, shard_of(1))));

    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigParent {
            name: "small".into(),
            parent: Some("Base".into()),
        }),
    )
    .expect("relink the active child");
    assert_eq!(
        radius(&app, 1),
        12.0,
        "relinking applies the parent override immediately"
    );

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "Base".into(),
            seq,
            expr: Expr::Num(14.0),
        }),
    )
    .expect("edit the active child's parent");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        radius(&app, 1),
        14.0,
        "the active child follows its parent immediately"
    );
    assert_eq!(outcome.objects, vec![ObjectId(1)]);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn edits_that_leave_the_active_effective_table_unchanged_keep_geometry() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("activate small");
    assert_eq!(radius(&app, 1), 5.0);

    // Creating an empty row: configurations table only.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigCreate {
            name: "New".into(),
            parent: None,
        }),
    )
    .expect("create");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(radius(&app, 1), 5.0);
    assert!(outcome.objects.is_empty());
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert_eq!(changes.scope.tables.len(), 1);
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes.scope.shards.is_empty());
    assert!(changes.changes.is_empty());

    // Describing the active row: still configurations only.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigDesc {
            name: "small".into(),
            description: "thin".into(),
        }),
    )
    .expect("describe the active row");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(radius(&app, 1), 5.0);
    assert!(outcome.objects.is_empty());
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes.scope.shards.is_empty());
    assert!(changes.changes.is_empty());

    // Renaming the active row moves the selection but the effective table and
    // geometry stay where they were.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigRename {
            name: "small".into(),
            next: "tiny".into(),
        }),
    )
    .expect("rename the active row");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(stored_drawing(&app).active_configuration(), Some("tiny"));
    assert_eq!(radius(&app, 1), 5.0, "the effective table did not move");
    assert!(outcome.objects.is_empty());
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes.scope.shards.is_empty());
    assert!(changes.changes.is_empty());

    // Editing a non-active row does not touch the active geometry.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "qonly".into(),
            seq,
            expr: Expr::Num(33.0),
        }),
    )
    .expect("non-active override");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(radius(&app, 1), 5.0);
    assert!(outcome.objects.is_empty());
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes.scope.shards.is_empty());
    assert!(changes.changes.is_empty());

    // Deleting an unrelated inactive row is still configurations only.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigDelete {
            name: "hide".into(),
        }),
    )
    .expect("delete an unrelated inactive row");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(radius(&app, 1), 5.0);
    assert!(outcome.objects.is_empty());
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes.scope.shards.is_empty());
    assert!(changes.changes.is_empty());
    assert_eq!(undo_depth(&app), 0);
}

#[test]
pub(crate) fn an_active_configuration_edit_on_a_locked_layer_refuses_without_writes() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::Config {
            name: Some("small".into()),
        }),
    )
    .expect("activate small");
    assert_eq!(radius(&app, 1), 5.0);
    lock_layer(&mut app, LayerId(0));

    let before = revision(&app);
    let depth = undo_depth(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "small".into(),
            seq,
            expr: Expr::Num(12.0),
        }),
    )
    .unwrap_err();
    assert!(
        format!("{error:?}").contains("layer.locked"),
        "got {error:?}"
    );
    assert_eq!(revision(&app), before, "the refusal writes nothing");
    assert_eq!(undo_depth(&app), depth, "no undo entry");
    assert_eq!(radius(&app, 1), 5.0, "the geometry is unchanged");
    assert_eq!(
        stored_drawing(&app)
            .param_configs()
            .get("small")
            .expect("small")
            .overrides
            .get(&seq),
        Some(&Expr::Num(5.0)),
        "the configuration table is not partially written"
    );
    assert_eq!(
        stored_drawing(&app).active_configuration(),
        Some("small"),
        "the selection is unchanged"
    );
}

#[test]
pub(crate) fn configuration_edit_while_the_base_table_active_does_not_rederive() {
    let (mut app, mut session) = configured_app();
    let seq = seq_of(&app, "r");
    assert_eq!(stored_drawing(&app).active_configuration(), None);
    assert_eq!(radius(&app, 1), 20.0);

    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::Param,
        CommandPayload::Param(crate::ParamOp::ConfigSet {
            name: "small".into(),
            seq,
            expr: Expr::Num(33.0),
        }),
    )
    .expect("set an override while no configuration is active");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        radius(&app, 1),
        20.0,
        "no active overlay exists to re-derive from"
    );
    assert!(outcome.objects.is_empty());
    let changes = outcome.changes.expect("the write publishes a ChangeSet");
    assert!(changes.scope.tables.contains(&TableKind::Configurations));
    assert!(changes.scope.shards.is_empty());
    assert!(changes.changes.is_empty());
    assert_eq!(stored_drawing(&app).active_configuration(), None);
    assert_eq!(undo_depth(&app), 0);
}
