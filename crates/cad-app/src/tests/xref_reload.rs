//! `-XREF RELOAD <name...>` and `-XREF PATH <name> <newpath>` contracts.
//!
//! Reload re-reads a directly attached referenced drawing through the host
//! source policy and replaces its merged content in **one revision / one
//! ChangeSet / one undo step**. The placement INSERT and provenance block are
//! kept; old members, namespaced blocks, unshared xref-dependent layers and
//! nested xref rows are replaced. Every load/merge refusal (missing, cycle,
//! locked, unsupported, ...) leaves the drawing, revision and history untouched.
//! Change Path is RELOAD against the new path: only a fully successful read +
//! merge updates `raw_path`/`resolved_path`/`status`; a failure keeps the old
//! path and content verbatim.

use super::*;
use crate::{XrefRuntimeAction, XrefRuntimeCommand};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DocumentSnapshot, DrawingDatabase, DrawingDatabaseBuilder,
    ExternalReference, ExternalReferenceStatus, Layer, LayerAttributes,
};
use cad_domain::DocumentIdentity;
use cad_resources::{XrefFileSource, XrefSourceError};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

const XREF_DIR: &str = "/drawings";

/// Minimal AC1015 referenced drawing: one model-space LINE on layer 0.
fn referenced_line_dxf(length: &str) -> String {
    format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n\
         0\nLINE\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n{length}\n21\n0.0\n31\n0.0\n\
         0\nENDSEC\n0\nEOF\n"
    )
}

/// Minimal referenced drawing with a nested BLOCK and a block-space LINE plus
/// one model-space LINE: exercises the namespaced `$0$` block replacement.
fn referenced_with_block_dxf() -> String {
    "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
     0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nBLOCK_RECORD\n5\n1\n100\nAcDbSymbolTable\n70\n2\n\
     0\nBLOCK_RECORD\n5\n1F\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n70\n0\n\
     0\nBLOCK_RECORD\n5\n30\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nNESTED\n70\n0\n\
     0\nENDTAB\n0\nENDSEC\n\
     0\nSECTION\n2\nBLOCKS\n\
     0\nBLOCK\n5\n31\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nNESTED\n70\n0\n10\n0.0\n20\n0.0\n30\n0.0\n3\nNESTED\n\
     0\nLINE\n5\n32\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n2.0\n21\n0.0\n31\n0.0\n\
     0\nENDBLK\n5\n33\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n0\nENDSEC\n\
     0\nSECTION\n2\nENTITIES\n\
     0\nINSERT\n5\n40\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockReference\n2\nNESTED\n10\n0.0\n20\n0.0\n30\n0.0\n\
     0\nLINE\n5\n41\n100\nAcDbEntity\n8\n0\n100\nAcDbLine\n10\n0.0\n20\n0.0\n30\n0.0\n11\n1.0\n21\n0.0\n31\n0.0\n\
     0\nENDSEC\n0\nEOF\n"
        .to_string()
}

/// Minimal referenced drawing whose model space is an xref block `LOOP`
/// pointing at `path`. Used to build a nested cycle back to the host drawing.
fn referenced_with_xref_dxf(path: &str) -> String {
    format!(
        "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1015\n0\nENDSEC\n\
         0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nBLOCK_RECORD\n5\n1\n100\nAcDbSymbolTable\n70\n1\n\
         0\nBLOCK_RECORD\n5\n1F\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\n*Model_Space\n70\n0\n\
         0\nBLOCK_RECORD\n5\n1B\n100\nAcDbSymbolTableRecord\n100\nAcDbBlockTableRecord\n2\nLOOP\n70\n0\n\
         0\nENDTAB\n0\nENDSEC\n\
         0\nSECTION\n2\nBLOCKS\n\
         0\nBLOCK\n5\n21\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockBegin\n2\nLOOP\n70\n4\n10\n0.0\n20\n0.0\n30\n0.0\n3\nLOOP\n1\n{path}\n\
         0\nENDBLK\n5\n22\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockEnd\n0\nENDSEC\n\
         0\nSECTION\n2\nENTITIES\n\
         0\nINSERT\n5\n20\n100\nAcDbEntity\n8\n0\n100\nAcDbBlockReference\n2\nLOOP\n10\n0.0\n20\n0.0\n30\n0.0\n\
         0\nENDSEC\n0\nEOF\n"
    )
}

