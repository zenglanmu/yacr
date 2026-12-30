//! Round-12 BIM `LOADFAMILYGEOM` contracts.
//!
//! The command takes a host-supplied path and the file's bytes (it never reads
//! the filesystem) and loads the Revit family/model's **real geometry** into
//! the current document as a **local block definition** plus one identity
//! model-space placement `INSERT` — no external-reference row, no namespaced
//! xref layers. One revision, one `ChangeSet`, one undo step that removes the
//! placement, the members, the block and the new local layers together.
//!
//! The repository has no redistributable RVT family fixture with geometry, so
//! the success merge is exercised directly through the crate-visible
//! `Application::load_family_geom_imported` seam with a synthetic
//! `ImportedDrawing` (mirroring the link-Revit contract tests). The committed
//! upstream metadata-scaffold `.rvt` proves the explicit no-geometry refusal,
//! the synthetic family-shaped `.rfa` proves a *successful* metadata-only
//! importer result is refused instead of making an empty block, and corrupt
//! bytes prove the `loadfamilygeom.import` wrapper. Every refusal is checked
//! for zero revision, entity, xref, block, layer and undo change.

#![allow(unused_imports, unused_macros)]

use super::*;
use crate::command_payload::LoadFamilyGeomCommand;
use crate::tests::inquiry::app_from_builder;
use cad_connector_core::{ImportReport, ImportedDrawing};
use cad_db::{DbEntity, DbObject, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{
    BlockId, Completeness, DatabaseId, DocumentIdentity, EntityId, LayerId, ObjectId, Point3,
    Revision, SemanticGeometry, SpaceId, Transform3,
};
use std::sync::Arc;

/// The committed upstream `rvt` scaffold: a hand-built CFB metadata container
/// with zero Revit geometry (see `fixtures/rvt/SOURCE.md`).
#[cfg(feature = "formats-rvt")]
const NO_GEOMETRY_RVT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/rvt/upstream-metadata-scaffold-2024-no-geometry.rvt"
));

/// The committed synthetic family container: the same CFB scaffold with a
/// readable `PartAtom` family; `RvtImporter` imports it as **metadata only**
/// with zero entities (a documented importer success shape).
#[cfg(feature = "formats-rvt")]
const METADATA_ONLY_FAMILY: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../fixtures/rvt/synthetic-family.rfa"
));

fn host() -> (Application, SessionState) {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let (app, session, _) = app_from_builder(builder);
    (app, session)
}

fn db(app: &Application) -> &DrawingDatabase {
    &app.workspace.documents[&DocumentId(1)].drawing
}

fn undo_depth(app: &Application) -> usize {
    app.history
        .get(&DocumentId(1))
        .map(|history| history.undo_depth())
        .unwrap_or(0)
}

#[derive(Debug, PartialEq)]
struct Snapshot {
    revision: Revision,
    entities: usize,
    undo: usize,
    xrefs: usize,
    blocks: usize,
    layers: usize,
}

fn snapshot(app: &Application) -> Snapshot {
    let drawing = db(app);
    Snapshot {
        revision: drawing.revision(),
        entities: drawing.entities().count(),
        undo: undo_depth(app),
        xrefs: drawing.external_references().count(),
        blocks: drawing.blocks().count(),
        layers: drawing.layers().count(),
    }
}

fn assert_refusal_leaves_everything(
    app: &mut Application,
    session: &mut SessionState,
    id: CommandId,
    payload: CommandPayload,
    marker: &str,
    detail: &str,
) {
    let before = snapshot(app);
    let error = execute(app, session, id, payload).expect_err("must refuse");
    let text = format!("{error:?}");
    assert!(text.contains(marker), "expected `{marker}` in {text}");
    if !detail.is_empty() {
        assert!(text.contains(detail), "expected `{detail}` in {text}");
    }
    assert_eq!(
        snapshot(app),
        before,
        "a refusal writes no revision, entity, xref, block, layer or undo step"
    );
}

fn geom_payload(path: &str, bytes: Vec<u8>) -> CommandPayload {
    CommandPayload::LoadFamilyGeom(LoadFamilyGeomCommand {
        path: path.to_string(),
        bytes,
    })
}

fn geom_command(path: &str, bytes: Vec<u8>) -> Command {
    Command {
        schema_version: 1,
        id: CommandId::Extended(ExtendedCommandId::LoadFamilyGeom),
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload: geom_payload(path, bytes),
    }
}

fn imported_line(id: u128, layer: LayerId, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: order,
    }
}

