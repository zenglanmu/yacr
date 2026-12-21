//! `-XREF INSERT <name...>` contracts: insert a loaded directly attached
//! external reference's symbols while keeping the xref namespace.
//!
//! One invocation is **one revision / one ChangeSet / one undo step**. Owned
//! `<prefix>$0$...` blocks keep their names; xref-dependent `<prefix>|...`
//! layers become `<prefix>$0$...` (the `|` separator never stays in the final
//! layer name, `xref_dependent` is cleared, conflicts get `_<n>`), and the
//! external-reference row is removed. Nested/unloaded/opaque/dynamic/locked/
//! unresolved-symbol cases refuse with zero writes. Undo/redo and a snapshot
//! reopen restore the exact pre-insert state.

use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    DynamicBlockVisibility, ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes,
    Style, TableKind,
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

/// The main insert fixture mirrors the bind fixture:
///
/// * layers: 0 `0`, 1 `HOST`, 2 `XREF-A|WALLS` (xref-dependent), 3
///   `XREF-A|SHARED` (xref-dependent and also used by surviving host line 50),
///   4 `XREF-B|WALLS` (xref-dependent, other reference);
/// * blocks: 1 `XREF-A` members [10, 11, 13]; 2 `XREF-A$0$NESTED` member [12]
///   (referenced by INSERT 13 inside block 1); 3 `XREF-B` member [30];
/// * entities: 1 & 2 INSERT block 1 in model space; 20 INSERT block 3; 50 host
///   line on the shared xref layer; 51 host line on HOST.
fn fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "HOST", false, false);
    layer(&mut builder, 2, "XREF-A|WALLS", true, false);
    layer(&mut builder, 3, "XREF-A|SHARED", true, false);
    layer(&mut builder, 4, "XREF-B|WALLS", true, false);
    block(&mut builder, 1, "XREF-A", &[10, 11, 13]);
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
        .insert_entity(insert(13, 2, SpaceId::Block(BlockId(1)), 3))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 4))
        .unwrap();
    builder
        .insert_entity(insert(2, 1, SpaceId::Model, 5))
        .unwrap();
    builder
        .insert_entity(line(30, 4, SpaceId::Block(BlockId(3)), 6))
        .unwrap();
    builder
        .insert_entity(insert(20, 3, SpaceId::Model, 7))
        .unwrap();
    builder
        .insert_entity(line(50, 3, SpaceId::Model, 8))
        .unwrap();
    builder
        .insert_entity(line(51, 1, SpaceId::Model, 9))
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

fn insert_xref(
    app: &mut Application,
    session: &mut SessionState,
    names: &[&str],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefInsert(names.iter().map(|name| name.to_string()).collect()),
        ),
    )
}

