//! `-XREF UNLOAD <name...>` contracts: runtime external-reference unload.
//!
//! Unload is not detach. It keeps the external-reference row, every owned
//! block definition, every xref-dependent layer, every member entity and every
//! top-level INSERT instance row; only the stored status changes to `unloaded`
//! in **one revision / one ChangeSet / one undo step**. The instances stop
//! being displayed through the shared non-loaded-reference rule in
//! `cad_db::DrawingDatabase::entity_hidden`, never through a deleted or faked
//! row. Unknown/already/nested/locked/ambiguous names and Viewer mode refuse
//! with zero writes, and undo/redo plus a snapshot reopen restore the exact
//! state.

use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, TableKind,
};
use cad_domain::DocumentIdentity;

fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

fn db_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn line(id: u128, layer: u128, space: SpaceId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(layer),
        space,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 1.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

fn insert(id: u128, block: u128, space: SpaceId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Insert {
            block: BlockId(block),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: order,
    }
}

fn reference(name: &str, block: Option<u128>, depth: u32) -> ExternalReference {
    ExternalReference {
        name: name.into(),
        raw_path: format!(r".\refs\{name}.dwg"),
        resolved_path: Some(format!("/refs/{name}.dwg")),
        block: block.map(BlockId),
        overlay: false,
        depth,
        status: ExternalReferenceStatus::Loaded,
        reason: None,
        path_type: None,
    }
}

fn layer(builder: &mut DrawingDatabaseBuilder, id: u128, name: &str, xref: bool, locked: bool) {
    builder
        .insert_layer(Layer {
            id: LayerId(id),
            name: name.into(),
            visible: true,
        })
        .unwrap();
    let mut attributes = LayerAttributes::default();
    attributes.xref_dependent = xref;
    attributes.locked = locked;
    if xref || locked {
        builder
            .set_layer_attributes(LayerId(id), attributes)
            .unwrap();
    }
}

fn block(builder: &mut DrawingDatabaseBuilder, id: u128, name: &str, members: &[u128]) {
    builder
        .insert_block(BlockDefinition {
            id: BlockId(id),
            entities: members.iter().map(|member| EntityId(*member)).collect(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(id), name, point(0.0, 0.0))
        .unwrap();
}

fn publish(app: &mut Application, builder: DrawingDatabaseBuilder) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().expect("valid fixture"));
}

/// The main unload fixture (same shape as the detach fixture):
///
/// * layer 0 `0` (host default), layer 1 `HOST` (host);
/// * layer 2 `XREF-A|WALLS` (xref-dependent, used only by XREF-A members);
/// * layer 3 `XREF-A|SHARED` (xref-dependent, also used by host line 50);
/// * layer 4 `XREF-B|WALLS` (xref-dependent, owned by XREF-B);
/// * blocks: 1 `XREF-A` members [10, 11]; 2 `XREF-A$0$NESTED` member [12];
///   3 `XREF-B` member [30];
/// * entities: 1 & 2 are INSERTs of block 1 in model space, 20 an INSERT of
///   block 3, 50 a host LINE on the shared xref layer, 51 a host LINE on HOST.
fn fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "HOST", false, false);
    layer(&mut builder, 2, "XREF-A|WALLS", true, false);
    layer(&mut builder, 3, "XREF-A|SHARED", true, false);
    layer(&mut builder, 4, "XREF-B|WALLS", true, false);
    block(&mut builder, 1, "XREF-A", &[10, 11]);
    block(&mut builder, 2, "XREF-A$0$NESTED", &[12]);
    block(&mut builder, 3, "XREF-B", &[30]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(11, 1, SpaceId::Block(BlockId(1)), 1))
        .unwrap();
    builder
        .insert_entity(line(12, 2, SpaceId::Block(BlockId(2)), 2))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 3))
        .unwrap();
    builder
        .insert_entity(insert(2, 1, SpaceId::Model, 4))
        .unwrap();
    builder
        .insert_entity(line(30, 4, SpaceId::Block(BlockId(3)), 5))
        .unwrap();
    builder
        .insert_entity(insert(20, 3, SpaceId::Model, 6))
        .unwrap();
    builder
        .insert_entity(line(50, 3, SpaceId::Model, 7))
        .unwrap();
    builder
        .insert_entity(line(51, 1, SpaceId::Model, 8))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(1), 0))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-B", Some(3), 0))
        .unwrap();
    publish(&mut app, builder);
    (app, session)
}

fn unload(
    app: &mut Application,
    session: &mut SessionState,
    names: &[&str],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefUnload(names.iter().map(|name| name.to_string()).collect()),
        ),
    )
}