/// A synthetic imported drawing: two model-space LINEs on layer `0` and
/// `A-WALL`, plus one import diagnostic and a `Partial` completeness reason.
fn fake_imported_drawing() -> ImportedDrawing {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(7), "A-WALL")] {
        builder
            .insert_layer(Layer {
                id,
                name: name.into(),
                visible: true,
            })
            .unwrap();
    }
    builder
        .insert_entity(imported_line(1, LayerId(0), 0))
        .unwrap();
    builder
        .insert_entity(imported_line(2, LayerId(7), 1))
        .unwrap();
    let database = builder.finish().unwrap();
    ImportedDrawing {
        database,
        units: UnitContext::from_meter(),
        report: ImportReport {
            identity: DocumentIdentity::Sha256([9u8; 32]),
            capabilities: Vec::new(),
            completeness: Completeness::Partial(vec!["import.rvt.preview_geometry".into()]),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "import.rvt.preview_geometry".into(),
                message: "synthetic imported RVT family preview geometry".into(),
            }],
            connector: Some("rvt"),
            parse_ms: None,
            object_xdata: Vec::new(),
        },
        constraint_rows: Vec::new(),
        vendor_records: Vec::new(),
    }
}

/// A metadata-only import shape: a layer and a diagnostic, zero entities.
fn empty_imported_family() -> ImportedDrawing {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    ImportedDrawing {
        database: builder.finish().unwrap(),
        units: UnitContext::from_meter(),
        report: ImportReport {
            identity: DocumentIdentity::Sha256([7u8; 32]),
            capabilities: Vec::new(),
            completeness: Completeness::Partial(vec!["import.rvt.family_metadata_only".into()]),
            diagnostics: vec![Diagnostic {
                object: None,
                code: "import.rvt.family_metadata_only".into(),
                message: "synthetic metadata-only family".into(),
            }],
            connector: Some("rvt"),
            parse_ms: None,
            object_xdata: Vec::new(),
        },
        constraint_rows: Vec::new(),
        vendor_records: Vec::new(),
    }
}

fn message_of<'a>(outcome: &'a CommandOutcome, code: &str) -> &'a str {
    outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == code)
        .unwrap_or_else(|| panic!("missing diagnostic `{code}`: {:?}", outcome.diagnostics))
        .message
        .as_str()
}

#[cfg(feature = "formats-rvt")]
#[test]
fn load_family_geom_refuses_no_geometry_rvt_without_writing() {
    let (mut app, mut session) = host();
    assert_refusal_leaves_everything(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LoadFamilyGeom),
        geom_payload("models/scaffold.rvt", NO_GEOMETRY_RVT.to_vec()),
        "loadfamilygeom.import",
        cad_connector_rvt::NO_GEOMETRY,
    );
}

#[cfg(feature = "formats-rvt")]
#[test]
fn load_family_geom_refuses_metadata_only_family_without_faking_geometry() {
    // `RvtImporter` returns Ok for this family-shaped container with zero
    // entities; making an empty block would be a silent empty success.
    let (mut app, mut session) = host();
    let before = snapshot(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LoadFamilyGeom),
        geom_payload("models/family.rfa", METADATA_ONLY_FAMILY.to_vec()),
    )
    .expect_err("a metadata-only family is refused");
    let text = format!("{error:?}");
    assert!(text.contains("loadfamilygeom.no_geometry"), "{text}");
    assert!(text.contains(cad_connector_rvt::NO_GEOMETRY), "{text}");
    assert!(text.contains("import.rvt.family_metadata_only"), "{text}");
    assert_eq!(
        snapshot(&app),
        before,
        "the metadata-only refusal writes no revision, entity, block, layer or undo step"
    );
}

#[cfg(feature = "formats-rvt")]
#[test]
fn load_family_geom_refuses_corrupt_rvt_bytes_without_writing() {
    let (mut app, mut session) = host();
    assert_refusal_leaves_everything(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LoadFamilyGeom),
        geom_payload(
            "models/broken.rvt",
            b"this is not a Revit OLE container".to_vec(),
        ),
        "loadfamilygeom.import",
        cad_connector_rvt::NOT_A_REVIT_FILE,
    );
}

#[test]
fn load_family_geom_refuses_bad_path_and_extension_without_writing() {
    let (mut app, mut session) = host();
    for path in [
        "",
        "   ",
        "model.dwg",
        "model.rft",
        "model",
        "bad\nname.rfa",
        "bad\tname.rvt",
        ".rfa",
        ".rvt",
        "dir/model.RFA.bak",
    ] {
        assert_refusal_leaves_everything(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::LoadFamilyGeom),
            geom_payload(path, b"placeholder".to_vec()),
            "loadfamilygeom.path",
            "",
        );
    }
    // The extension check is case-insensitive: a `.RFA` path reaches the
    // importer (which then refuses the placeholder bytes), not the path check.
    let before = snapshot(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LoadFamilyGeom),
        geom_payload("models/FAMILY.RFA", b"placeholder".to_vec()),
    )
    .expect_err("placeholder bytes are not a Revit container");
    let text = format!("{error:?}");
    assert!(text.contains("loadfamilygeom.import"), "{text}");
    assert!(!text.contains("loadfamilygeom.path"), "{text}");
    assert_eq!(snapshot(&app), before, "the refusal writes nothing");
}