fn bind_xref(
    app: &mut Application,
    session: &mut SessionState,
    names: &[&str],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefBind(names.iter().map(|name| name.to_string()).collect()),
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

fn layer_name(drawing: &DrawingDatabase, id: u128) -> String {
    drawing
        .layers()
        .find(|layer| layer.id == LayerId(id))
        .map(|layer| layer.name.clone())
        .unwrap_or_else(|| "<missing>".into())
}

#[test]
fn insert_keeps_block_names_rules_layers_and_references_and_keeps_shared_and_placement_rows() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    assert_eq!(undo_depth(&app), 0);

    let outcome = insert_xref(&mut app, &mut session, &["XREF-A"]).expect("insert");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let changes = outcome.changes.as_ref().expect("a ChangeSet");
    assert!(changes
        .scope
        .tables
        .contains(&TableKind::ExternalReferences));
    assert!(changes.scope.tables.contains(&TableKind::Layers));

    let drawing = db_of(&app);
    assert!(
        drawing.external_reference("XREF-A").is_none(),
        "the inserted reference row is removed"
    );
    assert!(
        drawing.external_reference("XREF-B").is_some(),
        "the other reference stays"
    );
    // Blocks keep their xref namespace names for INSERT; the nested INSERT
    // still reaches the same block id.
    assert_eq!(drawing.block_name(BlockId(1)), Some("XREF-A"));
    assert_eq!(
        drawing.block_name(BlockId(2)),
        Some("XREF-A$0$NESTED"),
        "INSERT keeps the namespaced block name instead of stripping it"
    );
    assert_eq!(drawing.block_name(BlockId(3)), Some("XREF-B"));
    let SemanticGeometry::Insert { block, .. } = &drawing.entity(EntityId(13)).unwrap().geometry
    else {
        panic!("entity 13 stays an INSERT");
    };
    assert_eq!(*block, BlockId(2));
    // Layers keep the namespace with the `|` separator turned into `$0$`;
    // xref_dependent is cleared. Another xref's layer is untouched.
    assert_eq!(layer_name(drawing, 2), "XREF-A$0$WALLS");
    assert_eq!(layer_name(drawing, 3), "XREF-A$0$SHARED");
    assert_eq!(layer_name(drawing, 4), "XREF-B|WALLS");
    assert!(!drawing.layer_attributes(LayerId(2)).xref_dependent);
    assert!(!drawing.layer_attributes(LayerId(3)).xref_dependent);
    assert!(
        drawing.layer_attributes(LayerId(4)).xref_dependent,
        "another xref's layer is untouched"
    );
    assert_eq!(drawing.entity(EntityId(50)).unwrap().layer, LayerId(3));
    assert!(
        drawing
            .layers()
            .filter(|layer| [2u128, 3].contains(&layer.id.0))
            .all(|layer| !layer.name.contains('|') && layer.name.contains("$0$")),
        "the final layer names keep the xref namespace without `|`"
    );
    assert!(
        !drawing
            .layers()
            .any(|layer| [2u128, 3].contains(&layer.id.0) && layer.name == "WALLS"),
        "INSERT never strips the layer to a prefixless local name"
    );
    // Entity rows are unchanged: same ids, same block/layer references.
    for id in [1u128, 2, 10, 11, 12, 13, 20, 30, 50, 51] {
        assert!(drawing.entity(EntityId(id)).is_some(), "entity {id} kept");
    }
    assert_eq!(drawing.entity(EntityId(10)).unwrap().layer, LayerId(2));
    let SemanticGeometry::Insert { block, .. } = &drawing.entity(EntityId(1)).unwrap().geometry
    else {
        panic!("placement stays an INSERT");
    };
    assert_eq!(*block, BlockId(1));

    let inserted = outcome
        .diagnostics
        .iter()
        .find(|entry| entry.code == "xref.inserted")
        .expect("inserted diagnostic");
    assert!(inserted.message.contains("XREF-A"), "{}", inserted.message);
    assert!(
        inserted.message.contains("2 xref-dependent layer"),
        "{}",
        inserted.message
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|entry| entry.code == "xref.insert_shared_layers"),
        "the shared layer is reported"
    );
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|entry| entry.code == "xref.insert_tables_not_bound"),
        "styles/linetypes are not pretended to be inserted"
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.insert_summary"));

    // The report now lists only the surviving reference and names both real
    // write commands.
    let report = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::DashXRef),
                CommandPayload::None,
            ),
        )
        .expect("report");
    assert!(!report
        .diagnostics
        .iter()
        .any(|entry| entry.message.contains("xref 'XREF-A'")));
    assert!(report
        .diagnostics
        .iter()
        .any(|entry| entry.message.contains("xref 'XREF-B'")));
    let summary = report
        .diagnostics
        .iter()
        .find(|entry| entry.code == "-xref.summary")
        .expect("summary");
    assert!(
        summary.message.contains("-XREF INSERT"),
        "{}",
        summary.message
    );
    assert!(
        summary.message.contains("-XREF BIND"),
        "{}",
        summary.message
    );
    assert!(
        !summary.message.contains("NOT IMPLEMENTED"),
        "{}",
        summary.message
    );

    // Reopen persistence.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    assert!(reopened.external_reference("XREF-A").is_none());
    assert_eq!(reopened.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(layer_name(&reopened, 2), "XREF-A$0$WALLS");
    assert_eq!(layer_name(&reopened, 3), "XREF-A$0$SHARED");
    assert!(!reopened.layer_attributes(LayerId(2)).xref_dependent);

    // Undo restores the row and the namespaced names in one step; redo inserts again.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    assert!(restored.external_reference("XREF-A").is_some());
    assert_eq!(restored.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(layer_name(restored, 2), "XREF-A|WALLS");
    assert_eq!(layer_name(restored, 3), "XREF-A|SHARED");
    assert!(restored.layer_attributes(LayerId(2)).xref_dependent);
    assert_eq!(revision(&app), Revision(before.0 + 2));

    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert!(db_of(&app).external_reference("XREF-A").is_none());
    assert_eq!(layer_name(db_of(&app), 2), "XREF-A$0$WALLS");
    assert_eq!(layer_name(db_of(&app), 3), "XREF-A$0$SHARED");
    assert_eq!(revision(&app), Revision(before.0 + 3));
}

/// A host layer already named `XREF-A$0$WALLS`, a host block `NESTED` and one
/// xref `XREF-A` whose namespaced layer/block share the local names.
fn conflict_fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-A$0$WALLS", false, false);
    layer(&mut builder, 2, "XREF-A|WALLS", true, false);
    block(&mut builder, 1, "XREF-A", &[10, 13]);
    block(&mut builder, 2, "XREF-A$0$NESTED", &[12]);
    block(&mut builder, 3, "NESTED", &[30]);
    builder
        .insert_entity(line(10, 2, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(12, 2, SpaceId::Block(BlockId(2)), 1))
        .unwrap();
    builder
        .insert_entity(insert(13, 2, SpaceId::Block(BlockId(1)), 2))
        .unwrap();
    builder
        .insert_entity(line(30, 1, SpaceId::Block(BlockId(3)), 3))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 4))
        .unwrap();
    builder
        .insert_entity(line(40, 1, SpaceId::Model, 5))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(1), 0))
        .unwrap();
    publish(&mut app, builder);
    (app, session)
}