struct MemorySource {
    files: HashMap<PathBuf, Arc<[u8]>>,
}

impl MemorySource {
    fn new(files: &[(&str, String)]) -> Self {
        let mut map = HashMap::new();
        for (name, text) in files {
            map.insert(
                Path::new(XREF_DIR).join(*name),
                Arc::from(text.as_bytes().to_vec().into_boxed_slice()),
            );
        }
        Self { files: map }
    }
}

impl XrefFileSource for MemorySource {
    fn read(&self, path: &Path) -> Result<Option<Arc<[u8]>>, XrefSourceError> {
        self.files.get(path).cloned().map(Some).ok_or_else(|| {
            XrefSourceError::Missing(format!("missing in-memory xref: {}", path.display()))
        })
    }
}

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

fn reference(
    name: &str,
    raw_path: &str,
    block: u128,
    status: ExternalReferenceStatus,
) -> ExternalReference {
    ExternalReference {
        name: name.into(),
        raw_path: raw_path.into(),
        resolved_path: Some(format!("{XREF_DIR}/{raw_path}")),
        block: Some(BlockId(block)),
        overlay: false,
        depth: 0,
        status,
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
    if xref || locked {
        let mut attributes = LayerAttributes::default();
        attributes.xref_dependent = xref;
        attributes.locked = locked;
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

/// Host fixture: layer 0, block 1 `REF` with member 10, model INSERT 1 of block
/// 1, xref row `REF` (loaded, `raw_path = base.dxf`). No xref-dependent layer
/// exists yet, so a reload exercises runtime creation of `REF|0`.
fn fixture(status: ExternalReferenceStatus) -> (Application, SessionState) {
    fixture_with_reference(status, "base.dxf")
}

fn fixture_with_reference(
    status: ExternalReferenceStatus,
    raw_path: &str,
) -> (Application, SessionState) {
    let (mut app, session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    block(&mut builder, 1, "REF", &[10]);
    builder
        .insert_entity(line(10, 0, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference("REF", raw_path, 1, status))
        .unwrap();
    publish(&mut app, builder);
    (app, session)
}

fn options(files: &[(&str, String)]) -> Option<Arc<crate::host::XrefOptions>> {
    let source = Arc::new(MemorySource::new(files));
    Some(Arc::new(crate::host::XrefOptions::new(
        source as Arc<dyn XrefFileSource>,
        XREF_DIR,
    )))
}

fn reload(
    app: &mut Application,
    session: &mut SessionState,
    names: &[&str],
    files: &[(&str, String)],
    host_path: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefRuntime(XrefRuntimeCommand {
                action: XrefRuntimeAction::Reload {
                    names: names.iter().map(|name| name.to_string()).collect(),
                },
                options: options(files),
                host_path: host_path.map(PathBuf::from),
                default_path_type: crate::XrefPathType::Full,
            }),
        ),
    )
}

fn change_path(
    app: &mut Application,
    session: &mut SessionState,
    name: &str,
    new_path: &str,
    files: &[(&str, String)],
    host_path: Option<&str>,
) -> CadResult<CommandOutcome> {
    app.execute(
        session,
        command(
            CommandId::Extended(ExtendedCommandId::DashXRef),
            CommandPayload::XrefRuntime(XrefRuntimeCommand {
                action: XrefRuntimeAction::Path {
                    name: name.to_string(),
                    new_path: new_path.to_string(),
                    path_type: None,
                },
                options: options(files),
                host_path: host_path.map(PathBuf::from),
                default_path_type: crate::XrefPathType::Full,
            }),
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

fn diagnostic<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a cad_domain::Diagnostic {
    outcome
        .diagnostics
        .iter()
        .find(|entry| entry.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic {code}: {:?}", outcome.diagnostics))
}

#[test]
fn reload_re_reads_the_reference_and_replaces_members_in_one_undo_step() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    assert_eq!(undo_depth(&app), 0);
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload succeeds");
    assert_eq!(revision(&app), Revision(before.0 + 1), "one revision");
    assert_eq!(undo_depth(&app), 1, "one undo step");
    assert!(outcome.changes.is_some());
    assert!(diagnostic(&outcome, "xref.reloaded")
        .message
        .contains("reloaded 'REF'"));
    assert!(diagnostic(&outcome, "xref.reload_summary")
        .message
        .contains("1 external reference(s)"));

    let drawing = db_of(&app);
    let reference_row = drawing.external_reference("REF").expect("row kept");
    assert_eq!(reference_row.status, ExternalReferenceStatus::Loaded);
    assert_eq!(reference_row.raw_path, "base.dxf");
    assert_eq!(
        reference_row.resolved_path.as_deref(),
        Some("/drawings/base.dxf")
    );
    assert_eq!(reference_row.reason, None);
    assert_eq!(reference_row.block, Some(BlockId(1)));
    // Old member deleted, new member merged into the same block; the INSERT
    // placement row is kept verbatim.
    assert!(drawing.entity(EntityId(10)).is_none(), "old member removed");
    assert!(drawing.entity(EntityId(1)).is_some(), "placement kept");
    assert!(drawing.block(BlockId(1)).is_some(), "provenance block kept");
    let members: Vec<EntityId> = drawing.block(BlockId(1)).expect("block").entities.clone();
    assert_eq!(members.len(), 1, "one new member: {members:?}");
    assert_ne!(members[0], EntityId(10));
    let member = drawing.entity(members[0]).expect("new member row");
    assert_eq!(member.space, SpaceId::Block(BlockId(1)));
    // The runtime-created namespaced layer is xref-dependent and uses the '|'
    // namespace separator.
    let layer_id = drawing
        .layer_id_by_name("REF|0")
        .expect("namespaced xref layer created");
    assert!(drawing.layer_attributes(layer_id).xref_dependent);

    // Undo/redo restore the exact old/new content in one step each.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let drawing = db_of(&app);
    assert!(
        drawing.entity(EntityId(10)).is_some(),
        "old member restored"
    );
    assert!(
        drawing.entity(EntityId(1)).is_some(),
        "placement still kept"
    );
    assert_eq!(
        drawing.block(BlockId(1)).expect("block").entities,
        vec![EntityId(10)]
    );
    assert!(
        drawing.layer_id_by_name("REF|0").is_none(),
        "created xref layer removed by undo"
    );
    assert_eq!(
        revision(&app),
        Revision(before.0 + 2),
        "undo commits its own revision"
    );
    app.execute(&mut session, command(CommandId::Redo, CommandPayload::None))
        .expect("redo");
    let drawing = db_of(&app);
    assert!(drawing.entity(EntityId(10)).is_none());
    assert_eq!(drawing.block(BlockId(1)).expect("block").entities, members);
    assert_eq!(
        revision(&app),
        Revision(before.0 + 3),
        "redo commits its own revision"
    );

    // The saved/reopened drawing keeps the xref row, block membership and layer.
    let snapshot = snapshot_of(&app);
    let reopened = DrawingDatabase::from_snapshot(&snapshot).expect("reopen");
    let reopened_ref = reopened.external_reference("REF").expect("row persisted");
    assert_eq!(reopened_ref.status, ExternalReferenceStatus::Loaded);
    assert_eq!(
        reopened_ref.resolved_path.as_deref(),
        Some("/drawings/base.dxf")
    );
    assert_eq!(reopened.block(BlockId(1)).expect("block").entities, members);
    assert!(reopened.layer_id_by_name("REF|0").is_some());
}

#[test]
fn reload_of_an_unloaded_reference_loads_it_again() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Unloaded);
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_line_dxf("3.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("reload of an unloaded reference");
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    assert_eq!(
        drawing.external_reference("REF").expect("row").status,
        ExternalReferenceStatus::Loaded
    );
    assert_eq!(drawing.block(BlockId(1)).expect("block").entities.len(), 1);
}

#[test]
fn reload_failure_leaves_the_drawing_revision_and_history_untouched() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("other.dxf", referenced_line_dxf("1.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("missing referenced file refuses");
    let text = format!("{error:?}");
    assert!(text.contains("xref.reload_missing"), "{text}");
    assert_eq!(revision(&app), before, "no revision");
    assert_eq!(undo_depth(&app), 0, "no history entry");
    let drawing = db_of(&app);
    assert_eq!(
        drawing.external_reference("REF").expect("row").status,
        ExternalReferenceStatus::Loaded
    );
    assert_eq!(
        drawing.external_reference("REF").expect("row").raw_path,
        "base.dxf"
    );
    assert!(drawing.entity(EntityId(10)).is_some(), "old member kept");
    assert!(!app.can_undo(&DocumentId(1)));
}

#[test]
fn reload_refuses_cycles_and_nested_references() {
    // A directly attached reference whose path resolves to the host drawing is
    // a cycle: the loader refuses before parsing anything.
    let (mut app, mut session) =
        fixture_with_reference(ExternalReferenceStatus::Loaded, "host.dxf");
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("host.dxf", referenced_line_dxf("1.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("a reference resolving to the host drawing is a cycle");
    assert!(format!("{error:?}").contains("xref.reload_cycle"));
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).entity(EntityId(10)).is_some());

    // A nested reference inside the reloaded file that resolves back to the
    // host is also a cycle. The referenced file itself parses; its nested row
    // is recorded as `cycle`, and the loader refuses the whole reload.
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_with_xref_dxf("host.dxf"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("a nested reference back to the host is a cycle");
    assert!(format!("{error:?}").contains("xref.reload_cycle"));
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).entity(EntityId(10)).is_some());

    // depth > 0 refuses before reading anything.
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    block(&mut builder, 1, "OUTER", &[]);
    block(&mut builder, 2, "OUTER$0$INNER", &[]);
    builder
        .insert_external_reference(reference(
            "OUTER",
            "outer.dxf",
            1,
            ExternalReferenceStatus::Loaded,
        ))
        .unwrap();
    builder
        .insert_external_reference(ExternalReference {
            name: "OUTER$0$INNER".into(),
            raw_path: "inner.dxf".into(),
            resolved_path: Some("/drawings/inner.dxf".into()),
            block: Some(BlockId(2)),
            overlay: false,
            depth: 1,
            status: ExternalReferenceStatus::Loaded,
            reason: None,
            path_type: None,
        })
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["OUTER$0$INNER"],
        &[("inner.dxf", referenced_line_dxf("1.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("nested reference is refused");
    assert!(format!("{error:?}").contains("xref.reload_nested"));
    assert_eq!(revision(&app), before);
}

#[test]
fn reload_refuses_a_corrupt_source_with_a_stable_code_and_zero_writes() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    // Non-DXF bytes are refused with a stable code and zero writes (the
    // dynamic-visibility refusal is enforced in `plan_xref_merge`).
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", "not a drawing".to_string())],
        Some("/drawings/host.dxf"),
    )
    .expect_err("non-DXF source refuses");
    assert!(format!("{error:?}").contains("xref.reload_unsupported"));
    assert_eq!(revision(&app), before);
    assert!(db_of(&app).entity(EntityId(10)).is_some());
}

#[test]
fn reload_refuses_a_locked_xref_layer_with_zero_writes() {
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    layer(&mut builder, 5, "REF|0", true, true);
    block(&mut builder, 1, "REF", &[10]);
    builder
        .insert_entity(line(10, 5, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 1))
        .unwrap();
    builder
        .insert_external_reference(reference(
            "REF",
            "base.dxf",
            1,
            ExternalReferenceStatus::Loaded,
        ))
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_line_dxf("2.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("locked xref layer refuses");
    assert!(format!("{error:?}").contains("xref.reload_locked"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn reload_is_atomic_across_multiple_names() {
    let (mut app, mut session) = application_with_document();
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    layer(&mut builder, 0, "0", false, false);
    block(&mut builder, 1, "A", &[10]);
    block(&mut builder, 2, "B", &[20]);
    builder
        .insert_entity(line(10, 0, SpaceId::Block(BlockId(1)), 0))
        .unwrap();
    builder
        .insert_entity(line(20, 0, SpaceId::Block(BlockId(2)), 1))
        .unwrap();
    builder
        .insert_entity(insert(1, 1, SpaceId::Model, 2))
        .unwrap();
    builder
        .insert_entity(insert(2, 2, SpaceId::Model, 3))
        .unwrap();
    builder
        .insert_external_reference(reference("A", "a.dxf", 1, ExternalReferenceStatus::Loaded))
        .unwrap();
    builder
        .insert_external_reference(reference("B", "b.dxf", 2, ExternalReferenceStatus::Loaded))
        .unwrap();
    publish(&mut app, builder);
    let before = revision(&app);
    // Only A's file exists: B fails and the whole line must write nothing.
    let error = reload(
        &mut app,
        &mut session,
        &["A", "B"],
        &[("a.dxf", referenced_line_dxf("1.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("second name fails");
    assert!(format!("{error:?}").contains("xref.reload_missing"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
    let drawing = db_of(&app);
    assert!(drawing.entity(EntityId(10)).is_some());
    assert!(drawing.entity(EntityId(20)).is_some());
    assert!(drawing.layer_id_by_name("A|0").is_none());

    // Both files exist: one revision, one undo step, both replaced.
    let outcome = reload(
        &mut app,
        &mut session,
        &["A", "B", "A"],
        &[
            ("a.dxf", referenced_line_dxf("1.0")),
            ("b.dxf", referenced_line_dxf("2.0")),
        ],
        Some("/drawings/host.dxf"),
    )
    .expect("both names reload");
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    assert!(drawing.entity(EntityId(10)).is_none());
    assert!(drawing.entity(EntityId(20)).is_none());
    assert_eq!(drawing.block(BlockId(1)).expect("A").entities.len(), 1);
    assert_eq!(drawing.block(BlockId(2)).expect("B").entities.len(), 1);
}

#[test]
fn reload_replaces_namespaced_nested_blocks_and_nested_xref_rows() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let outcome = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_with_block_dxf())],
        Some("/drawings/host.dxf"),
    )
    .expect("reload with a namespaced block");
    assert!(outcome.changes.is_some());
    let drawing = db_of(&app);
    let target = drawing.block(BlockId(1)).expect("target block");
    // Model-space LINE + the INSERT of the namespaced NESTED block.
    assert_eq!(target.entities.len(), 2, "{:?}", target.entities);
    let nested = drawing
        .block_by_name("REF$0$NESTED")
        .expect("namespaced block created");
    assert_eq!(nested.entities.len(), 1, "block-space member merged");
    assert_eq!(
        drawing.entity(nested.entities[0]).expect("member").space,
        SpaceId::Block(nested.id)
    );
    // Undo removes the namespaced block again.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let drawing = db_of(&app);
    assert!(drawing.block_by_name("REF$0$NESTED").is_none());
    assert_eq!(
        drawing.block(BlockId(1)).expect("block").entities,
        vec![EntityId(10)]
    );
}

#[test]
fn change_path_updates_the_saved_path_only_after_the_new_source_merges() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    // A failing new path keeps the old path and content verbatim.
    let error = change_path(
        &mut app,
        &mut session,
        "REF",
        "missing.dxf",
        &[("base.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("missing new path refuses");
    assert!(format!("{error:?}").contains("xref.path_missing"));
    assert_eq!(revision(&app), before);
    let row = db_of(&app).external_reference("REF").expect("row").clone();
    assert_eq!(row.raw_path, "base.dxf");
    assert_eq!(row.resolved_path.as_deref(), Some("/drawings/base.dxf"));
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    assert!(db_of(&app).entity(EntityId(10)).is_some());
    assert_eq!(undo_depth(&app), 0);

    // A valid new path reads+merges first, then atomically updates the row.
    let outcome = change_path(
        &mut app,
        &mut session,
        "REF",
        "new.dxf",
        &[("new.dxf", referenced_line_dxf("7.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect("valid new path");
    assert!(outcome.changes.is_some());
    assert!(diagnostic(&outcome, "xref.path_changed")
        .message
        .contains("new.dxf"));
    assert_eq!(revision(&app), Revision(before.0 + 1));
    assert_eq!(undo_depth(&app), 1);
    let row = db_of(&app).external_reference("REF").expect("row").clone();
    assert_eq!(row.raw_path, "new.dxf");
    assert_eq!(row.resolved_path.as_deref(), Some("/drawings/new.dxf"));
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    let new_member = db_of(&app).block(BlockId(1)).expect("block").entities[0];
    assert_ne!(new_member, EntityId(10));
    assert!(db_of(&app).entity(EntityId(10)).is_none());

    // Undo restores the old path, state and members in one step.
    app.execute(&mut session, command(CommandId::Undo, CommandPayload::None))
        .expect("undo");
    let drawing = db_of(&app);
    let row = drawing.external_reference("REF").expect("row");
    assert_eq!(row.raw_path, "base.dxf");
    assert_eq!(row.resolved_path.as_deref(), Some("/drawings/base.dxf"));
    assert_eq!(
        drawing.block(BlockId(1)).expect("block").entities,
        vec![EntityId(10)]
    );
}

#[test]
fn change_path_rejects_empty_names_paths_and_cycles_with_zero_writes() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    for (name, new_path, expected) in [
        ("", "new.dxf", "xref.path_name_empty"),
        ("REF", "", "xref.path_empty"),
    ] {
        let error = change_path(
            &mut app,
            &mut session,
            name,
            new_path,
            &[("new.dxf", referenced_line_dxf("2.0"))],
            Some("/drawings/host.dxf"),
        )
        .expect_err("empty name/path refuses");
        assert!(format!("{error:?}").contains(expected), "{error}");
    }
    let error = change_path(
        &mut app,
        &mut session,
        "REF",
        "host.dxf",
        &[("host.dxf", referenced_line_dxf("2.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("cycle refuses");
    assert!(format!("{error:?}").contains("xref.path_cycle"));
    assert_eq!(revision(&app), before);
    let row = db_of(&app).external_reference("REF").expect("row");
    assert_eq!(row.raw_path, "base.dxf");
    assert_eq!(row.status, ExternalReferenceStatus::Loaded);
    assert!(db_of(&app).entity(EntityId(10)).is_some());
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn reload_without_a_host_file_source_refuses_with_zero_writes() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    let before = revision(&app);
    let error = app
        .execute(
            &mut session,
            command(
                CommandId::Extended(ExtendedCommandId::DashXRef),
                CommandPayload::XrefRuntime(XrefRuntimeCommand {
                    action: XrefRuntimeAction::Reload {
                        names: vec!["REF".to_string()],
                    },
                    options: None,
                    host_path: None,
                    default_path_type: crate::XrefPathType::Full,
                }),
            ),
        )
        .expect_err("no file source refuses");
    assert!(format!("{error:?}").contains("xref.reload_browser_unavailable"));
    assert_eq!(revision(&app), before);
    assert_eq!(undo_depth(&app), 0);
}

#[test]
fn reload_is_refused_in_viewer_mode() {
    let (mut app, mut session) = fixture(ExternalReferenceStatus::Loaded);
    session.switch_mode(AppMode::Viewer).expect("Viewer");
    let error = reload(
        &mut app,
        &mut session,
        &["REF"],
        &[("base.dxf", referenced_line_dxf("5.0"))],
        Some("/drawings/host.dxf"),
    )
    .expect_err("viewer mode refuses");
    assert!(matches!(error, CadError::PermissionDenied));
    assert_eq!(revision(&app), Revision(0));
}

mod visretain;