#[test]
fn load_family_geom_refuses_empty_bytes_and_wrong_payload_without_writing() {
    let (mut app, mut session) = host();
    assert_refusal_leaves_everything(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LoadFamilyGeom),
        geom_payload("models/empty.rfa", Vec::new()),
        "loadfamilygeom.payload",
        "",
    );
    // A payload of a different command shape is refused before any read/write.
    assert_refusal_leaves_everything(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LoadFamilyGeom),
        CommandPayload::None,
        "loadfamilygeom.payload",
        "",
    );
}

#[test]
fn load_family_geom_refuses_empty_imported_drawing_without_writing() {
    let (mut app, _session) = host();
    let before = snapshot(&app);
    let command = geom_command("models/family.rfa", vec![1, 2, 3]);
    let error = app
        .load_family_geom_imported(&command, "models/family.rfa", empty_imported_family())
        .expect_err("a zero-entity import is refused");
    let text = format!("{error:?}");
    assert!(text.contains("loadfamilygeom.no_geometry"), "{text}");
    assert!(
        text.contains(cad_connector_rvt::NO_GEOMETRY),
        "the upstream no-geometry code survives: {text}"
    );
    assert!(
        text.contains("import.rvt.family_metadata_only"),
        "the metadata-only importer diagnostic is named: {text}"
    );
    assert_eq!(snapshot(&app), before, "the refusal writes nothing");
}

#[test]
fn load_family_geom_merges_imported_drawing_as_local_block_and_undoes_in_one_step() {
    let (mut app, mut session) = host();
    let before = snapshot(&app);
    let command = geom_command("models/family.rfa", vec![1, 2, 3]);
    let outcome = app
        .load_family_geom_imported(&command, "models/family.rfa", fake_imported_drawing())
        .expect("the merge succeeds");
    assert!(outcome.changes.is_some(), "one combined ChangeSet");
    let after = snapshot(&app);
    assert_eq!(
        after.revision,
        Revision(before.revision.0 + 1),
        "one revision"
    );
    assert_eq!(after.undo, before.undo + 1, "one undo step");
    assert_eq!(
        after.xrefs, before.xrefs,
        "a family geometry load is a local block, never an external-reference row"
    );
    assert_eq!(
        after.entities,
        before.entities + 3,
        "two block members + one placement INSERT"
    );
    assert_eq!(
        after.blocks,
        before.blocks + 1,
        "one local block definition"
    );
    assert_eq!(
        after.layers,
        before.layers + 1,
        "only the missing source layer A-WALL is created locally"
    );

    let applied = message_of(&outcome, "loadfamilygeom.applied");
    assert!(applied.contains("FAMILY_family"), "{applied}");
    assert!(applied.contains("models/family.rfa"), "{applied}");
    assert!(
        applied.contains("local block definition"),
        "the message states the load is a local block: {applied}"
    );
    assert!(applied.contains("2 member entity row(s)"), "{applied}");
    assert!(applied.contains("imported 2 entity row(s)"), "{applied}");
    // The import diagnostics are preserved and summarized.
    assert!(applied.contains("import.rvt.preview_geometry"), "{applied}");
    assert!(
        outcome
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.rvt.preview_geometry"),
        "the RVT import diagnostic is kept: {:?}",
        outcome.diagnostics
    );

    {
        let drawing = db(&app);
        assert!(
            drawing.external_references().next().is_none(),
            "no external-reference row is registered"
        );
        let (block_id, metadata) = drawing
            .block_metadata_entries()
            .find(|(_, metadata)| metadata.name == "FAMILY_family")
            .expect("the local family block is named FAMILY_<stem>");
        assert_eq!(metadata.base_point, Point3::default());
        let block = drawing.block(block_id).expect("block definition row");
        assert_eq!(block.entities.len(), 2, "both imported members are merged");
        let local_wall = drawing
            .layer_id_by_name("A-WALL")
            .expect("the missing source layer is created locally");
        assert!(
            !drawing.layer_attributes(local_wall).xref_dependent,
            "the local layer is not an xref-dependent namespace layer"
        );
        for member_id in &block.entities {
            let member = drawing.entity(*member_id).expect("member row");
            assert_eq!(member.space, SpaceId::Block(block_id));
            assert!(
                member.layer == LayerId(0) || member.layer == local_wall,
                "member layer is remapped to the host/default or the new local layer"
            );
        }
        // One identity placement INSERT on host layer 0 in model space.
        let placement = drawing
            .entities()
            .find(|entity| {
                entity.space == SpaceId::Model
                    && matches!(
                        &entity.geometry,
                        SemanticGeometry::Insert { block, .. } if *block == block_id
                    )
            })
            .expect("placement INSERT");
        assert_eq!(placement.layer, LayerId(0));
        let SemanticGeometry::Insert { transform, .. } = &placement.geometry else {
            panic!("placement must be an INSERT");
        };
        assert_eq!(
            *transform,
            Transform3::identity(),
            "the family block placement is the identity transform"
        );
    }

    // One undo removes the members, the placement, the block and the new layer.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let after_undo = snapshot(&app);
    assert_eq!(
        after_undo.entities, before.entities,
        "undo removes the members"
    );
    assert_eq!(after_undo.xrefs, before.xrefs, "no xref row appears");
    assert_eq!(
        after_undo.blocks, before.blocks,
        "undo removes the local block"
    );
    assert_eq!(
        after_undo.layers, before.layers,
        "undo removes the new local layer"
    );
    assert_eq!(after_undo.undo, before.undo, "one undo step consumed");
    assert!(db(&app)
        .block_metadata_entries()
        .all(|(_, metadata)| metadata.name != "FAMILY_family"));
    assert!(db(&app).layer_id_by_name("A-WALL").is_none());

    // Redo restores the same local block rows in one step.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let after_redo = snapshot(&app);
    assert_eq!(
        after_redo.entities, after.entities,
        "redo restores the members"
    );
    assert_eq!(after_redo.xrefs, after.xrefs, "still no xref row");
    assert_eq!(
        after_redo.blocks, after.blocks,
        "redo restores the local block"
    );
    assert_eq!(
        after_redo.layers, after.layers,
        "redo restores the new local layer"
    );
    assert_eq!(after_redo.undo, after.undo, "one redo step consumed");
    assert!(db(&app)
        .block_metadata_entries()
        .any(|(_, metadata)| metadata.name == "FAMILY_family"));
    assert!(db(&app).layer_id_by_name("A-WALL").is_some());
}