fn snapshot_of(app: &Application) -> DocumentSnapshot {
    let document = &app.workspace.documents[&DocumentId(1)];
    document
        .drawing
        .snapshot(
            document.units.clone(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            document.drawing.revision(),
        )
        .expect("snapshot")
}

#[test]
fn unload_keeps_rows_blocks_layers_and_members_and_hides_instances() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let overrides = crate::layers::LayerOverrideSet::new();
    assert!(!db_of(&app).entity_hidden(EntityId(1)));
    assert_eq!(
        crate::layers::visible_model_entities(db_of(&app), &overrides).len(),
        5,
        "two xref INSERTs, two host lines and XREF-B's INSERT are initially visible"
    );

    let outcome = unload(&mut app, &mut session, &["XREF-A"]).expect("unload");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let changes = outcome.changes.as_ref().expect("one ChangeSet");
    assert!(
        changes
            .scope
            .tables
            .contains(&TableKind::ExternalReferences),
        "the xref table is the changed scope: {:?}",
        changes.scope.tables
    );
    assert!(
        changes
            .changes
            .iter()
            .all(|change| !matches!(change, cad_db::ObjectChange::Delete(_))),
        "unload never deletes a row: {:?}",
        changes.changes
    );

    // The row is kept and only its status/reason changed.
    let drawing = db_of(&app);
    let row = drawing
        .external_reference("XREF-A")
        .expect("the xref row is kept");
    assert_eq!(row.status, ExternalReferenceStatus::Unloaded);
    assert!(!row.status.is_loaded(), "the status is not faked as loaded");
    assert_eq!(
        row.reason, None,
        "unload is intentional, not an import error"
    );
    assert_eq!(row.raw_path, r".\refs\XREF-A.dwg");
    assert_eq!(row.resolved_path.as_deref(), Some("/refs/XREF-A.dwg"));
    assert_eq!(row.block, Some(BlockId(1)));
    assert_eq!(row.depth, 0);
    assert!(!row.overlay);

    // Blocks, members, layers and instances are all kept verbatim.
    assert!(drawing.block(BlockId(1)).is_some(), "xref block kept");
    assert!(
        drawing.block(BlockId(2)).is_some(),
        "nested owned block kept"
    );
    assert!(
        drawing.layers().any(|layer| layer.name == "XREF-A|WALLS"),
        "owned xref-dependent layer kept"
    );
    assert!(
        drawing.layers().any(|layer| layer.name == "XREF-A|SHARED"),
        "shared xref-dependent layer kept"
    );
    for id in [1u128, 2, 10, 11, 12, 20, 30, 50, 51] {
        assert!(drawing.entity(EntityId(id)).is_some(), "entity {id} kept");
    }
    assert_eq!(
        drawing.block(BlockId(1)).unwrap().entities,
        vec![EntityId(10), EntityId(11)],
        "block member list is unchanged"
    );

    // The instances are hidden by the non-loaded status, not deleted.
    assert!(drawing.entity_hidden(EntityId(1)), "INSERT 1 is hidden");
    assert!(drawing.entity_hidden(EntityId(2)), "INSERT 2 is hidden");
    assert!(
        !drawing.entity_hidden(EntityId(51)),
        "host line stays visible"
    );

    // The other reference is untouched and its INSERT is still displayed.
    let other = drawing
        .external_reference("XREF-B")
        .expect("XREF-B is kept");
    assert_eq!(other.status, ExternalReferenceStatus::Loaded);
    assert!(!drawing.entity_hidden(EntityId(20)));
    let visible = crate::layers::visible_model_entities(drawing, &overrides);
    assert!(
        visible
            .iter()
            .all(|entity| !matches!(entity.id, EntityId(1) | EntityId(2))),
        "unloaded instances are not in the model display list"
    );
    assert!(visible.iter().any(|entity| entity.id == EntityId(20)));
    assert!(visible.iter().any(|entity| entity.id == EntityId(50)));
    assert!(visible.iter().any(|entity| entity.id == EntityId(51)));

    let diag = outcome
        .diagnostics
        .iter()
        .find(|entry| entry.code == "xref.unloaded")
        .expect("per-name report row");
    assert!(diag.message.contains("XREF-A"), "{}", diag.message);
    assert!(
        diag.message.contains("2 INSERT instance(s) hidden"),
        "{}",
        diag.message
    );
    assert!(
        diag.message.contains("kept"),
        "the keeps are reported: {}",
        diag.message
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.unload_summary"));

    // The bare report lists the new status and no longer calls unload
    // unimplemented.
    let report = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::DashXRef),
                CommandPayload::None,
            ),
        )
        .expect("report");
    let listed = report
        .diagnostics
        .iter()
        .find(|entry| entry.message.contains("xref 'XREF-A'"))
        .expect("XREF-A row listed");
    assert!(
        listed.message.contains("status unloaded"),
        "{}",
        listed.message
    );
    let summary = report
        .diagnostics
        .iter()
        .find(|entry| entry.code == "-xref.summary")
        .expect("summary");
    assert!(
        summary.message.contains("-XREF UNLOAD"),
        "{}",
        summary.message
    );
    assert!(
        !summary.message.contains("reloading, unloading"),
        "{}",
        summary.message
    );

    // Persistence: the stored status (no new field/minor) is what a reopen
    // decodes, and the derived hiding works without the session.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_row = reopened
        .external_reference("XREF-A")
        .expect("row survives save/open");
    assert_eq!(reopened_row.status, ExternalReferenceStatus::Unloaded);
    assert!(reopened.block(BlockId(1)).is_some());
    assert!(reopened.block(BlockId(2)).is_some());
    assert!(reopened.entity(EntityId(1)).is_some());
    assert!(reopened.entity(EntityId(10)).is_some());
    assert!(reopened.entity_hidden(EntityId(1)));
    assert!(!reopened.entity_hidden(EntityId(20)));
    assert!(reopened.layers().any(|layer| layer.name == "XREF-A|WALLS"));

    // Undo restores the previous status (and therefore display) in one step;
    // redo unloads again.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    assert_eq!(
        restored.external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );
    assert!(!restored.entity_hidden(EntityId(1)));
    assert_eq!(
        crate::layers::visible_model_entities(restored, &overrides).len(),
        5
    );
    assert_eq!(revision(&app), Revision(before.0 + 2));

    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert_eq!(
        db_of(&app).external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Unloaded
    );
    assert!(db_of(&app).entity_hidden(EntityId(1)));
    assert_eq!(revision(&app), Revision(before.0 + 3));
}

