//! `ADCINSERT <path> BLOCK <name> REDEFINE` contracts.
//!
//! The target drawing owns a block `TITLE` (id 2) with one old member line and a
//! model-space INSERT that references it. The source DXF carries a block
//! `Title` (different spelling, same name case-insensitively) with a line, a
//! TEXT on style `NOTES`, and an INSERT of the nested block `INNER`, all on
//! layer `WALLS` with linetype `DASHED`, with a non-zero base point.
//!
//! Redefine keeps the target `BlockId` and stored name, replaces the members
//! (fresh entity ids in `SpaceId::Block(target)`), remaps the nested block and
//! style, updates the base point, copies missing dependencies and leaves the
//! existing model-space INSERT pointing at the same block id — all in one
//! revision / ChangeSet / undo step, with save/reopen and undo/redo evidence.

use super::*;
use crate::{
    DesignCenterFileError, DesignCenterFileSource, DesignCenterInsertCommand, ExtendedCommandId,
};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    DynamicBlockVisibility, Layer, TableKind,
};
use cad_domain::{
    BlockId, DocumentIdentity, EntityId, LayerId, ObjectId, Revision, SemanticGeometry, SpaceId,
    Transform3,
};
use std::path::Path;
use std::sync::Arc;

/// Source DXF parameterised by the top block name, nested block name and the
/// top block's base point.
fn source_dxf(top: &str, nested: &str, base_x: f64, base_y: f64) -> Vec<u8> {
    format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n\
         0\nTABLE\n2\nLTYPE\n5\n5\n100\nAcDbSymbolTable\n70\n1\n\
         0\nLTYPE\n5\n14\n100\nAcDbSymbolTableRecord\n100\nAcDbLinetypeTableRecord\n2\nDASHED\n70\n0\n3\nDashed\n72\n65\n73\n2\n40\n0.75\n49\n0.5\n74\n0\n49\n-0.25\n74\n0\n\
         0\nENDTAB\n\
         0\nTABLE\n2\nLAYER\n5\n2\n100\nAcDbSymbolTable\n70\n2\n\
         0\nLAYER\n5\n10\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\n0\n70\n0\n62\n7\n6\nContinuous\n\
         0\nLAYER\n5\n11\n100\nAcDbSymbolTableRecord\n100\nAcDbLayerTableRecord\n2\nWALLS\n70\n0\n62\n1\n6\nDASHED\n\
         0\nENDTAB\n\
         0\nTABLE\n2\nSTYLE\n5\n3\n100\nAcDbSymbolTable\n70\n1\n\
         0\nSTYLE\n5\n12\n100\nAcDbSymbolTableRecord\n100\nAcDbTextStyleTableRecord\n2\nNOTES\n70\n0\n40\n0.0\n41\n1.0\n50\n0.0\n71\n0\n3\ntxt.shx\n4\n\n\
         0\nENDTAB\n\
         0\nTABLE\n2\nBLOCK_RECORD\n5\n1\n100\nAcDbSymbolTable\n70\n3\n\
         0\nBLOCK_RECORD\n5\n1F\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n70\n0\n\
         0\nBLOCK_RECORD\n5\n30\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n{nested}\n70\n0\n\
         0\nBLOCK_RECORD\n5\n40\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n{top}\n70\n0\n\
         0\nENDTAB\n0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n\
         0\nBLOCK\n5\n31\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\n{nested}\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\n{nested}\n1\n\n\
         0\nLINE\n5\n32\n100\nAcDbEntity\n8\nWALLS\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n1.0\n21\n0.0\n31\n0.0\n\
         0\nENDBLK\n5\n33\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n\
         0\nBLOCK\n5\n41\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\n{top}\n70\n0\n10\n{base_x}\n20\n{base_y}\n30\n0.0\n3\n{top}\n1\n\n\
         0\nLINE\n5\n42\n100\nAcDbEntity\n8\nWALLS\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n2.0\n21\n0.0\n31\n0.0\n\
         0\nTEXT\n5\n43\n100\nAcDbEntity\n8\nWALLS\n100\nAcDbText\n10\n0.0\n20\n0.0\n30\n0.0\n40\n1.0\n1\nTITLE\n7\nNOTES\n\
         0\nINSERT\n5\n44\n100\nAcDbEntity\n8\nWALLS\n100\nAcDbBlockReference\n2\n{nested}\n10\n1.0\n20\n1.0\n30\n0.0\n\
         0\nENDBLK\n5\n45\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n\
         0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n"
    )
    .into_bytes()
}