#[test]
fn duplicate_family_paths_get_unique_local_block_names() {
    let (mut app, _session) = host();
    let first = geom_command("models/house.rfa", vec![1]);
    app.load_family_geom_imported(&first, "models/house.rfa", fake_imported_drawing())
        .expect("first load");
    let second = geom_command("other/house.rfa", vec![2]);
    let outcome = app
        .load_family_geom_imported(&second, "other/house.rfa", fake_imported_drawing())
        .expect("second load with the same stem");
    let applied = message_of(&outcome, "loadfamilygeom.applied");
    assert!(applied.contains("FAMILY_house_2"), "{applied}");
    let drawing = db(&app);
    assert!(drawing.external_references().next().is_none());
    assert!(drawing
        .block_metadata_entries()
        .any(|(_, metadata)| metadata.name == "FAMILY_house"));
    assert!(drawing
        .block_metadata_entries()
        .any(|(_, metadata)| metadata.name == "FAMILY_house_2"));
    assert_eq!(drawing.blocks().count(), 2, "two distinct local blocks");
}

#[test]
fn load_family_geom_sanitizes_stem_and_falls_back_to_family() {
    let (mut app, _session) = host();
    let command = geom_command(".rfa", Vec::new());
    // The merge helper does not validate the path; it only derives a safe name.
    let outcome = app
        .load_family_geom_imported(&command, ".rfa", fake_imported_drawing())
        .expect("merge with an empty stem");
    let applied = message_of(&outcome, "loadfamilygeom.applied");
    assert!(applied.contains("'FAMILY'"), "{applied}");
    assert!(db(&app)
        .block_metadata_entries()
        .any(|(_, metadata)| metadata.name == "FAMILY"));

    let command = geom_command("models/a|b.rfa", Vec::new());
    let outcome = app
        .load_family_geom_imported(&command, "models/a|b.rfa", fake_imported_drawing())
        .expect("merge with namespace characters in the stem");
    let applied = message_of(&outcome, "loadfamilygeom.applied");
    assert!(applied.contains("FAMILY_a_b"), "{applied}");
    assert!(db(&app)
        .block_metadata_entries()
        .any(|(_, metadata)| metadata.name == "FAMILY_a_b"));
}
