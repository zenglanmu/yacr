//! `WBLOCK` / `-WBLOCK <block-name> <path.dxf|path.dwg>` contracts.
//!
//! The application half builds a temporary block-only database, exports it
//! through the connector registry and hands the bytes to the session. These
//! tests call the command directly, read the bytes from the handoff slot, write
//! them to a temporary path and re-import them through the real connector:
//! the standalone file must carry the selected block definition (plus the nested
//! definitions its members reach) and its members, and must not carry the
//! source drawing's unrelated model/block/table content as entities.
//!
//! Every refusal must leave the drawing Arc identical, the revision unchanged,
//! no history entry and no export bytes in the handoff slot.

use crate::host::ExportOptions;
use crate::import::{FormatImporter, ImportLimits, ImportRequest, Importer};
use crate::{WBlockCommand, WBlockMode};
use cad_db::{BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, Layer, Style};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, BlockId, DatabaseId, EntityId, LayerId,
    ObjectId, Point3, Revision, SemanticGeometry, SpaceId, StyleId,
};

use super::*;

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn fixture_drawing() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layer(Layer {
        id: LayerId(3),
        name: "PARTS".into(),
        visible: true,
    })
    .unwrap();
    b.insert_layer(Layer {
        id: LayerId(4),
        name: "NESTED".into(),
        visible: true,
    })
    .unwrap();
    b.insert_style(Style {
        id: StyleId(1),
        name: "Standard".into(),
        resource_keys: Vec::new(),
    })
    .unwrap();

    // The outer block `PARTS` has a LINE, an ATTDEF and an INSERT of `SUB`.
    b.insert_block(BlockDefinition {
        id: BlockId(2),
        entities: vec![EntityId(10), EntityId(11), EntityId(13)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(2), "PARTS", p(5.0, 5.0))
        .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(3),
        entities: vec![EntityId(12)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(3), "SUB", p(0.0, 0.0))
        .unwrap();
    // An unrelated definition that must not be written.
    b.insert_block(BlockDefinition {
        id: BlockId(4),
        entities: vec![EntityId(20)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(4), "OTHER", p(0.0, 0.0))
        .unwrap();
    // A definition whose member INSERT names a block id that does not exist:
    // WBLOCK refuses it by name before exporting anything.
    b.insert_block(BlockDefinition {
        id: BlockId(5),
        entities: vec![EntityId(21)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(5), "BROKEN", p(0.0, 0.0))
        .unwrap();

    let line = |id, layer, block, start, end, order| DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space: SpaceId::Block(block),
        geometry: SemanticGeometry::Line { start, end },
        draw_order: order,
    };
    b.insert_entity(line(
        10,
        LayerId(3),
        BlockId(2),
        p(0.0, 0.0),
        p(10.0, 0.0),
        0,
    ))
    .unwrap();
    b.insert_entity(line(
        12,
        LayerId(4),
        BlockId(3),
        p(0.0, 0.0),
        p(0.0, 2.0),
        0,
    ))
    .unwrap();
    b.insert_entity(line(
        20,
        LayerId(3),
        BlockId(4),
        p(9.0, 9.0),
        p(11.0, 9.0),
        0,
    ))
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(21),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(21),
        layer: LayerId(3),
        space: SpaceId::Block(BlockId(5)),
        geometry: SemanticGeometry::Insert {
            block: BlockId(99),
            transform: cad_domain::Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: 0,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(11),
            type_key: "AcDbAttributeDefinition".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(11),
        layer: LayerId(3),
        space: SpaceId::Block(BlockId(2)),
        geometry: SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
            tag: "TAG".into(),
            prompt: "Prompt".into(),
            default_value: "DEFAULT".into(),
            flags: AttributeFlags::default(),
            order: 0,
            text: AttributeText {
                position: p(2.0, 3.0),
                style: StyleId(1),
                ..AttributeText::default()
            },
            single_line_value: None,
            source_handle: None,
        })),
        draw_order: 1,
    })
    .unwrap();
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(13),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(13),
        layer: LayerId(3),
        space: SpaceId::Block(BlockId(2)),
        geometry: SemanticGeometry::Insert {
            block: BlockId(3),
            transform: cad_domain::Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: 2,
    })
    .unwrap();

    // Source model space contains an unrelated LINE that must never be copied
    // into the standalone file.
    b.insert_entity(DbEntity {
        object: DbObject {
            id: ObjectId(30),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(30),
        layer: LayerId(3),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: p(0.0, 0.0),
            end: p(1.0, 1.0),
        },
        draw_order: 0,
    })
    .unwrap();
    b.finish().unwrap()
}

fn app_with_fixture() -> (
    Application,
    SessionState,
    std::sync::Arc<cad_db::DrawingDatabase>,
) {
    let (mut app, session) = application_with_document();
    let drawing = std::sync::Arc::new(fixture_drawing());
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = drawing.clone();
    (app, session, drawing)
}

fn wblock_payload(mode: WBlockMode, block: &str, path: &str) -> CommandPayload {
    CommandPayload::WBlock(Box::new(WBlockCommand {
        mode,
        block: block.into(),
        path: path.into(),
        options: ExportOptions::default(),
    }))
}

fn wblock_command(block: &str, path: &str) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::WBlock),
        wblock_payload(WBlockMode::Block, block, path),
    )
}

