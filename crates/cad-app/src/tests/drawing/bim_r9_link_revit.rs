//! Round-9 BIM `LINKREVIT` / `LINKREVITMODEL` contracts.
//!
//! The command takes a host-supplied path and the file's bytes (it never reads
//! the filesystem) and links the Revit model as a **real external reference**:
//! the RVT connector must produce drawable geometry first, then the same
//! `plan_xref_attach` merge `-XREF ATTACH` uses creates the xref row, xref
//! block, namespaced layers/blocks, merged member entities and one identity
//! placement INSERT in one revision / one undo step.
//!
//! The repository has no redistributable RVT fixture with geometry, so the
//! success merge is exercised directly through the crate-visible
//! `Application::link_revit_imported` seam with a synthetic `ImportedDrawing`
//! (mirroring the by-face tests' use of a synthetic body). The committed
//! upstream metadata-scaffold `.rvt` proves the explicit no-geometry refusal,
//! and the synthetic family-shaped container proves a *successful* importer
//! result with zero entities is still refused rather than linked as an empty
//! xref. Every refusal is checked for zero revision, entity, xref, block, layer
//! and undo change.

#![allow(unused_imports, unused_macros)]

use super::*;
use crate::command_payload::LinkRevitCommand;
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

fn link_payload(path: &str, bytes: Vec<u8>) -> CommandPayload {
    CommandPayload::LinkRevit(LinkRevitCommand {
        path: path.to_string(),
        bytes,
    })
}

fn link_command(path: &str, bytes: Vec<u8>) -> Command {
    Command {
        schema_version: 1,
        id: CommandId::Extended(ExtendedCommandId::LinkRevit),
        document: DocumentId(1),
        viewport: ViewportId(1),
        payload: link_payload(path, bytes),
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
                message: "synthetic imported RVT preview geometry".into(),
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
fn link_revit_refuses_no_geometry_rvt_without_writing() {
    let (mut app, mut session) = host();
    assert_refusal_leaves_everything(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LinkRevit),
        link_payload("models/scaffold.rvt", NO_GEOMETRY_RVT.to_vec()),
        "linkrevit.import",
        cad_connector_rvt::NO_GEOMETRY,
    );
}

#[cfg(feature = "formats-rvt")]
#[test]
fn link_revit_refuses_metadata_only_family_result_without_faking_geometry() {
    // `RvtImporter` returns Ok for this family-shaped container with zero
    // entities; linking it as an empty xref would be a silent empty success.
    let (mut app, mut session) = host();
    assert_refusal_leaves_everything(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LinkRevit),
        link_payload("models/family.rvt", METADATA_ONLY_FAMILY.to_vec()),
        "linkrevit.import",
        cad_connector_rvt::NO_GEOMETRY,
    );
}

#[cfg(feature = "formats-rvt")]
#[test]
fn link_revit_refuses_corrupt_rvt_bytes_without_writing() {
    let (mut app, mut session) = host();
    assert_refusal_leaves_everything(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LinkRevit),
        link_payload(
            "models/broken.rte",
            b"this is not a Revit OLE container".to_vec(),
        ),
        "linkrevit.import",
        cad_connector_rvt::NOT_A_REVIT_FILE,
    );
}

#[test]
fn link_revit_refuses_bad_path_and_extension_without_writing() {
    let (mut app, mut session) = host();
    for path in [
        "",
        "   ",
        "model.dwg",
        "model",
        "bad\nname.rvt",
        "bad\tname.rte",
        ".rvt",
        "dir/model.RVT.bak",
    ] {
        assert_refusal_leaves_everything(
            &mut app,
            &mut session,
            CommandId::Extended(ExtendedCommandId::LinkRevit),
            link_payload(path, b"placeholder".to_vec()),
            "linkrevit.path",
            "",
        );
    }
    // The extension check is case-insensitive: a `.RVT` path reaches the
    // importer (which then refuses the placeholder bytes), not the path check.
    let before = snapshot(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LinkRevit),
        link_payload("models/HOUSE.RVT", b"placeholder".to_vec()),
    )
    .expect_err("placeholder bytes are not a Revit container");
    let text = format!("{error:?}");
    assert!(text.contains("linkrevit.import"), "{text}");
    assert!(!text.contains("linkrevit.path"), "{text}");
    assert_eq!(snapshot(&app), before, "the refusal writes nothing");
}