#[test]
fn unload_accepts_duplicates_and_multiple_names_in_one_undo_step() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let outcome = unload(&mut app, &mut session, &["XREF-A", "XREF-A"]).expect("duplicate names");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|entry| entry.code == "xref.unloaded")
            .count(),
        1,
        "a duplicate name is applied once"
    );
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(
        db_of(&app).external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );

    // Two different references in one typed line: one transaction, one undo.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = unload(&mut app, &mut session, &["XREF-A", "XREF-B"]).expect("two names");
    assert_eq!(revision(&app), Revision(before.0 + 1), "still one revision");
    assert_eq!(undo_depth(&app), depth + 1, "still one undo step");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|entry| entry.code == "xref.unloaded")
            .count(),
        2
    );
    let drawing = db_of(&app);
    for name in ["XREF-A", "XREF-B"] {
        assert_eq!(
            drawing.external_reference(name).unwrap().status,
            ExternalReferenceStatus::Unloaded,
            "{name}"
        );
    }
    assert_eq!(drawing.external_references().count(), 2, "rows kept");
    assert!(drawing.entity_hidden(EntityId(1)));
    assert!(drawing.entity_hidden(EntityId(20)));
    for id in [1u128, 2, 10, 11, 12, 20, 30] {
        assert!(drawing.entity(EntityId(id)).is_some(), "entity {id} kept");
    }

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    for name in ["XREF-A", "XREF-B"] {
        assert_eq!(
            restored.external_reference(name).unwrap().status,
            ExternalReferenceStatus::Loaded,
            "{name}"
        );
    }
    assert!(!restored.entity_hidden(EntityId(1)));
    assert!(!restored.entity_hidden(EntityId(20)));
}