fn temp_dir(label: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock after epoch")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "yacr-wblock-{label}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

#[test]
fn wblock_exports_the_block_definition_and_nested_blocks_and_reimports() {
    let (mut app, mut session, source) = app_with_fixture();
    let dir = temp_dir("dxf");
    let path = dir.join("parts.dxf");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = app
        .execute(
            &mut session,
            wblock_command("PARTS", &path.to_string_lossy()),
        )
        .expect("WBLOCK succeeds");
    assert!(outcome.changes.is_none(), "no ChangeSet");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision,
        "WBLOCK bumps no revision"
    );
    assert!(!app.can_undo(&DocumentId(1)), "WBLOCK records no history");
    assert!(
        std::sync::Arc::ptr_eq(&source, &app.workspace.documents[&DocumentId(1)].drawing),
        "the source drawing Arc is untouched"
    );

    let output = app
        .take_wblock_output()
        .expect("the export bytes are handed to the session");
    assert_eq!(output.block, "PARTS");
    assert_eq!(output.format, crate::WBlockFormat::Dxf);
    assert_eq!(output.block_count, 2, "PARTS plus the nested SUB");
    assert!(
        !output.partial,
        "the synthetic fixture is fully representable"
    );
    assert!(!output.experimental);
    assert_eq!(output.path, path.to_string_lossy());
    assert!(
        app.take_wblock_output().is_none(),
        "the slot is consumed once"
    );
    std::fs::write(&path, &output.bytes).expect("write exported DXF");

    let bytes = std::fs::read(&path).expect("the file exists");
    let request = ImportRequest {
        document: DocumentId(9),
        database: DatabaseId(9),
        bytes: std::sync::Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let imported = FormatImporter::new()
        .import(&request, &|| false)
        .expect("the exported DXF re-imports");
    let db = imported.database;
    let parts = db
        .block_by_name("PARTS")
        .expect("PARTS definition survives");
    let sub = db
        .block_by_name("SUB")
        .expect("nested SUB definition survives");
    assert_eq!(parts.entities.len(), 3, "line, ATTDEF and nested INSERT");
    assert_eq!(sub.entities.len(), 1, "the nested LINE");
    assert!(
        db.block_by_name("OTHER").is_none(),
        "an unrelated block is not written"
    );
    assert!(
        db.entities().all(|entity| entity.space != SpaceId::Model || {
            matches!(&entity.geometry, SemanticGeometry::Insert { block, .. } if *block == parts.id)
        }),
        "the only model-space content is the placement INSERT of PARTS"
    );
    assert_eq!(
        db.model_space().len(),
        1,
        "the source model LINE is not copied into the standalone file"
    );
    assert!(
        db.block_entities(parts.id)
            .iter()
            .any(|entity| matches!(&entity.geometry, SemanticGeometry::AttributeDefinition(def) if def.tag == "TAG")),
        "the ATTDEF member survives"
    );
    let layer_names: Vec<&str> = db.layers().map(|layer| layer.name.as_str()).collect();
    assert!(layer_names.contains(&"PARTS"), "{layer_names:?}");
    assert!(layer_names.contains(&"NESTED"), "{layer_names:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_dwg_is_written_by_the_experimental_writer() {
    let (mut app, mut session, _source) = app_with_fixture();
    let dir = temp_dir("dwg");
    let path = dir.join("parts.dwg");
    app.execute(
        &mut session,
        wblock_command("PARTS", &path.to_string_lossy()),
    )
    .expect("WBLOCK DWG succeeds");
    let output = app.take_wblock_output().expect("bytes");
    assert_eq!(output.format, crate::WBlockFormat::Dwg);
    assert!(output.experimental, "DWG is the experimental writer");
    assert!(!output.bytes.is_empty());
    assert!(
        output.bytes.starts_with(b"AC1032"),
        "the upstream DWG writer always writes AC1032"
    );
    std::fs::write(&path, &output.bytes).expect("write exported DWG");
    assert!(path.exists());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_refuses_unknown_blocks_and_bad_paths_without_writing_or_changing() {
    let (mut app, mut session, source) = app_with_fixture();
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let cases: [(&str, &str, &str); 8] = [
        ("NOPE", "out.dxf", "wblock.unknown_block"),
        ("BROKEN", "out.dxf", "wblock.unknown_nested_block"),
        ("PARTS", "out.stl", "wblock.extension"),
        ("PARTS", "/tmp/out", "wblock.path"),
        ("PARTS", "/tmp/dir/", "wblock.path"),
        ("PARTS", "out\u{0}.dxf", "wblock.path"),
        ("BAD|NAME", "out.dxf", "wblock.block_name"),
        (" ", "out.dxf", "wblock.block_name"),
    ];
    for (block, path, expected) in cases {
        let error = app
            .execute(&mut session, wblock_command(block, path))
            .expect_err("the request is refused");
        let text = format!("{error:?}");
        assert!(text.contains(expected), "{block:?}/{path:?}: {text}");
        assert!(
            app.take_wblock_output().is_none(),
            "a refusal leaves no export bytes"
        );
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before_revision
        );
        assert!(!app.can_undo(&DocumentId(1)));
        assert!(std::sync::Arc::ptr_eq(
            &source,
            &app.workspace.documents[&DocumentId(1)].drawing
        ));
    }
}

#[test]
fn bare_wblock_and_dash_wblock_keep_their_published_refusals() {
    let (mut app, mut session, _source) = app_with_fixture();
    for (ext, expected) in [
        (
            ExtendedCommandId::WBlock,
            "wblock.unsupported: writing a block definition to a separate drawing file is not implemented",
        ),
        (
            ExtendedCommandId::DashWBlock,
            "-wblock.unsupported: writing a block definition to a separate drawing file is not implemented",
        ),
    ] {
        let error = app
            .execute(
                &mut session,
                command(CommandId::Extended(ext), CommandPayload::None),
            )
            .expect_err("the bare selector is refused");
        assert!(format!("{error:?}").contains(expected), "{error:?}");
        assert!(app.take_wblock_output().is_none());
    }
}