struct MemorySource {
    bytes: Vec<u8>,
}

impl DesignCenterFileSource for MemorySource {
    fn read(
        &self,
        _path: &Path,
        max_bytes: u64,
    ) -> Result<Option<Arc<[u8]>>, DesignCenterFileError> {
        if self.bytes.len() as u64 > max_bytes {
            return Err(DesignCenterFileError::TooLarge {
                size: self.bytes.len() as u64,
                limit: max_bytes,
            });
        }
        Ok(Some(Arc::from(self.bytes.clone().into_boxed_slice())))
    }
}

fn source_with(source_dxf: Vec<u8>) -> Option<Arc<dyn DesignCenterFileSource>> {
    Some(Arc::new(MemorySource { bytes: source_dxf }))
}

fn payload(
    name: &str,
    redefine: bool,
    source: Option<Arc<dyn DesignCenterFileSource>>,
) -> CommandPayload {
    CommandPayload::DesignCenterInsert(DesignCenterInsertCommand {
        path: "/work/drawings/plan.dxf".to_string(),
        kind: "BLOCK".to_string(),
        name: name.to_string(),
        redefine,
        source,
    })
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    redefine: bool,
    source: Option<Arc<dyn DesignCenterFileSource>>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::AdcInsert),
            payload(name, redefine, source),
        ),
    )
}

fn line_entity(
    id: u128,
    start: (f64, f64),
    end: (f64, f64),
    layer: LayerId,
    space: SpaceId,
    order: i64,
) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Line {
            start: point(start.0, start.1),
            end: point(end.0, end.1),
        },
        draw_order: order,
    }
}

fn insert_entity(id: u128, block: BlockId, layer: LayerId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block,
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: order,
    }
}

/// Target drawing with `TITLE` (id 2), one old member entity (id 100), a
/// model-space INSERT (id 200) referencing it, and an unrelated model line
/// (id 300).
fn target_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_entity(line_entity(
            100,
            (9.0, 9.0),
            (9.0, 10.0),
            LayerId(3),
            SpaceId::Block(BlockId(2)),
            5,
        ))
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "TITLE", point(5.0, 5.0))
        .unwrap();
    builder
        .insert_entity(insert_entity(200, BlockId(2), LayerId(0), 0))
        .unwrap();
    builder
        .insert_entity(line_entity(
            300,
            (0.0, 0.0),
            (1.0, 1.0),
            LayerId(0),
            SpaceId::Model,
            1,
        ))
        .unwrap();
    let drawing = builder.finish().expect("valid target fixture");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}

/// Target drawing with only a dynamic `TITLE` block and no members.
fn dynamic_target_app() -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: Vec::new(),
            dynamic_visibility: Some(DynamicBlockVisibility {
                member_entities: Vec::new(),
                states: Vec::new(),
                active_state: None,
            }),
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "TITLE", point(5.0, 5.0))
        .unwrap();
    let drawing = builder.finish().expect("valid dynamic target fixture");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    (app, session)
}