#[test]
fn insert_conflict_suffixes_the_namespaced_layer_and_never_taints_unrelated_block_names() {
    let (mut app, mut session) = conflict_fixture();
    let outcome = insert_xref(&mut app, &mut session, &["XREF-A"]).expect("insert");
    let drawing = db_of(&app);
    assert_eq!(
        drawing.block_name(BlockId(2)),
        Some("XREF-A$0$NESTED"),
        "host block NESTED does not make INSERT strip or suffix the namespaced block"
    );
    assert_eq!(drawing.block_name(BlockId(3)), Some("NESTED"));
    assert_eq!(
        layer_name(drawing, 2),
        "XREF-A$0$WALLS_1",
        "the conflict is resolved by a numeric suffix on the namespaced base"
    );
    assert_eq!(layer_name(drawing, 1), "XREF-A$0$WALLS");
    assert!(drawing.external_reference("XREF-A").is_none());
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.inserted"));
    // The renamed layer id still carries both xref members and surviving host
    // entities, so references follow without rewriting entity rows.
    assert_eq!(drawing.entity(EntityId(10)).unwrap().layer, LayerId(2));
    assert_eq!(drawing.entity(EntityId(40)).unwrap().layer, LayerId(1));
    // Undo restores the namespace and the conflicting host name verbatim.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(db_of(&app).block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(layer_name(db_of(&app), 2), "XREF-A|WALLS");
}

