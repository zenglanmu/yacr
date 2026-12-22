//! `-XREF DETACH <name...>` contracts: runtime external-reference detach.
//!
//! Detach is the one post-import xref write. It cascades the INSERT instances,
//! the xref-owned block definitions (including the namespaced
//! `<name>$0$...` blocks the splice created), the xref-dependent layers no
//! surviving row uses, and the xref metadata rows — all in **one revision /
//! one ChangeSet / one undo step**. Shared host layers stay, locked layers and
//! nested references refuse with zero writes, and undo/redo plus a snapshot
//! reopen restore the exact pre-detach state.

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

/// The main detach fixture:
///
/// * layer 0 `0` (host default), layer 1 `HOST` (host, not xref-dependent);
/// * layer 2 `XREF-A|WALLS` (xref-dependent, used only by XREF-A members);
/// * layer 3 `XREF-A|SHARED` (xref-dependent, also used by surviving host line 50);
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

fn detach(
    app: &mut Application,
    session: &mut SessionState,
    names: &[&str],
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefDetach(names.iter().map(|name| name.to_string()).collect()),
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
fn detach_cascades_instances_owned_blocks_and_xref_layers_but_keeps_shared_rows() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    assert_eq!(undo_depth(&app), 0);

    let outcome = detach(&mut app, &mut session, &["XREF-A"]).expect("detach");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(outcome.changes.is_some());
    let changes = outcome.changes.as_ref().unwrap();
    assert!(changes
        .scope
        .tables
        .contains(&TableKind::ExternalReferences));
    assert!(changes.scope.tables.contains(&TableKind::Blocks));
    assert!(changes.scope.tables.contains(&TableKind::Layers));
    for id in [1u128, 2, 10, 11, 12] {
        assert!(
            changes
                .changes
                .iter()
                .any(|change| matches!(change, cad_db::ObjectChange::Delete(ObjectId(found)) if *found == id)),
            "entity {id} is deleted in the change set: {:?}",
            changes.changes
        );
    }

    let drawing = db_of(&app);
    assert!(drawing.external_reference("XREF-A").is_none());
    assert!(
        drawing.external_reference("XREF-B").is_some(),
        "XREF-B is untouched"
    );
    assert!(drawing.block(BlockId(1)).is_none(), "xref block removed");
    assert!(
        drawing.block(BlockId(2)).is_none(),
        "namespaced nested block removed"
    );
    assert!(drawing.block(BlockId(3)).is_some(), "XREF-B block kept");
    for id in [1u128, 2, 10, 11, 12, 50, 51, 20, 30] {
        let present = drawing.entity(EntityId(id)).is_some();
        assert_eq!(
            present,
            ![1u128, 2, 10, 11, 12].contains(&id),
            "entity {id} presence after detach"
        );
    }
    assert!(
        drawing.layers().all(|layer| layer.name != "XREF-A|WALLS"),
        "the owned xref-dependent layer is removed"
    );
    assert!(
        drawing.layers().any(|layer| layer.name == "XREF-A|SHARED"),
        "a shared xref-dependent layer with a surviving user is kept"
    );
    assert!(
        drawing.layers().any(|layer| layer.name == "HOST"),
        "a host layer is never deleted"
    );
    assert!(
        drawing.layers().any(|layer| layer.name == "XREF-B|WALLS"),
        "another xref's layer is untouched"
    );

    let detached = outcome
        .diagnostics
        .iter()
        .find(|entry| entry.code == "xref.detached")
        .expect("detached report row");
    assert!(detached.message.contains("XREF-A"), "{}", detached.message);
    assert!(
        detached.message.contains("2 INSERT"),
        "{}",
        detached.message
    );
    assert!(
        detached.message.contains("1 xref-dependent layer"),
        "{}",
        detached.message
    );
    assert!(outcome
        .diagnostics
        .iter()
        .any(|entry| entry.code == "xref.detach_summary"));

    // The bare report now lists only the surviving reference.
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

    // Persistence: the detached state is what a reopen decodes.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    assert!(reopened.external_reference("XREF-A").is_none());
    assert!(reopened.block(BlockId(1)).is_none());
    assert!(reopened.entity(EntityId(1)).is_none());
    assert!(reopened.layers().all(|layer| layer.name != "XREF-A|WALLS"));
    assert!(reopened.external_reference("XREF-B").is_some());

    // Undo restores the whole cascade in one step; redo removes it again.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    assert!(restored.external_reference("XREF-A").is_some());
    assert!(restored.block(BlockId(1)).is_some());
    assert!(restored.block(BlockId(2)).is_some());
    for id in [1u128, 2, 10, 11, 12] {
        assert!(
            restored.entity(EntityId(id)).is_some(),
            "undo restores entity {id}"
        );
    }
    assert!(restored.layers().any(|layer| layer.name == "XREF-A|WALLS"));
    assert_eq!(revision(&app), Revision(before.0 + 2));

    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    assert!(db_of(&app).external_reference("XREF-A").is_none());
    assert!(db_of(&app).block(BlockId(1)).is_none());
    assert_eq!(revision(&app), Revision(before.0 + 3));
}