fn db_of(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn revision(app: &Application) -> Revision {
    db_of(app).revision()
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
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

fn has_diagnostic(outcome: &CommandOutcome, code: &str) -> bool {
    outcome.diagnostics.iter().any(|row| row.code == code)
}

fn refusal_message(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(reason) => reason.clone(),
        other => format!("{other}"),
    }
}

#[test]
fn adcredefine_replaces_members_keeps_id_and_references_in_one_undo() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let outcome = run(
        &mut app,
        &mut session,
        "Title",
        true,
        source_with(source_dxf("Title", "INNER", 2.0, 3.0)),
    )
    .expect("redefine Title");
    assert_eq!(
        revision(&app).0,
        before_revision.0 + 1,
        "one revision for the whole redefine"
    );
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(
        has_diagnostic(&outcome, "adcinsert.summary"),
        "{:?}",
        outcome.diagnostics
    );
    let change_set = outcome.changes.as_ref().expect("one ChangeSet");
    assert!(change_set.scope.tables.contains(&TableKind::Blocks));
    assert!(change_set.scope.tables.contains(&TableKind::Styles));
    assert!(change_set.scope.tables.contains(&TableKind::Linetypes));
    assert!(
        change_set.scope.header,
        "new ids move the persisted watermarks"
    );
    assert!(!change_set.scope.shards.is_empty());

    let db = db_of(&app);
    let title = db.block_by_name("TITLE").expect("TITLE still exists");
    assert_eq!(title.id, BlockId(2), "the target BlockId is kept");
    let metadata = db.block_metadata(title.id).expect("metadata");
    assert_eq!(metadata.name, "TITLE", "the stored target spelling is kept");
    assert_eq!(metadata.base_point, point(2.0, 3.0), "source base point");
    assert_eq!(title.entities.len(), 3, "new members replaced old member");
    assert!(
        !title.entities.contains(&EntityId(100)),
        "the old member id is gone"
    );
    assert!(db.entity(EntityId(100)).is_none(), "old member row deleted");

    let inner = db
        .block_by_name("INNER")
        .expect("missing nested block copied");
    assert_ne!(inner.id, title.id);
    assert_eq!(inner.entities.len(), 1);
    let wall = db.layer_id_by_name("WALLS").expect("WALLS reused");
    let notes = db.style_by_name("NOTES").expect("NOTES style copied");
    assert!(db.linetypes().any(|row| row.name == "DASHED"));

    let mut saw_text = false;
    let mut saw_nested = false;
    for member in &title.entities {
        let entity = db.entity(*member).expect("member entity exists");
        assert_ne!(entity.id, EntityId(100));
        assert_eq!(entity.space, SpaceId::Block(BlockId(2)));
        assert_eq!(entity.layer, wall);
        match &entity.geometry {
            SemanticGeometry::Text { style, .. } => {
                assert_eq!(*style, notes.id);
                saw_text = true;
            }
            SemanticGeometry::Insert { block, .. } => {
                assert_eq!(
                    *block, inner.id,
                    "nested INSERT remapped to the copied INNER"
                );
                saw_nested = true;
            }
            _ => {}
        }
    }
    assert!(saw_text, "TEXT member installed");
    assert!(saw_nested, "nested INSERT member installed");

    // Every existing model-space reference still points at the same block id.
    let reference = db.entity(EntityId(200)).expect("model INSERT kept");
    match &reference.geometry {
        SemanticGeometry::Insert { block, .. } => {
            assert_eq!(
                *block,
                BlockId(2),
                "existing INSERT keeps the target block id"
            )
        }
        other => panic!("model INSERT geometry changed: {other:?}"),
    }
    assert!(
        db.entity(EntityId(300)).is_some(),
        "unrelated model entity untouched"
    );
    let inner_member = db.entity(inner.entities[0]).expect("INNER member");
    assert_eq!(inner_member.space, SpaceId::Block(inner.id));

    // Save/reopen: the redefined definition and its nested block persist.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_title = reopened.block_by_name("TITLE").expect("TITLE persisted");
    assert_eq!(reopened_title.id, BlockId(2));
    assert_eq!(reopened_title.entities.len(), 3);
    let reopened_meta = reopened
        .block_metadata(BlockId(2))
        .expect("metadata persisted");
    assert_eq!(reopened_meta.name, "TITLE");
    assert_eq!(reopened_meta.base_point, point(2.0, 3.0));
    assert!(reopened.block_by_name("INNER").is_some());
    assert!(
        reopened.entity(EntityId(100)).is_none(),
        "old member stays deleted"
    );

    // One undo restores the old members, old base point and removes the copied
    // nested block / style / linetype rows.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let db = db_of(&app);
    let title = db.block_by_name("TITLE").expect("TITLE after undo");
    assert_eq!(title.id, BlockId(2));
    assert_eq!(title.entities, vec![EntityId(100)], "old member restored");
    let old = db.entity(EntityId(100)).expect("old member row restored");
    assert_eq!(old.space, SpaceId::Block(BlockId(2)));
    assert_eq!(
        db.block_metadata(BlockId(2))
            .expect("old metadata")
            .base_point,
        point(5.0, 5.0),
        "old base point restored"
    );
    assert!(
        db.block_by_name("INNER").is_none(),
        "nested block removed by undo"
    );
    assert!(
        db.style_by_name("NOTES").is_none(),
        "copied style removed by undo"
    );
    assert!(!db.linetypes().any(|row| row.name == "DASHED"));
    assert!(
        db.entity(EntityId(200)).is_some(),
        "existing INSERT survives undo"
    );
    assert!(db.entity(EntityId(300)).is_some());

    // Redo reproduces the redefinition in one step.
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    let db = db_of(&app);
    let title = db.block_by_name("TITLE").expect("TITLE after redo");
    assert_eq!(title.id, BlockId(2));
    assert_eq!(title.entities.len(), 3);
    assert!(db.entity(EntityId(100)).is_none());
    assert!(db.block_by_name("INNER").is_some());
    assert_eq!(
        db.block_metadata(BlockId(2)).expect("metadata").base_point,
        point(2.0, 3.0)
    );
}