#[test]
fn insert_two_references_in_one_undo_step_and_duplicates_apply_once() {
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-A|PART", true, false);
    layer(&mut builder, 2, "XREF-B|PART", true, false);
    block(&mut builder, 1, "XREF-A", &[10]);
    block(&mut builder, 2, "XREF-A$0$PART", &[11]);
    block(&mut builder, 3, "XREF-B", &[20]);
    block(&mut builder, 4, "XREF-B$0$PART", &[21]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(11, 1, SpaceId::Block(BlockId(2)), 1))
        .unwrap();
    builder
        .insert_entity(line(20, 2, SpaceId::Block(BlockId(3)), 2))
        .unwrap();
    builder
        .insert_entity(line(21, 2, SpaceId::Block(BlockId(4)), 3))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 4))
        .unwrap();
    builder
        .insert_entity(insert(2, 3, SpaceId::Model, 5))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(1), 0))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-B", Some(3), 0))
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    let outcome =
        insert_xref(&mut app, &mut session, &["XREF-A", "XREF-A", "XREF-B"]).expect("insert");
    assert_eq!(revision(&app), Revision(before.0 + 1), "still one revision");
    assert_eq!(undo_depth(&app), 1, "still one undo step");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|entry| entry.code == "xref.inserted")
            .count(),
        2,
        "a duplicate name applies once"
    );
    let drawing = db_of(&app);
    assert_eq!(drawing.external_references().count(), 0);
    assert_eq!(drawing.block_name(BlockId(2)), Some("XREF-A$0$PART"));
    assert_eq!(drawing.block_name(BlockId(4)), Some("XREF-B$0$PART"));
    assert_eq!(layer_name(drawing, 1), "XREF-A$0$PART");
    assert_eq!(layer_name(drawing, 2), "XREF-B$0$PART");
    for layer in drawing.layers() {
        assert!(!layer.name.contains('|'), "no | residue: {}", layer.name);
    }
    for (_, metadata) in drawing.block_metadata_entries() {
        assert!(
            metadata.name == "XREF-A" || metadata.name == "XREF-B" || metadata.name.contains("$0$"),
            "INSERT keeps the namespaced block names: {}",
            metadata.name
        );
    }
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert_eq!(db_of(&app).external_references().count(), 2);
    assert_eq!(db_of(&app).block_name(BlockId(2)), Some("XREF-A$0$PART"));
    assert_eq!(layer_name(db_of(&app), 2), "XREF-B|PART");
}

