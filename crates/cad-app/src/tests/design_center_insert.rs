//! `ADCINSERT <path> BLOCK <name>` contracts.
//!
//! One source DXF carries an ordinary `TITLE` block with a nested `INNER` block,
//! a line and a TEXT, on layer `WALLS` with linetype `DASHED` and text style
//! `NOTES`. The command copies the block definitions, member entities, display
//! states and dependency rows into the current drawing in **one revision / one
//! ChangeSet / one undo step**, maps every layer/style/block id to the target
//! rows, reuses same-name local table rows and refuses conflicts/kinds/missing
//! sources before any write.

use super::*;
use crate::{
    DesignCenterFileError, DesignCenterFileSource, DesignCenterInsertCommand, ExtendedCommandId,
};
use cad_db::{
    BlockDefinition, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder, Layer, TableKind,
};
use cad_domain::DocumentIdentity;
use std::path::Path;
use std::sync::Arc;

/// Source DXF: TITLE contains a LINE + TEXT (style NOTES) + INSERT INNER; all on
/// layer WALLS (linetype DASHED); INNER contains one LINE on WALLS.
fn source_dxf() -> Vec<u8> {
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
     0\nBLOCK_RECORD\n5\n30\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nINNER\n70\n0\n\
     0\nBLOCK_RECORD\n5\n40\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nTITLE\n70\n0\n\
     0\nENDTAB\n0\nENDSEC\n\
     0\nSECTION\n2\nBLOCKS\n\
     0\nBLOCK\n5\n31\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nINNER\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\nINNER\n1\n\n\
     0\nLINE\n5\n32\n100\nAcDbEntity\n8\nWALLS\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n1.0\n21\n0.0\n31\n0.0\n\
     0\nENDBLK\n5\n33\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n\
     0\nBLOCK\n5\n41\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nTITLE\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\nTITLE\n1\n\n\
     0\nLINE\n5\n42\n100\nAcDbEntity\n8\nWALLS\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n2.0\n21\n0.0\n31\n0.0\n\
     0\nTEXT\n5\n43\n100\nAcDbEntity\n8\nWALLS\n100\nAcDbText\n10\n0.0\n20\n0.0\n30\n0.0\n40\n1.0\n1\nTITLE\n7\nNOTES\n\
     0\nINSERT\n5\n44\n100\nAcDbEntity\n8\nWALLS\n100\nAcDbBlockReference\n2\nINNER\n10\n1.0\n20\n1.0\n30\n0.0\n\
     0\nENDBLK\n5\n45\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n\
     0\nENDSEC\n\
     0\nSECTION\n2\nENTITIES\n0\nENDSEC\n0\nEOF\n"
        .to_string()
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

fn payload(
    kind: &str,
    name: &str,
    source: Option<Arc<dyn DesignCenterFileSource>>,
) -> CommandPayload {
    CommandPayload::DesignCenterInsert(DesignCenterInsertCommand {
        path: "/work/drawings/plan.dxf".to_string(),
        kind: kind.to_string(),
        name: name.to_string(),
        redefine: false,
        source,
    })
}

fn source() -> Option<Arc<dyn DesignCenterFileSource>> {
    Some(Arc::new(MemorySource {
        bytes: source_dxf(),
    }))
}

fn run(
    app: &mut Application,
    session: &mut SessionState,
    kind: &str,
    name: &str,
    source: Option<Arc<dyn DesignCenterFileSource>>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::AdcInsert),
            payload(kind, name, source),
        ),
    )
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

/// The refusal message of a command error, without the `CadError` wrapper.
fn refusal_message(error: &CadError) -> String {
    match error {
        CadError::InvalidInput(reason) => reason.clone(),
        other => format!("{other}"),
    }
}