#[test]
fn link_revit_refuses_empty_bytes_and_wrong_payload_without_writing() {
    let (mut app, mut session) = host();
    assert_refusal_leaves_everything(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LinkRevit),
        link_payload("models/empty.rvt", Vec::new()),
        "linkrevit.payload",
        "",
    );
    // A payload of a different command shape is refused before any read/write.
    assert_refusal_leaves_everything(
        &mut app,
        &mut session,
        CommandId::Extended(ExtendedCommandId::LinkRevit),
        CommandPayload::None,
        "linkrevit.payload",
        "",
    );
}

#[test]
fn link_revit_merges_imported_drawing_as_xref_and_undoes_in_one_step() {
    let (mut app, mut session) = host();
    let before = snapshot(&app);
    let command = link_command("models/house.rvt", vec![1, 2, 3]);
    let outcome = app
        .link_revit_imported(&command, "models/house.rvt", fake_imported_drawing())
        .expect("the merge succeeds");
    assert!(outcome.changes.is_some(), "one combined ChangeSet");
    let after = snapshot(&app);
    assert_eq!(
        after.revision,
        Revision(before.revision.0 + 1),
        "one revision"
    );
    assert_eq!(after.undo, before.undo + 1, "one undo step");
    assert_eq!(after.xrefs, before.xrefs + 1, "one xref row");
    assert_eq!(
        after.entities,
        before.entities + 3,
        "two members + placement"
    );
    assert_eq!(after.blocks, before.blocks + 1, "one xref block");
    assert_eq!(after.layers, before.layers + 2, "two namespaced layers");

    let applied = message_of(&outcome, "linkrevit.applied");
    assert!(applied.contains("LINK_house"), "{applied}");
    assert!(applied.contains("models/house.rvt"), "{applied}");
    assert!(
        applied.contains("2 merged member entity row(s)"),
        "{applied}"
    );
    assert!(applied.contains("imported 2 entity row(s)"), "{applied}");
    // The import and merge diagnostics are preserved and summarized.
    assert!(applied.contains("import.rvt.preview_geometry"), "{applied}");
    assert!(
        applied.contains("xref.merge_tables_not_merged"),
        "{applied}"
    );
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
        let row = drawing
            .external_reference("LINK_house")
            .expect("xref row stored");
        assert_eq!(row.name, "LINK_house");
        assert_eq!(row.raw_path, "models/house.rvt");
        assert_eq!(row.resolved_path.as_deref(), Some("models/house.rvt"));
        assert!(!row.overlay, "regular attachment, never an overlay");
        assert_eq!(row.depth, 0);
        assert_eq!(
            row.status,
            cad_db::ExternalReferenceStatus::Loaded,
            "the imported geometry makes the reference loaded"
        );
        assert_eq!(row.reason, None);
        assert_eq!(row.path_type, None, "legacy Full path shape");
        let block_id = row.block.expect("provenance block");
        let metadata = drawing.block_metadata(block_id).expect("block metadata");
        assert_eq!(metadata.name, "LINK_house");
        assert_eq!(metadata.base_point, Point3::default());
        let block = drawing.block(block_id).expect("xref block row");
        assert_eq!(block.entities.len(), 2, "both imported members are merged");

        let namespaced_0 = drawing
            .layer_id_by_name("LINK_house|0")
            .expect("layer 0 is namespaced");
        let namespaced_wall = drawing
            .layer_id_by_name("LINK_house|A-WALL")
            .expect("source layer A-WALL is namespaced");
        assert!(drawing.layer_attributes(namespaced_0).xref_dependent);
        assert!(drawing.layer_attributes(namespaced_wall).xref_dependent);
        for member_id in &block.entities {
            let member = drawing.entity(*member_id).expect("member row");
            assert_eq!(member.space, SpaceId::Block(block_id));
            assert!(member.layer == namespaced_0 || member.layer == namespaced_wall);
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
            "link placement is the identity transform"
        );
    }

    // One undo removes the row, block, namespaced layers, members and INSERT.
    execute(
        &mut app,
        &mut session,
        CommandId::Undo,
        CommandPayload::None,
    )
    .expect("undo");
    let after_undo = snapshot(&app);
    assert_eq!(after_undo.xrefs, before.xrefs);
    assert_eq!(after_undo.entities, before.entities);
    assert_eq!(after_undo.blocks, before.blocks);
    assert_eq!(after_undo.layers, before.layers);
    assert_eq!(after_undo.undo, before.undo);
    assert!(db(&app).external_reference("LINK_house").is_none());
    assert!(db(&app).layer_id_by_name("LINK_house|0").is_none());
    assert!(db(&app).layer_id_by_name("LINK_house|A-WALL").is_none());

    // Redo restores the same linked rows in one step.
    execute(
        &mut app,
        &mut session,
        CommandId::Redo,
        CommandPayload::None,
    )
    .expect("redo");
    let after_redo = snapshot(&app);
    assert_eq!(after_redo.xrefs, after.xrefs);
    assert_eq!(after_redo.entities, after.entities);
    assert_eq!(after_redo.blocks, after.blocks);
    assert_eq!(after_redo.layers, after.layers);
    assert!(db(&app).external_reference("LINK_house").is_some());
    assert!(db(&app).layer_id_by_name("LINK_house|0").is_some());
}