#[test]
fn insert_refuses_unknown_scoped_cases_with_zero_writes() {
    // Unknown / empty / ambiguous names.
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    for (name, code) in [
        ("NOPE", "xref.insert_unknown"),
        ("", "xref.insert_name_empty"),
    ] {
        let error = insert_xref(&mut app, &mut session, &[name]).expect_err("refused");
        assert!(format!("{error:?}").contains(code), "{name}: {error:?}");
        assert_eq!(revision(&app), before);
        assert_eq!(undo_depth(&app), 0);
        assert_eq!(db_of(&app).external_references().count(), 2);
    }

    // Two case variants resolve ambiguously.
    let (mut app_amb, mut session_amb) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    builder
        .insert_external_reference(reference("Site", None, 0))
        .unwrap();
    builder
        .insert_external_reference(reference("site", None, 0))
        .unwrap();
    publish(&mut app_amb, builder);
    let error = insert_xref(&mut app_amb, &mut session_amb, &["SITE"]).expect_err("ambiguous");
    assert!(
        format!("{error:?}").contains("xref.insert_ambiguous"),
        "{error:?}"
    );
    assert_eq!(db_of(&app_amb).external_references().count(), 2);

    // Nested reference (depth > 0).
    let (mut app_nested, mut session_nested) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "NESTED|WALLS", true, false);
    block(&mut builder, 1, "NESTED", &[10]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("NESTED", Some(1), 1))
        .unwrap();
    publish(&mut app_nested, builder);
    let error = insert_xref(&mut app_nested, &mut session_nested, &["NESTED"]).expect_err("nested");
    assert!(
        format!("{error:?}").contains("xref.insert_nested"),
        "{error:?}"
    );
    assert_eq!(db_of(&app_nested).external_references().count(), 1);
    assert_eq!(layer_name(db_of(&app_nested), 1), "NESTED|WALLS");

    // A nested reference row owned by the target refuses.
    let (mut app_owned, mut session_owned) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-A|WALLS", true, false);
    block(&mut builder, 1, "XREF-A", &[13]);
    block(&mut builder, 2, "XREF-A$0$INNER", &[12]);
    builder
        .insert_entity(line(12, 1, SpaceId::Block(BlockId(2)), 0))
        .unwrap();
    builder
        .insert_entity(insert(13, 2, SpaceId::Block(BlockId(1)), 1))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 2))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(1), 0))
        .unwrap();
    builder
        .insert_external_reference(reference("INNER", Some(2), 1))
        .unwrap();
    publish(&mut app_owned, builder);
    let before_owned = revision(&app_owned);
    let error =
        insert_xref(&mut app_owned, &mut session_owned, &["XREF-A"]).expect_err("owned nested row");
    assert!(
        format!("{error:?}").contains("xref.insert_nested"),
        "{error:?}"
    );
    assert_eq!(revision(&app_owned), before_owned);
    assert_eq!(db_of(&app_owned).external_references().count(), 2);
    assert_eq!(layer_name(db_of(&app_owned), 1), "XREF-A|WALLS");

    // A multi-level namespaced layer name is nested and refuses.
    let (mut app_multi, mut session_multi) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-N|INNER|LAYER", true, false);
    block(&mut builder, 1, "XREF-N", &[10]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-N", Some(1), 0))
        .unwrap();
    publish(&mut app_multi, builder);
    let error = insert_xref(&mut app_multi, &mut session_multi, &["XREF-N"])
        .expect_err("multi-level namespace");
    assert!(
        format!("{error:?}").contains("xref.insert_nested"),
        "{error:?}"
    );
    assert_eq!(layer_name(db_of(&app_multi), 1), "XREF-N|INNER|LAYER");

    // Unloaded reference.
    let (mut app_un, mut session_un) = fixture();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-U|WALLS", true, false);
    block(&mut builder, 1, "XREF-U", &[10]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    let mut row = reference("XREF-U", Some(1), 0);
    row.status = ExternalReferenceStatus::Unloaded;
    builder.insert_external_reference(row).unwrap();
    publish(&mut app_un, builder);
    let before_un = revision(&app_un);
    let error = insert_xref(&mut app_un, &mut session_un, &["XREF-U"]).expect_err("unloaded");
    assert!(
        format!("{error:?}").contains("xref.insert_not_loaded"),
        "{error:?}"
    );
    assert_eq!(revision(&app_un), before_un);
    assert!(db_of(&app_un).external_reference("XREF-U").is_some());
    assert_eq!(layer_name(db_of(&app_un), 1), "XREF-U|WALLS");

    // Missing provenance block and a shared block with another direct reference.
    let (mut app_blk, mut session_blk) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    builder
        .insert_external_reference(reference("NOBLOCK", None, 0))
        .unwrap();
    block(&mut builder, 1, "SHARED", &[10]);
    builder
        .insert_external_reference(reference("XREF-A", Some(1), 0))
        .unwrap();
    builder
        .insert_external_reference(reference("OTHER", Some(1), 0))
        .unwrap();
    builder
        .insert_entity(line(10, 0, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    publish(&mut app_blk, builder);
    let error =
        insert_xref(&mut app_blk, &mut session_blk, &["NOBLOCK"]).expect_err("block missing");
    assert!(
        format!("{error:?}").contains("xref.insert_block_missing"),
        "{error:?}"
    );
    let error = insert_xref(&mut app_blk, &mut session_blk, &["XREF-A"]).expect_err("in use");
    assert!(
        format!("{error:?}").contains("xref.insert_in_use"),
        "{error:?}"
    );
    assert_eq!(db_of(&app_blk).external_references().count(), 3);
}

#[test]
fn insert_refuses_dynamic_opaque_locked_and_unresolved_symbols_with_zero_writes() {
    // Dynamic block descriptor on an owned namespaced block.
    let (mut app_dyn, mut session_dyn) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-D|WALLS", true, false);
    block(&mut builder, 1, "XREF-D", &[10]);
    block(&mut builder, 2, "XREF-D$0$DYN", &[11]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(11, 1, SpaceId::Block(BlockId(2)), 1))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 2))
        .unwrap();
    builder
        .set_block_dynamic_visibility(
            BlockId(2),
            DynamicBlockVisibility {
                member_entities: Vec::new(),
                states: Vec::new(),
                active_state: None,
            },
        )
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-D", Some(1), 0))
        .unwrap();
    publish(&mut app_dyn, builder);
    let before = revision(&app_dyn);
    let error = insert_xref(&mut app_dyn, &mut session_dyn, &["XREF-D"]).expect_err("dynamic");
    assert!(
        format!("{error:?}").contains("xref.insert_dynamic_block"),
        "{error:?}"
    );
    assert_eq!(revision(&app_dyn), before);
    assert_eq!(layer_name(db_of(&app_dyn), 1), "XREF-D|WALLS");

    // Opaque/proxy member entity.
    let (mut app_op, mut session_op) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-O|WALLS", true, false);
    block(&mut builder, 1, "XREF-O", &[10]);
    let mut opaque = line(10, 1, SpaceId::Block(BlockId(1)), 0);
    opaque.object.type_key = "AcDbOpaque".into();
    opaque.geometry = SemanticGeometry::Opaque {
        type_key: "AcDbOpaque".into(),
        version: 1,
        payload: vec![1, 2, 3],
    };
    builder.insert_entity(opaque).unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-O", Some(1), 0))
        .unwrap();
    publish(&mut app_op, builder);
    let before = revision(&app_op);
    let error = insert_xref(&mut app_op, &mut session_op, &["XREF-O"]).expect_err("opaque");
    assert!(
        format!("{error:?}").contains("xref.insert_opaque"),
        "{error:?}"
    );
    assert_eq!(revision(&app_op), before);
    assert!(db_of(&app_op).external_reference("XREF-O").is_some());

    // Locked xref-dependent layer.
    let (mut app_lock, mut session_lock) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-L|WALLS", true, true);
    block(&mut builder, 1, "XREF-L", &[10]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-L", Some(1), 0))
        .unwrap();
    publish(&mut app_lock, builder);
    let before = revision(&app_lock);
    let error = insert_xref(&mut app_lock, &mut session_lock, &["XREF-L"]).expect_err("locked");
    assert!(
        format!("{error:?}").contains("xref.insert_locked"),
        "{error:?}"
    );
    assert_eq!(revision(&app_lock), before);
    assert_eq!(layer_name(db_of(&app_lock), 1), "XREF-L|WALLS");

    // Unresolved text style on a member entity.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-S|TEXT", true, false);
    block(&mut builder, 1, "XREF-S", &[10]);
    let mut text = line(10, 1, SpaceId::Block(BlockId(1)), 0);
    text.object.type_key = "AcDbText".into();
    text.geometry = SemanticGeometry::Text {
        text: "XREF TEXT".into(),
        position: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        style: cad_domain::StyleId(7),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: cad_domain::TextAlignH::Left,
        v_align: cad_domain::TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    };
    builder.insert_entity(text).unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-S", Some(1), 0))
        .unwrap();
    publish(&mut app_lock, builder);
    let before = revision(&app_lock);
    let error = insert_xref(&mut app_lock, &mut session_lock, &["XREF-S"]).expect_err("style");
    assert!(
        format!("{error:?}").contains("xref.insert_unresolved_style"),
        "{error:?}"
    );
    assert_eq!(revision(&app_lock), before);
    assert!(db_of(&app_lock).external_reference("XREF-S").is_some());

    // The same text member inserts once the style row resolves; the style row
    // itself is shared, not renamed (reported).
    let (mut app_ok, mut session_ok) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-S|TEXT", true, false);
    block(&mut builder, 1, "XREF-S", &[10]);
    let mut text = line(10, 1, SpaceId::Block(BlockId(1)), 0);
    text.object.type_key = "AcDbText".into();
    text.geometry = SemanticGeometry::Text {
        text: "XREF TEXT".into(),
        position: Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        style: cad_domain::StyleId(7),
        height: 2.5,
        rotation: 0.0,
        font: None,
        h_align: cad_domain::TextAlignH::Left,
        v_align: cad_domain::TextAlignV::Baseline,
        wrap_width: None,
        width_factor: 1.0,
        line_spacing: cad_domain::TextLineSpacing::default(),
        mirrored: false,
    };
    builder.insert_entity(text).unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_style(Style {
            id: cad_domain::StyleId(7),
            name: "HOST-STYLE".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-S", Some(1), 0))
        .unwrap();
    publish(&mut app_ok, builder);
    let outcome = insert_xref(&mut app_ok, &mut session_ok, &["XREF-S"]).expect("resolved style");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.insert_tables_not_bound"));
    assert_eq!(layer_name(db_of(&app_ok), 1), "XREF-S$0$TEXT");
    assert_eq!(
        db_of(&app_ok).styles().count(),
        1,
        "the shared host style row is neither renamed nor duplicated"
    );

    // Unresolved linetype on an owned xref layer.
    let (mut app_lt, mut session_lt) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 1, "XREF-T|WALLS", true, false);
    let mut attributes = LayerAttributes::default();
    attributes.xref_dependent = true;
    attributes.linetype = "MISSING-DASH".into();
    builder
        .set_layer_attributes(LayerId(1), attributes)
        .unwrap();
    block(&mut builder, 1, "XREF-T", &[10]);
    builder
        .insert_entity(line(10, 1, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-T", Some(1), 0))
        .unwrap();
    publish(&mut app_lt, builder);
    let before = revision(&app_lt);
    let error = insert_xref(&mut app_lt, &mut session_lt, &["XREF-T"]).expect_err("linetype");
    assert!(
        format!("{error:?}").contains("xref.insert_unresolved_linetype"),
        "{error:?}"
    );
    assert_eq!(revision(&app_lt), before);
    assert_eq!(layer_name(db_of(&app_lt), 1), "XREF-T|WALLS");
}

#[test]
fn insert_rolls_back_the_whole_line_when_a_later_name_is_refused_and_refuses_viewer() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let error = insert_xref(&mut app, &mut session, &["XREF-A", "NOPE"]).expect_err("refused");
    assert!(
        format!("{error:?}").contains("xref.insert_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(db_of(&app).external_references().count(), 2);
    assert_eq!(layer_name(db_of(&app), 2), "XREF-A|WALLS");

    session.switch_mode(AppMode::Viewer).expect("Viewer");
    let error =
        insert_xref(&mut app, &mut session, &["XREF-A"]).expect_err("Viewer refuses insert");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).external_reference("XREF-A").is_some());
}

#[test]
fn bind_on_the_same_fixture_still_strips_to_local_names() {
    let (mut app, mut session) = fixture();
    let outcome = bind_xref(&mut app, &mut session, &["XREF-A"]).expect("bind");
    let drawing = db_of(&app);
    assert_eq!(drawing.block_name(BlockId(2)), Some("NESTED"));
    assert_eq!(layer_name(drawing, 2), "WALLS");
    assert_eq!(layer_name(drawing, 3), "SHARED");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.bound"));
    assert!(drawing.external_reference("XREF-A").is_none());
}