#[test]
fn detach_refuses_unknown_nested_locked_and_ambiguous_names_with_zero_writes() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let error = detach(&mut app, &mut session, &["NOPE"]).expect_err("unknown");
    assert!(
        format!("{error:?}").contains("xref.detach_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);

    // Nested reference (depth > 0) refuses by name and writes nothing.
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
    let error = detach(&mut app2, &mut session2, &["NESTED"]).expect_err("nested");
    assert!(
        format!("{error:?}").contains("xref.detach_nested"),
        "{error:?}"
    );
    assert_eq!(revision(&app2), before2);
    assert!(db_of(&app2).external_reference("NESTED").is_some());
    assert!(db_of(&app2).block(BlockId(1)).is_some());

    // A locked xref-dependent layer refuses the whole detach.
    let (mut app3, mut session3) = application_with_document();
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
    publish(&mut app3, builder);
    let before3 = revision(&app3);
    let error = detach(&mut app3, &mut session3, &["LOCKED-A"]).expect_err("locked");
    assert!(
        format!("{error:?}").contains("xref.detach_locked"),
        "{error:?}"
    );
    assert_eq!(revision(&app3), before3);
    assert_eq!(undo_depth(&app3), 0);
    assert!(db_of(&app3).external_reference("LOCKED-A").is_some());
    assert!(db_of(&app3).block(BlockId(1)).is_some());
    assert!(db_of(&app3)
        .layers()
        .any(|layer| layer.name == "LOCKED-A|WALLS"));

    // Two references whose names differ only by case: spelling the shared
    // case-insensitive form is ambiguous.
    let (mut app4, mut session4) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    builder
        .insert_external_reference(reference("Site", None, 0))
        .unwrap();
    builder
        .insert_external_reference(reference("site", None, 0))
        .unwrap();
    publish(&mut app4, builder);
    let before4 = revision(&app4);
    let error = detach(&mut app4, &mut session4, &["SITE"]).expect_err("ambiguous");
    assert!(
        format!("{error:?}").contains("xref.detach_ambiguous"),
        "{error:?}"
    );
    assert_eq!(revision(&app4), before4);
    assert_eq!(db_of(&app4).external_references().count(), 2);
}

#[test]
fn detach_accepts_duplicates_and_multiple_names_in_one_undo_step() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    let outcome = detach(&mut app, &mut session, &["XREF-A", "XREF-A"]).expect("duplicate names");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|entry| entry.code == "xref.detached")
            .count(),
        1,
        "a duplicate name is applied once"
    );
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    assert!(db_of(&app).external_reference("XREF-A").is_some());

    // Two different references in one typed line: one transaction, one undo.
    let before = revision(&app);
    let depth = undo_depth(&app);
    let outcome = detach(&mut app, &mut session, &["XREF-A", "XREF-B"]).expect("two names");
    assert_eq!(revision(&app), Revision(before.0 + 1), "still one revision");
    assert_eq!(undo_depth(&app), depth + 1, "still one undo step");
    assert_eq!(
        outcome
            .diagnostics
            .iter()
            .filter(|entry| entry.code == "xref.detached")
            .count(),
        2
    );
    let drawing = db_of(&app);
    assert_eq!(drawing.external_references().count(), 0);
    for id in [1u128, 2, 10, 11, 12, 20, 30] {
        assert!(drawing.entity(EntityId(id)).is_none(), "entity {id}");
    }
    assert!(drawing.entity(EntityId(50)).is_some(), "host line survives");
    assert!(drawing.entity(EntityId(51)).is_some(), "host line survives");
    assert!(drawing.layers().any(|layer| layer.name == "XREF-A|SHARED"));
    assert!(!drawing.layers().any(|layer| layer.name == "XREF-B|WALLS"));
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let restored = db_of(&app);
    assert_eq!(restored.external_references().count(), 2);
    for id in [1u128, 2, 10, 11, 12, 20, 30] {
        assert!(
            restored.entity(EntityId(id)).is_some(),
            "undo restores entity {id}"
        );
    }
    assert!(restored.layers().any(|layer| layer.name == "XREF-B|WALLS"));
}

#[test]
fn detach_refuses_viewer_mode_and_a_second_name_rolls_back_the_first() {
    let (mut app, mut session) = fixture();
    let before = revision(&app);
    // A refused name in the same invocation refuses the whole line: the first
    // (valid) name is not detached.
    let error =
        detach(&mut app, &mut session, &["XREF-A", "NOPE"]).expect_err("one bad name refuses all");
    assert!(
        format!("{error:?}").contains("xref.detach_unknown"),
        "{error:?}"
    );
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(db_of(&app).external_references().count(), 2);
    assert!(db_of(&app).block(BlockId(1)).is_some());

    session.switch_mode(AppMode::Viewer).expect("Viewer");
    let error = detach(&mut app, &mut session, &["XREF-A"]).expect_err("Viewer refuses detach");
    assert!(matches!(error, CadError::PermissionDenied), "{error:?}");
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).external_reference("XREF-A").is_some());
}