#[test]
fn duplicate_link_paths_get_unique_names() {
    let (mut app, _session) = host();
    let first = link_command("models/house.rvt", vec![1]);
    app.link_revit_imported(&first, "models/house.rvt", fake_imported_drawing())
        .expect("first link");
    let second = link_command("other/house.rvt", vec![2]);
    let outcome = app
        .link_revit_imported(&second, "other/house.rvt", fake_imported_drawing())
        .expect("second link with the same stem");
    let applied = message_of(&outcome, "linkrevit.applied");
    assert!(applied.contains("LINK_house_2"), "{applied}");
    let drawing = db(&app);
    assert!(drawing.external_reference("LINK_house").is_some());
    assert!(drawing.external_reference("LINK_house_2").is_some());
    assert!(drawing.layer_id_by_name("LINK_house|0").is_some());
    assert!(drawing.layer_id_by_name("LINK_house_2|0").is_some());
    assert_ne!(
        drawing.external_reference("LINK_house").unwrap().block,
        drawing.external_reference("LINK_house_2").unwrap().block
    );
}

#[test]
fn link_revit_sanitizes_stem_and_falls_back_to_rvt() {
    let (mut app, _session) = host();
    let command = link_command(".rvt", Vec::new());
    // The merge helper does not validate the path; it only derives a safe name.
    let outcome = app
        .link_revit_imported(&command, ".rvt", fake_imported_drawing())
        .expect("merge with an empty stem");
    let applied = message_of(&outcome, "linkrevit.applied");
    assert!(applied.contains("LINK_RVT"), "{applied}");
    assert!(db(&app).external_reference("LINK_RVT").is_some());

    let command = link_command("models/a|b.rvt", Vec::new());
    let outcome = app
        .link_revit_imported(&command, "models/a|b.rvt", fake_imported_drawing())
        .expect("merge with namespace characters in the stem");
    let applied = message_of(&outcome, "linkrevit.applied");
    assert!(applied.contains("LINK_a_b"), "{applied}");
    assert!(db(&app).external_reference("LINK_a_b").is_some());
}
