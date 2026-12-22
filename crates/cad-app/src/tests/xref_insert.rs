//! `-XREF INSERT <name...>` contracts: insert a loaded directly attached
//! external reference's symbols with the xref name stripped.
//!
//! One invocation is **one revision / one ChangeSet / one undo step**.
//! `<prefix>$0$<block>` becomes `<block>` and `<prefix>|<name>` becomes
//! `<name>`. When a local object with the same name exists, no name incrementing
//! happens: it is reused as is (layers keep their local id, layers' entity
//! references are retargeted, blocks keep their local row and INSERT references
//! are retargeted while the owned block's member entities are dropped with its
//! row). The external-reference row is removed. Undo/redo and a snapshot reopen
//! restore the exact pre-insert state. Refusal cases live in
//! `xref_insert_refusals.rs`.

use super::*;
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes, TableKind,
};
use cad_domain::DocumentIdentity;

pub(super) fn revision(app: &Application) -> Revision {
    app.workspace.documents[&DocumentId(1)].drawing.revision()
}

pub(super) fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

pub(super) fn db_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

pub(super) fn line(id: u128, layer: u128, space: SpaceId, order: i64) -> DbEntity {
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

pub(super) fn insert(id: u128, block: u128, space: SpaceId, order: i64) -> DbEntity {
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

pub(super) fn reference(name: &str, block: Option<u128>, depth: u32) -> ExternalReference {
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

pub(super) fn layer(
    builder: &mut DrawingDatabaseBuilder,
    id: u128,
    name: &str,
    xref: bool,
    locked: bool,
) {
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

pub(super) fn block(builder: &mut DrawingDatabaseBuilder, id: u128, name: &str, members: &[u128]) {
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

pub(super) fn publish(app: &mut Application, builder: DrawingDatabaseBuilder) {
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(builder.finish().expect("valid fixture"));
}

/// The main insert fixture:
///
/// * layers: 0 `0`, 1 `HOST`, 2 `XREF-A|WALLS` (xref-dependent), 3
///   `XREF-A|SHARED` (xref-dependent and also used by surviving host line 50),
///   4 `XREF-B|WALLS` (xref-dependent, other reference);
/// * blocks: 1 `XREF-A` members [10, 11, 13]; 2 `XREF-A$0$NESTED` member [12]
///   (referenced by INSERT 13 inside block 1); 3 `XREF-B` member [30];
/// * entities: 1 & 2 INSERT block 1 in model space; 20 INSERT block 3; 50 host
///   line on the shared xref layer; 51 host line on HOST.
pub(super) fn fixture() -> (Application, SessionState) {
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

pub(super) fn insert_xref(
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

pub(super) fn snapshot_of(app: &Application) -> DocumentSnapshot {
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

pub(super) fn layer_name(drawing: &DrawingDatabase, id: u128) -> String {
    drawing
        .layers()
        .find(|layer| layer.id == LayerId(id))
        .map(|layer| layer.name.clone())
        .unwrap_or_else(|| "<missing>".into())
}

#[test]
fn insert_strips_block_and_layer_names_keeps_shared_and_placement_rows_and_persists() {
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
    assert!(changes.scope.tables.contains(&TableKind::Blocks));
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
    // Blocks are stripped to local names; the nested INSERT still reaches the
    // same block id.
    assert_eq!(drawing.block_name(BlockId(1)), Some("XREF-A"));
    assert_eq!(
        drawing.block_name(BlockId(2)),
        Some("NESTED"),
        "INSERT strips `<prefix>$0$<block>` to `<block>`"
    );
    assert_eq!(drawing.block_name(BlockId(3)), Some("XREF-B"));
    let SemanticGeometry::Insert { block, .. } = &drawing.entity(EntityId(13)).unwrap().geometry
    else {
        panic!("entity 13 stays an INSERT");
    };
    assert_eq!(*block, BlockId(2));
    // Layers are stripped to local names; xref_dependent is cleared. Another
    // xref's layer is untouched.
    assert_eq!(layer_name(drawing, 2), "WALLS");
    assert_eq!(layer_name(drawing, 3), "SHARED");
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
            .all(|layer| !layer.name.contains('|') && !layer.name.contains("$0$")),
        "the final layer names have no xref namespace"
    );
    // Entity rows keep their ids and block/layer references (renames kept ids).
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
        inserted.message.contains("1 namespaced block"),
        "{}",
        inserted.message
    );
    assert!(
        inserted.message.contains("2 xref-dependent layer"),
        "{}",
        inserted.message
    );
    assert!(
        inserted
            .message
            .contains("0 merged into existing local block"),
        "{}",
        inserted.message
    );
    assert!(
        inserted
            .message
            .contains("0 merged into existing local layer"),
        "{}",
        inserted.message
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.insert_shared_layers"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.insert_tables_not_bound"));
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.insert_summary"));

    // The report lists only the surviving reference and names both write forms.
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
    assert_eq!(reopened.block_name(BlockId(2)), Some("NESTED"));
    assert_eq!(layer_name(&reopened, 2), "WALLS");
    assert_eq!(layer_name(&reopened, 3), "SHARED");
    assert!(!reopened.layer_attributes(LayerId(2)).xref_dependent);

    // Undo restores the row and the namespaced names in one step; redo inserts
    // again.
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
    assert_eq!(db_of(&app).block_name(BlockId(2)), Some("NESTED"));
    assert_eq!(layer_name(db_of(&app), 2), "WALLS");
    assert_eq!(layer_name(db_of(&app), 3), "SHARED");
    assert_eq!(revision(&app), Revision(before.0 + 3));
}

/// A local invisible layer `WALLS`, a local block `NESTED`, and one xref
/// `XREF-A` whose stripped layer/block names collide with those local objects.
/// A surviving host line 40 uses the owned xref-dependent layer too.
fn conflict_fixture() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    builder
        .insert_layer(Layer {
            id: LayerId(1),
            name: "WALLS".into(),
            visible: false,
        })
        .unwrap();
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
        .insert_entity(line(40, 2, SpaceId::Model, 5))
        .unwrap();
    builder
        .insert_external_reference(reference("XREF-A", Some(1), 0))
        .unwrap();
    publish(&mut app, builder);
    (app, session)
}

#[test]
fn insert_reuses_same_name_local_layer_and_block_without_incrementing_and_adopts_them() {
    let (mut app, mut session) = conflict_fixture();
    let before = revision(&app);
    let outcome = insert_xref(&mut app, &mut session, &["XREF-A"]).expect("insert");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    let drawing = db_of(&app);

    // Local layer `WALLS` wins: its id and properties stay, the owned layer
    // row is gone, and every entity on the owned layer points at the local id.
    assert_eq!(layer_name(drawing, 1), "WALLS");
    let local_layer = drawing
        .layers()
        .find(|layer| layer.id == LayerId(1))
        .expect("local layer kept");
    assert!(!local_layer.visible, "the local layer keeps its properties");
    assert!(
        drawing.layers().all(|layer| layer.id != LayerId(2)),
        "the merged xref layer row is removed"
    );
    assert!(
        drawing.layers().all(|layer| !layer.name.contains('|')),
        "no `|` residue survives"
    );
    assert_eq!(drawing.entity(EntityId(10)).unwrap().layer, LayerId(1));
    assert_eq!(drawing.entity(EntityId(40)).unwrap().layer, LayerId(1));

    // Local block `NESTED` wins (no `$1$` increment): its row stays, the owned
    // block row and its member entity are gone, and the nested INSERT now
    // points at the local block id.
    assert_eq!(drawing.block_name(BlockId(3)), Some("NESTED"));
    assert!(
        drawing.block_name(BlockId(2)).is_none(),
        "the merged xref block row is removed"
    );
    assert!(
        drawing
            .block_metadata_entries()
            .all(|(_, metadata)| metadata.name != "XREF-A$0$NESTED"
                && !metadata.name.contains("$1$")),
        "no incremented or namespaced duplicate block name is invented"
    );
    assert!(
        drawing.entity(EntityId(12)).is_none(),
        "the merged block's member entity is dropped with the row"
    );
    let SemanticGeometry::Insert { block, .. } = &drawing.entity(EntityId(13)).unwrap().geometry
    else {
        panic!("entity 13 stays an INSERT");
    };
    assert_eq!(
        *block,
        BlockId(3),
        "the nested INSERT is retargeted to the local block"
    );
    assert!(drawing.external_reference("XREF-A").is_none());

    let inserted = outcome
        .diagnostics
        .iter()
        .find(|entry| entry.code == "xref.inserted")
        .expect("inserted diagnostic");
    assert!(
        inserted
            .message
            .contains("1 merged into existing local block"),
        "{}",
        inserted.message
    );
    assert!(
        inserted
            .message
            .contains("1 merged into existing local layer"),
        "{}",
        inserted.message
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.insert_shared_layers"));

    // Undo restores the owned rows, the dropped member entity and every
    // retargeted reference in one step.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    assert!(restored.external_reference("XREF-A").is_some());
    assert_eq!(restored.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert!(restored.entity(EntityId(12)).is_some());
    assert_eq!(layer_name(restored, 2), "XREF-A|WALLS");
    assert!(restored.layer_attributes(LayerId(2)).xref_dependent);
    assert_eq!(restored.entity(EntityId(10)).unwrap().layer, LayerId(2));
    assert_eq!(restored.entity(EntityId(40)).unwrap().layer, LayerId(2));
    assert_eq!(restored.entity(EntityId(12)).unwrap().layer, LayerId(2));
    let SemanticGeometry::Insert { block, .. } = &restored.entity(EntityId(13)).unwrap().geometry
    else {
        panic!("entity 13 stays an INSERT");
    };
    assert_eq!(*block, BlockId(2));
    assert!(
        !restored
            .layers()
            .find(|layer| layer.id == LayerId(1))
            .unwrap()
            .visible,
        "undo leaves the local layer untouched"
    );
    assert_eq!(revision(&app), Revision(before.0 + 2));
}

#[test]
fn insert_two_references_in_one_undo_step_reuses_the_earlier_local_objects_and_duplicates_apply_once(
) {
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
    assert!(outcome.diagnostics.iter().any(|entry| {
        entry.code == "xref.inserted"
            && entry.message.contains("1 merged into existing local block")
            && entry.message.contains("1 merged into existing local layer")
    }));
    let drawing = db_of(&app);
    assert_eq!(drawing.external_references().count(), 0);
    assert_eq!(drawing.block_name(BlockId(1)), Some("XREF-A"));
    assert_eq!(drawing.block_name(BlockId(2)), Some("PART"));
    assert_eq!(drawing.block_name(BlockId(3)), Some("XREF-B"));
    assert!(
        drawing.block_name(BlockId(4)).is_none(),
        "the second reference's same-name block merges into the first local block"
    );
    assert!(
        drawing.layers().all(|layer| layer.id != LayerId(2)),
        "the second reference's same-name layer merges into the first local layer"
    );
    assert_eq!(layer_name(drawing, 1), "PART");
    assert!(drawing.layers().all(|layer| !layer.name.contains('|')));
    assert!(
        drawing
            .block_metadata_entries()
            .all(|(_, metadata)| metadata.name != "XREF-B$0$PART"
                && !metadata.name.contains("$0$PART_1")),
        "no incremented duplicate block name"
    );
    assert!(drawing.entity(EntityId(21)).is_none());
    assert_eq!(drawing.entity(EntityId(20)).unwrap().layer, LayerId(1));
    assert!(drawing.entity(EntityId(10)).is_some());
    assert!(drawing.entity(EntityId(11)).is_some());
    let SemanticGeometry::Insert { block, .. } = &drawing.entity(EntityId(2)).unwrap().geometry
    else {
        panic!("placement stays an INSERT");
    };
    assert_eq!(*block, BlockId(3));

    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    assert_eq!(restored.external_references().count(), 2);
    assert_eq!(restored.block_name(BlockId(2)), Some("XREF-A$0$PART"));
    assert_eq!(restored.block_name(BlockId(4)), Some("XREF-B$0$PART"));
    assert_eq!(layer_name(restored, 1), "XREF-A|PART");
    assert_eq!(layer_name(restored, 2), "XREF-B|PART");
    assert!(restored.entity(EntityId(21)).is_some());
    assert_eq!(restored.entity(EntityId(20)).unwrap().layer, LayerId(2));
}

#[test]
fn bind_on_the_same_fixture_keeps_the_namespace_names() {
    let (mut app, mut session) = fixture();
    let outcome = bind_xref(&mut app, &mut session, &["XREF-A"]).expect("bind");
    let drawing = db_of(&app);
    assert_eq!(drawing.block_name(BlockId(2)), Some("XREF-A$0$NESTED"));
    assert_eq!(layer_name(drawing, 2), "XREF-A$0$WALLS");
    assert_eq!(layer_name(drawing, 3), "XREF-A$0$SHARED");
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.bound"));
    assert!(drawing.external_reference("XREF-A").is_none());
}