#[test]
fn adcredefine_refuses_a_missing_target_without_writes() {
    let (mut app, mut session) = application_with_document();
    let before_revision = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        "TITLE",
        true,
        source_with(source_dxf("TITLE", "INNER", 0.0, 0.0)),
    )
    .expect_err("redefine needs an existing target block");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_missing"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).block_by_name("TITLE").is_none());
    assert!(db_of(&app).block_by_name("INNER").is_none());
    assert!(db_of(&app).style_by_name("NOTES").is_none());
}

#[test]
fn adcredefine_refuses_a_dynamic_target_without_writes() {
    let (mut app, mut session) = dynamic_target_app();
    let before_revision = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        "TITLE",
        true,
        source_with(source_dxf("TITLE", "INNER", 0.0, 0.0)),
    )
    .expect_err("dynamic target must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    assert_eq!(
        db.block_metadata(BlockId(2)).expect("metadata").base_point,
        point(5.0, 5.0),
        "dynamic target row untouched"
    );
    assert!(db.block_by_name("INNER").is_none());
    assert!(db.style_by_name("NOTES").is_none());
}

#[test]
fn adcredefine_refuses_an_unsupported_source_member_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    // The source top block references an anonymous block `*U1`; the extractor
    // refuses anonymous blocks as unsupported before returning any rows.
    let error = run(
        &mut app,
        &mut session,
        "TITLE",
        true,
        source_with(source_dxf("TITLE", "*U1", 2.0, 3.0)),
    )
    .expect_err("unsupported source block must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    let title = db.block_by_name("TITLE").expect("target untouched");
    assert_eq!(title.entities, vec![EntityId(100)], "old members kept");
    assert_eq!(
        db.block_metadata(BlockId(2)).expect("metadata").base_point,
        point(5.0, 5.0)
    );
    assert!(db.block_by_name("*U1").is_none());
    assert!(db.style_by_name("NOTES").is_none());
}

#[test]
fn adcredefine_refuses_a_same_name_nested_block_without_writes() {
    let (mut app, mut session) = target_app();
    // Add a local INNER block to the target so the nested conflict is real.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "WALLS")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    // Rebuild the same target rows plus a local INNER (id 4) with one member.
    builder
        .insert_entity(line_entity(
            100,
            (9.0, 9.0),
            (9.0, 10.0),
            LayerId(3),
            SpaceId::Block(BlockId(2)),
            5,
        ))
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: vec![EntityId(100)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "TITLE", point(5.0, 5.0))
        .unwrap();
    builder
        .insert_entity(insert_entity(200, BlockId(2), LayerId(0), 0))
        .unwrap();
    builder
        .insert_entity(line_entity(
            400,
            (4.0, 4.0),
            (4.0, 5.0),
            LayerId(3),
            SpaceId::Block(BlockId(4)),
            1,
        ))
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(4),
            entities: vec![EntityId(400)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(4), "INNER", point(0.0, 0.0))
        .unwrap();
    let drawing = builder.finish().expect("fixture with INNER");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);

    let before_revision = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        "Title",
        true,
        source_with(source_dxf("Title", "INNER", 2.0, 3.0)),
    )
    .expect_err("nested block conflict must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_exists"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    assert_eq!(
        db.block_metadata(BlockId(2)).expect("metadata").base_point,
        point(5.0, 5.0),
        "target untouched on nested conflict"
    );
    assert_eq!(
        db.block_by_name("TITLE").expect("TITLE").entities,
        vec![EntityId(100)]
    );
    assert_eq!(
        db.block_by_name("INNER").expect("INNER").entities,
        vec![EntityId(400)],
        "local nested block untouched"
    );
    assert!(db.style_by_name("NOTES").is_none());
}