#[test]
fn unload_refuses_unknown_nested_locked_already_ambiguous_and_viewer_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);

    // Unknown name.
    let error = unload(&mut app, &mut session, &["NOPE"]).expect_err("unknown");
    assert!(
        format!("{error:?}").contains("xref.unload_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // A refused second name in the same line rolls back the first (zero write).
    let error =
        unload(&mut app, &mut session, &["XREF-A", "NOPE"]).expect_err("one bad name refuses all");
    assert!(
        format!("{error:?}").contains("xref.unload_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(
        db_of(&app).external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );
    assert!(!db_of(&app).entity_hidden(EntityId(1)));

    // Unloading again after a successful unload refuses by name and writes
    // nothing.
    unload(&mut app, &mut session, &["XREF-A"]).expect("first unload");
    let after_first = revision(&app);
    let depth = undo_depth(&app);
    let error = unload(&mut app, &mut session, &["XREF-A"]).expect_err("already unloaded");
    assert!(
        format!("{error:?}").contains("xref.unload_already"),
        "{error:?}"
    );
    assert_eq!(revision(&app), after_first);
    assert_eq!(undo_depth(&app), depth);

    // Nested reference (depth > 0) refuses.
    let (mut app2, mut session2) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 2, "NESTED|WALLS", true, false);
    block(&mut builder, 1, "NESTED", &[10]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("NESTED", Some(1), 1))
        .unwrap();
    publish(&mut app2, builder);
    let before2 = revision(&app2);
    let error = unload(&mut app2, &mut session2, &["NESTED"]).expect_err("nested depth");
    assert!(
        format!("{error:?}").contains("xref.unload_nested"),
        "{error:?}"
    );
    assert_eq!(revision(&app2), before2);
    assert_eq!(
        db_of(&app2).external_reference("NESTED").unwrap().status,
        ExternalReferenceStatus::Loaded
    );

    // A reference inserted inside a host block definition is nested too.
    let (mut app3, mut session3) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 2, "INBLOCK|WALLS", true, false);
    block(&mut builder, 1, "INBLOCK", &[10]);
    block(&mut builder, 3, "HOST-BLOCK", &[5]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(5, 1, SpaceId::Block(BlockId(3)), 1))
        .unwrap();
    builder
        .insert_entity(insert(6, 3, SpaceId::Model, 2))
        .unwrap();
    builder
        .insert_external_reference(reference("INBLOCK", Some(1), 0))
        .unwrap();
    publish(&mut app3, builder);
    let before3 = revision(&app3);
    let error = unload(&mut app3, &mut session3, &["INBLOCK"]).expect_err("insert in block");
    assert!(
        format!("{error:?}").contains("xref.unload_nested"),
        "{error:?}"
    );
    assert_eq!(revision(&app3), before3);
    assert_eq!(undo_depth(&app3), 0);
    assert!(!db_of(&app3).entity_hidden(EntityId(5)));

    // A locked xref-dependent layer refuses the whole unload.
    let (mut app4, mut session4) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 2, "LOCKED-A|WALLS", true, true);
    block(&mut builder, 1, "LOCKED-A", &[10]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("LOCKED-A", Some(1), 0))
        .unwrap();
    publish(&mut app4, builder);
    let before4 = revision(&app4);
    let error = unload(&mut app4, &mut session4, &["LOCKED-A"]).expect_err("locked");
    assert!(
        format!("{error:?}").contains("xref.unload_locked"),
        "{error:?}"
    );
    assert_eq!(revision(&app4), before4);
    assert_eq!(undo_depth(&app4), 0);
    assert_eq!(
        db_of(&app4).external_reference("LOCKED-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );
    assert!(!db_of(&app4).entity_hidden(EntityId(1)));

    // Two references whose names differ only by case: spelling the shared
    // case-insensitive form is ambiguous.
    let (mut app5, mut session5) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    builder
        .insert_external_reference(reference("Site", None, 0))
        .unwrap();
    builder
        .insert_external_reference(reference("site", None, 0))
        .unwrap();
    publish(&mut app5, builder);
    let before5 = revision(&app5);
    let error = unload(&mut app5, &mut session5, &["SITE"]).expect_err("ambiguous");
    assert!(
        format!("{error:?}").contains("xref.unload_ambiguous"),
        "{error:?}"
    );
    assert_eq!(revision(&app5), before5);
    assert_eq!(db_of(&app5).external_references().count(), 2);

    // Viewer mode refuses with a permission error and no write.
    let (mut app6, mut session6) = fixture();
    let before6 = revision(&app6);
    session6.switch_mode(AppMode::Viewer).expect("Viewer");
    let error = unload(&mut app6, &mut session6, &["XREF-A"]).expect_err("Viewer refuses");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app6), before6);
    assert_eq!(
        db_of(&app6).external_reference("XREF-A").unwrap().status,
        ExternalReferenceStatus::Loaded
    );
}

#[test]
fn unload_clears_stale_session_selection_references() {
    let (mut app, mut session) = fixture();
    let selected = cad_domain::SelectionRef {
        document: DocumentId(1),
        entity: EntityId(1),
        instance: cad_domain::InstancePath::default(),
        sub_element: None,
    };
    session.selection.insert(selected.clone());
    session.hidden_entities.insert(selected);
    unload(&mut app, &mut session, &["XREF-A"]).expect("unload");
    assert!(
        session.selection.refs().is_empty(),
        "the hidden instance is dropped from the selection"
    );
    assert!(
        session.hidden_entities.is_empty(),
        "a stale session-hidden reference to the instance is dropped too"
    );
}