#[test]
fn adcinsert_blocks_copies_a_block_and_its_dependencies_in_one_undo() {
    let (mut app, mut session) = application_with_document();
    let before_revision = revision(&app);
    let outcome = run(&mut app, &mut session, "BLOCK", "TITLE", source()).expect("copy TITLE");
    let after_revision = revision(&app);
    assert_eq!(after_revision.0, before_revision.0 + 1, "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(
        has_diagnostic(&outcome, "adcinsert.summary"),
        "{:?}",
        outcome.diagnostics
    );

    let db = db_of(&app);
    let title = db.block_by_name("TITLE").expect("TITLE copied");
    let inner = db.block_by_name("INNER").expect("nested INNER copied");
    assert_ne!(title.id, inner.id);
    assert_eq!(title.entities.len(), 3);
    let walls = db
        .layer_id_by_name("WALLS")
        .expect("WALLS exists in the target");
    let notes = db.style_by_name("NOTES").expect("NOTES style copied");
    assert!(
        db.linetypes().any(|linetype| linetype.name == "DASHED"),
        "DASHED linetype copied"
    );

    let mut saw_text = false;
    let mut saw_nested = false;
    for member in &title.entities {
        let entity = db.entity(*member).expect("member exists");
        assert_eq!(entity.space, SpaceId::Block(title.id));
        assert_eq!(
            entity.layer, walls,
            "member mapped onto the target WALLS layer"
        );
        match &entity.geometry {
            SemanticGeometry::Text { style, .. } => {
                assert_eq!(
                    *style, notes.id,
                    "text style remapped to the target NOTES id"
                );
                saw_text = true;
            }
            SemanticGeometry::Insert { block, .. } => {
                assert_eq!(
                    *block, inner.id,
                    "nested INSERT remapped to the copied INNER id"
                );
                saw_nested = true;
            }
            _ => {}
        }
    }
    assert!(saw_text, "the TEXT member is kept");
    assert!(saw_nested, "the nested INSERT member is kept");

    // ChangeScope covers the new blocks, tables and entity shards.
    let change_set = outcome.changes.as_ref().expect("one ChangeSet");
    assert!(change_set.scope.tables.contains(&TableKind::Blocks));
    assert!(change_set.scope.tables.contains(&TableKind::Styles));
    assert!(change_set.scope.tables.contains(&TableKind::Linetypes));
    assert!(
        change_set.scope.header,
        "new ids move the persisted watermarks"
    );
    assert!(!change_set.scope.is_empty());
    assert!(!change_set.scope.shards.is_empty());

    // Save/reopen: snapshot round trip keeps the copied block and dependencies.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_title = reopened.block_by_name("TITLE").expect("TITLE persisted");
    assert_eq!(reopened_title.entities.len(), 3);
    assert!(reopened.block_by_name("INNER").is_some());
    assert!(reopened.layer_id_by_name("WALLS").is_some());
    assert!(reopened.style_by_name("NOTES").is_some());

    // One undo removes the block definitions, members, copied linetype/style and
    // the WALLS layer stays because the target already had it.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let db = db_of(&app);
    assert!(db.block_by_name("TITLE").is_none(), "undo removes TITLE");
    assert!(db.block_by_name("INNER").is_none(), "undo removes INNER");
    assert!(
        db.style_by_name("NOTES").is_none(),
        "undo removes the created style"
    );
    assert!(
        db.layer_id_by_name("WALLS").is_some(),
        "the pre-existing WALLS layer is reused, not recreated"
    );
    assert!(
        db.layers().any(|layer| layer.name == "WALLS"),
        "no duplicate WALLS layer"
    );
}

#[test]
fn adcinsert_reuses_same_name_dependency_rows_and_reports_it() {
    let (mut app, mut session) = application_with_document();
    // `application_with_document` seeds layer WALLS (id 3): the source layer is
    // reused instead of copied and the reused row is reported.
    let outcome = run(&mut app, &mut session, "BLOCK", "TITLE", source()).expect("copy TITLE");
    let reused: Vec<&str> = outcome
        .diagnostics
        .iter()
        .filter(|row| row.code == "adcinsert.dependency_reused")
        .map(|row| row.message.as_str())
        .collect();
    assert!(
        reused.iter().any(|message| message.contains("WALLS")),
        "{reused:?}"
    );
    let db = db_of(&app);
    assert_eq!(
        db.layers().filter(|layer| layer.name == "WALLS").count(),
        1,
        "the local WALLS row is reused, not duplicated"
    );
    let title = db.block_by_name("TITLE").expect("TITLE copied");
    let walls = db.layer_id_by_name("WALLS").expect("WALLS");
    for member in &title.entities {
        let entity = db.entity(*member).expect("member");
        assert_eq!(entity.layer, walls);
    }
}

#[test]
fn adcinsert_refuses_an_existing_block_name_without_writes() {
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_layer(Layer {
            id: LayerId(3),
            name: "WALLS".into(),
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
        .set_block_metadata(BlockId(2), "TITLE", Point3::default())
        .unwrap();
    let existing = builder.finish().expect("valid host fixture");
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = Arc::new(existing);

    let before_revision = revision(&app);
    let before_blocks: usize = db_of(&app).blocks().count();
    let error = run(&mut app, &mut session, "BLOCK", "TITLE", source())
        .expect_err("duplicate block name must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_exists"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0, "zero writes");
    assert_eq!(undo_depth(&app), 0);
    assert_eq!(db_of(&app).blocks().count(), before_blocks);
    assert!(db_of(&app).block_by_name("INNER").is_none());
    assert!(db_of(&app).style_by_name("NOTES").is_none());
}

#[test]
fn adcinsert_refuses_unsupported_kind_without_writes() {
    let (mut app, mut session) = application_with_document();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "DIMSTYLE", "Standard", source())
        .expect_err("unsupported kind must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.kind_unsupported"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).block_by_name("TITLE").is_none());
}

#[test]
fn adcinsert_without_file_source_refuses_by_name() {
    let (mut app, mut session) = application_with_document();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "BLOCK", "TITLE", None)
        .expect_err("no file source must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.no-file-access"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
    assert!(db_of(&app).block_by_name("TITLE").is_none());
}

#[test]
fn adcinsert_refuses_an_unknown_source_block_without_writes() {
    let (mut app, mut session) = application_with_document();
    let before_revision = revision(&app);
    let error = run(&mut app, &mut session, "BLOCK", "MISSING", source())
        .expect_err("unknown source block must refuse");
    assert!(
        refusal_message(&error).starts_with("adcinsert.block_missing"),
        "{error}"
    );
    assert_eq!(revision(&app).0, before_revision.0);
    assert_eq!(undo_depth(&app), 0);
}