#[test]
fn adcredefine_refuses_a_unknown_source_block_without_writes() {
    let (mut app, mut session) = target_app();
    // The target exists, but the source drawing has no block named `MISSING`.
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "MISSING", point(0.0, 0.0))
        .unwrap();
    let drawing = builder.finish().expect("target fixture");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(drawing);
    let before_revision = revision(&app);

    let error = run(
        &mut app,
        &mut session,
        "MISSING",
        true,
        source_with(source_dxf("Title", "INNER", 0.0, 0.0)),
    )
    .expect_err("unknown source block must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_missing"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).block_by_name("INNER").is_none());
    assert!(db_of(&app).style_by_name("NOTES").is_none());
}

#[test]
fn adcredefine_without_file_source_refuses_by_name() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let error =
        run(&mut app, &mut session, "TITLE", true, None).expect_err("no file source must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.no-file-access"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    assert_eq!(
        db.block_by_name("TITLE").expect("TITLE").entities,
        vec![EntityId(100)]
    );
}

#[test]
fn adcinsert_same_name_still_refuses_and_keeps_the_target_unchanged() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let error = run(
        &mut app,
        &mut session,
        "TITLE",
        false,
        source_with(source_dxf("TITLE", "INNER", 2.0, 3.0)),
    )
    .expect_err("insert must not replace an existing block");
    let message = refusal_message(&error);
    assert!(message.starts_with("adcinsert.block_exists"), "{message}");
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    let db = db_of(&app);
    assert_eq!(
        db.block_by_name("TITLE").expect("TITLE").entities,
        vec![EntityId(100)]
    );
    assert_eq!(
        db.block_metadata(BlockId(2)).expect("metadata").base_point,
        point(5.0, 5.0)
    );
    assert!(db.block_by_name("INNER").is_none());
}

#[test]
fn adcredefine_refuses_an_unsupported_kind_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);
    let mut payload = payload(
        "TITLE",
        true,
        source_with(source_dxf("TITLE", "INNER", 0.0, 0.0)),
    );
    if let CommandPayload::DesignCenterInsert(command) = &mut payload {
        command.kind = "DIMSTYLE".to_string();
    }
    let error = app
        .execute(
            &mut session,
            command(CommandId::Extended(ExtendedCommandId::AdcInsert), payload),
        )
        .expect_err("non-BLOCK kind must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.kind_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn adcredefine_refuses_unreadable_and_oversized_sources_without_writes() {
    let (mut app, mut session) = target_app();
    let before_revision = revision(&app);

    struct Failing(&'static str);
    impl DesignCenterFileSource for Failing {
        fn read(
            &self,
            _path: &Path,
            _max_bytes: u64,
        ) -> Result<Option<Arc<[u8]>>, DesignCenterFileError> {
            match self.0 {
                "too_large" => Err(DesignCenterFileError::TooLarge {
                    size: 99,
                    limit: 16,
                }),
                "missing" => Err(DesignCenterFileError::Missing("no such file".into())),
                _ => Err(DesignCenterFileError::Unreadable(
                    "permission denied".into(),
                )),
            }
        }
    }

    for (case, code) in [
        ("too_large", "adcinsert.too_large"),
        ("missing", "adcinsert.path_missing"),
        ("unreadable", "adcinsert.unreadable"),
    ] {
        let source: Option<Arc<dyn DesignCenterFileSource>> = Some(Arc::new(Failing(case)));
        let error = run(&mut app, &mut session, "TITLE", true, source)
            .expect_err("failing source must refuse");
        let message = refusal_message(&error);
        assert!(message.starts_with(code), "{case}: {message}");
        assert_eq!(revision(&app).0, before_revision.0, "{case}: zero writes");
        assert_eq!(undo_depth(&app), 0, "{case}: no history");
    }
}
