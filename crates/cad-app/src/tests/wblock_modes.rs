//! `WBLOCK *` whole-drawing and `WBLOCK SELECT` selection-mode contracts.
//!
//! The application half exports the live drawing or a temporary selection
//! database through the connector registry and hands the bytes to the session.
//! These tests call the command directly, re-import the written DXF through the
//! real connector and assert that the whole drawing survives or that only the
//! selected entities plus their dependency closure are written. Every refusal
//! must leave the drawing Arc identical, the revision unchanged, no history
//! entry, no export bytes in the handoff slot and no file on disk.

use crate::host::ExportOptions;
use crate::import::{FormatImporter, ImportLimits, ImportRequest, Importer};
use crate::{WBlockCommand, WBlockMode};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, EntityColor, Layer, Layout, Style,
};
use cad_domain::{
    AttributeDefinition, AttributeFlags, AttributeText, BlockId, DatabaseId, EntityId,
    InstancePath, LayerId, LayoutId, ObjectId, Point3, Revision, SelectionRef, SemanticGeometry,
    SpaceId, StyleId, SubElementId, Transform3,
};

use super::*;

fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

fn line_entity(id: u128, layer: LayerId, space: SpaceId, order: i64) -> DbEntity {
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
            start: p(0.0, 0.0),
            end: p(10.0, 0.0),
        },
        draw_order: order,
    }
}

fn insert_entity(id: u128, layer: LayerId, space: SpaceId, block: u128, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::Insert {
            block: BlockId(block),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        draw_order: order,
    }
}

fn attdef_entity(id: u128, layer: LayerId, space: SpaceId, tag: &str, order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbAttributeDefinition".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer,
        space,
        geometry: SemanticGeometry::AttributeDefinition(Box::new(AttributeDefinition {
            tag: tag.into(),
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
        draw_order: order,
    }
}

/// A clean whole-drawing/selection fixture:
/// * blocks `PARTS` → nested `SUB`, plus an unrelated `OTHER`;
/// * model-space entities: LINE 30 (explicit colour), INSERT 31 of `PARTS`,
///   LINE 32 on `EXTRA`, ATTDEF 34;
/// * paper-space LINE 40 on layer `0`.
fn modes_drawing() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [
        (LayerId(0), "0"),
        (LayerId(3), "PARTS"),
        (LayerId(4), "NESTED"),
        (LayerId(5), "EXTRA"),
    ] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_layout(Layout {
        id: LayoutId(1),
        name: "Layout1".into(),
        viewports: Vec::new(),
    })
    .unwrap();
    b.insert_style(Style {
        id: StyleId(1),
        name: "Standard".into(),
        resource_keys: Vec::new(),
    })
    .unwrap();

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
    b.insert_block(BlockDefinition {
        id: BlockId(4),
        entities: vec![EntityId(20)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(4), "OTHER", p(0.0, 0.0))
        .unwrap();

    b.insert_entity(line_entity(10, LayerId(3), SpaceId::Block(BlockId(2)), 0))
        .unwrap();
    b.insert_entity(attdef_entity(
        11,
        LayerId(3),
        SpaceId::Block(BlockId(2)),
        "TAG",
        1,
    ))
    .unwrap();
    b.insert_entity(insert_entity(
        13,
        LayerId(3),
        SpaceId::Block(BlockId(2)),
        3,
        2,
    ))
    .unwrap();
    b.insert_entity(line_entity(12, LayerId(4), SpaceId::Block(BlockId(3)), 0))
        .unwrap();
    b.insert_entity(line_entity(20, LayerId(3), SpaceId::Block(BlockId(4)), 0))
        .unwrap();

    b.insert_entity(line_entity(30, LayerId(3), SpaceId::Model, 0))
        .unwrap();
    b.insert_entity(insert_entity(31, LayerId(3), SpaceId::Model, 2, 1))
        .unwrap();
    b.insert_entity(line_entity(32, LayerId(5), SpaceId::Model, 2))
        .unwrap();
    b.insert_entity(attdef_entity(34, LayerId(3), SpaceId::Model, "SELTAG", 3))
        .unwrap();
    b.insert_entity(line_entity(40, LayerId(0), SpaceId::Paper(LayoutId(1)), 0))
        .unwrap();
    b.set_entity_render_attributes(
        EntityId(30),
        cad_db::EntityRenderAttributes {
            color: EntityColor::Explicit([10, 20, 30]),
            ..Default::default()
        },
    )
    .unwrap();
    b.finish().unwrap()
}

fn app_with_modes_fixture() -> (
    Application,
    SessionState,
    std::sync::Arc<cad_db::DrawingDatabase>,
) {
    app_with_drawing(std::sync::Arc::new(modes_drawing()))
}

/// A minimal drawing for the experimental DWG writer: model-space LINE and
/// INSERT plus the `PARTS` definition, no paper space or ATTDEF.
fn dwg_drawing() -> cad_db::DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    for (id, name) in [(LayerId(0), "0"), (LayerId(3), "PARTS")] {
        b.insert_layer(Layer {
            id,
            name: name.into(),
            visible: true,
        })
        .unwrap();
    }
    b.insert_block(BlockDefinition {
        id: BlockId(2),
        entities: vec![EntityId(10)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.set_block_metadata(BlockId(2), "PARTS", p(0.0, 0.0))
        .unwrap();
    b.insert_entity(line_entity(10, LayerId(3), SpaceId::Block(BlockId(2)), 0))
        .unwrap();
    b.insert_entity(line_entity(30, LayerId(3), SpaceId::Model, 0))
        .unwrap();
    b.insert_entity(insert_entity(31, LayerId(3), SpaceId::Model, 2, 1))
        .unwrap();
    b.finish().unwrap()
}

fn app_with_drawing(
    drawing: std::sync::Arc<cad_db::DrawingDatabase>,
) -> (
    Application,
    SessionState,
    std::sync::Arc<cad_db::DrawingDatabase>,
) {
    let (mut app, session) = application_with_document();
    app.workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = drawing.clone();
    (app, session, drawing)
}

fn select_entities(session: &mut SessionState, refs: Vec<SelectionRef>) {
    session.selection.replace(refs);
}

fn model_ref(entity: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(1),
        entity: EntityId(entity),
        instance: InstancePath::default(),
        sub_element: None,
    }
}

fn wblock_payload(mode: WBlockMode, block: &str, path: &str) -> CommandPayload {
    CommandPayload::WBlock(Box::new(WBlockCommand {
        mode,
        block: block.into(),
        path: path.into(),
        options: ExportOptions::default(),
    }))
}

fn wblock_mode_command(mode: WBlockMode, path: &str) -> Command {
    command(
        CommandId::Extended(ExtendedCommandId::WBlock),
        wblock_payload(mode, "", path),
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

fn reimport(path: &std::path::Path) -> cad_db::DrawingDatabase {
    let bytes = std::fs::read(path).expect("the exported file exists");
    let request = ImportRequest {
        document: DocumentId(9),
        database: DatabaseId(9),
        bytes: std::sync::Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    FormatImporter::new()
        .import(&request, &|| false)
        .expect("the exported DXF re-imports")
        .database
}

#[test]
fn wblock_whole_drawing_exports_entities_layers_and_blocks_and_reimports() {
    let (mut app, mut session, source) = app_with_modes_fixture();
    let dir = temp_dir("whole");
    let path = dir.join("whole.dxf");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let outcome = app
        .execute(
            &mut session,
            wblock_mode_command(WBlockMode::WholeDrawing, &path.to_string_lossy()),
        )
        .expect("whole-drawing WBLOCK succeeds");
    assert!(outcome.changes.is_none(), "no ChangeSet");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision,
        "whole-drawing WBLOCK bumps no revision"
    );
    assert!(!app.can_undo(&DocumentId(1)), "no history entry");
    assert!(
        std::sync::Arc::ptr_eq(&source, &app.workspace.documents[&DocumentId(1)].drawing),
        "the source drawing Arc is untouched"
    );
    let output = app.take_wblock_output().expect("export bytes");
    assert_eq!(output.mode, WBlockMode::WholeDrawing);
    assert_eq!(output.block, "");
    assert_eq!(output.format, crate::WBlockFormat::Dxf);
    assert!(!output.experimental);
    assert_eq!(output.entity_count, 4, "four model-space entities");
    assert_eq!(output.block_count, 3, "PARTS, SUB and OTHER");
    assert_eq!(output.path, path.to_string_lossy());
    std::fs::write(&path, &output.bytes).expect("write exported DXF");

    let db = reimport(&path);
    assert_eq!(
        db.model_space().len(),
        4,
        "the model-space entities survive (paper space is not part of the model export)"
    );
    let parts = db.block_by_name("PARTS").expect("PARTS survives");
    assert!(db.block_by_name("SUB").is_some(), "nested SUB survives");
    assert_eq!(parts.entities.len(), 3, "line, ATTDEF and nested INSERT");
    let layer_names: Vec<&str> = db.layers().map(|layer| layer.name.as_str()).collect();
    for wanted in ["PARTS", "NESTED", "EXTRA"] {
        assert!(layer_names.contains(&wanted), "{wanted}: {layer_names:?}");
    }
    assert!(db.model_space().iter().any(|entity| {
        matches!(&entity.geometry, SemanticGeometry::Insert { block, .. } if *block == parts.id)
    }));
    assert!(db.model_space().iter().any(|entity| {
        matches!(&entity.geometry, SemanticGeometry::AttributeDefinition(def) if def.tag == "SELTAG")
    }));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_selection_exports_only_the_selected_entities_and_dependencies() {
    let (mut app, mut session, source) = app_with_modes_fixture();
    let dir = temp_dir("selection");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();

    // Selecting the LINE writes only that entity (and its layer).
    let line_path = dir.join("line.dxf");
    select_entities(&mut session, vec![model_ref(30)]);
    let outcome = app
        .execute(
            &mut session,
            wblock_mode_command(WBlockMode::Selection, &line_path.to_string_lossy()),
        )
        .expect("selection WBLOCK succeeds");
    assert!(outcome.changes.is_none(), "no ChangeSet");
    assert_eq!(
        app.workspace.documents[&DocumentId(1)].drawing.revision(),
        before_revision,
        "selection WBLOCK bumps no revision"
    );
    assert!(!app.can_undo(&DocumentId(1)), "no history entry");
    let output = app.take_wblock_output().expect("export bytes");
    assert_eq!(output.mode, WBlockMode::Selection);
    assert_eq!(output.block, "");
    assert_eq!(output.entity_count, 1);
    assert_eq!(
        output.block_count, 0,
        "the LINE reaches no block definition"
    );
    std::fs::write(&line_path, &output.bytes).expect("write exported DXF");
    let db = reimport(&line_path);
    assert_eq!(db.model_space().len(), 1, "only the selected LINE");
    assert!(matches!(
        &db.model_space()[0].geometry,
        SemanticGeometry::Line { .. }
    ));
    assert!(
        db.block_by_name("PARTS").is_none(),
        "an unselected block definition is not exported"
    );
    assert!(db.block_by_name("OTHER").is_none());
    let layer_names: Vec<&str> = db.layers().map(|layer| layer.name.as_str()).collect();
    assert!(layer_names.contains(&"PARTS"), "{layer_names:?}");
    assert!(!layer_names.contains(&"NESTED"), "{layer_names:?}");
    assert!(!layer_names.contains(&"EXTRA"), "{layer_names:?}");

    // Selecting the INSERT brings PARTS, its nested SUB definition and member layers.
    let insert_path = dir.join("insert.dxf");
    select_entities(&mut session, vec![model_ref(31)]);
    app.execute(
        &mut session,
        wblock_mode_command(WBlockMode::Selection, &insert_path.to_string_lossy()),
    )
    .expect("INSERT selection WBLOCK succeeds");
    let output = app.take_wblock_output().expect("export bytes");
    assert_eq!(output.entity_count, 1);
    assert_eq!(output.block_count, 2, "PARTS plus the nested SUB");
    std::fs::write(&insert_path, &output.bytes).expect("write exported DXF");
    let db = reimport(&insert_path);
    assert_eq!(db.model_space().len(), 1);
    let parts = db
        .block_by_name("PARTS")
        .expect("PARTS dependency survives");
    assert!(db.block_by_name("SUB").is_some(), "nested SUB survives");
    assert!(
        db.block_by_name("OTHER").is_none(),
        "an unrelated block definition is not exported"
    );
    assert_eq!(parts.entities.len(), 3, "line, ATTDEF and nested INSERT");
    assert!(matches!(
        &db.model_space()[0].geometry,
        SemanticGeometry::Insert { block, .. } if *block == parts.id
    ));
    let layer_names: Vec<&str> = db.layers().map(|layer| layer.name.as_str()).collect();
    assert!(layer_names.contains(&"PARTS"), "{layer_names:?}");
    assert!(layer_names.contains(&"NESTED"), "{layer_names:?}");
    assert!(!layer_names.contains(&"EXTRA"), "{layer_names:?}");
    assert!(
        std::sync::Arc::ptr_eq(&source, &app.workspace.documents[&DocumentId(1)].drawing),
        "the source drawing Arc is untouched"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_selection_temporary_database_carries_render_attributes_attdef_and_block_closure() {
    let drawing = modes_drawing();
    let (temporary, closure) =
        crate::app_wblock::build_wblock_selection_database(&drawing, &[EntityId(30), EntityId(34)])
            .expect("the selection database builds");
    assert!(closure.is_empty(), "a LINE and an ATTDEF reach no block");
    assert_eq!(temporary.model_space().len(), 2);
    assert_eq!(
        temporary.entity_render_attributes(EntityId(30)).color,
        EntityColor::Explicit([10, 20, 30]),
        "stored render attributes are copied"
    );
    assert!(temporary.entities().any(|entity| {
        matches!(&entity.geometry, SemanticGeometry::AttributeDefinition(def) if def.tag == "SELTAG")
    }));
    let layer_names: Vec<&str> = temporary
        .layers()
        .map(|layer| layer.name.as_str())
        .collect();
    assert!(layer_names.contains(&"PARTS"), "{layer_names:?}");
    assert!(!layer_names.contains(&"NESTED"), "{layer_names:?}");

    let (temporary, closure) =
        crate::app_wblock::build_wblock_selection_database(&drawing, &[EntityId(31)])
            .expect("the INSERT selection database builds");
    let names: Vec<String> = closure
        .iter()
        .filter_map(|id| {
            temporary
                .block_metadata(*id)
                .map(|metadata| metadata.name.clone())
        })
        .collect();
    assert_eq!(names, vec!["PARTS".to_string(), "SUB".to_string()]);
    let parts = temporary
        .block_by_name("PARTS")
        .expect("PARTS is in the temporary database");
    assert_eq!(parts.entities.len(), 3);
    assert!(temporary.block_by_name("SUB").is_some());
    assert!(temporary.block_by_name("OTHER").is_none());
}

#[test]
fn wblock_selection_refuses_empty_paper_member_sub_element_foreign_and_missing_without_writing() {
    let (mut app, mut session, source) = app_with_modes_fixture();
    let dir = temp_dir("selection-refuse");
    let path = dir.join("refused.dxf");
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let cases: Vec<(&str, Vec<SelectionRef>)> = vec![
        ("wblock.selection_empty", Vec::new()),
        ("wblock.selection_space", vec![model_ref(10)]),
        ("wblock.selection_space", vec![model_ref(40)]),
        (
            "wblock.not_addressable",
            vec![SelectionRef {
                document: DocumentId(1),
                entity: EntityId(30),
                instance: InstancePath(vec![EntityId(31)]),
                sub_element: None,
            }],
        ),
        (
            "wblock.not_addressable",
            vec![SelectionRef {
                document: DocumentId(1),
                entity: EntityId(30),
                instance: InstancePath::default(),
                sub_element: Some(SubElementId {
                    source_key: "face:0".into(),
                    topology_revision: Revision(0),
                }),
            }],
        ),
        (
            "wblock.foreign_document",
            vec![SelectionRef {
                document: DocumentId(2),
                entity: EntityId(30),
                instance: InstancePath::default(),
                sub_element: None,
            }],
        ),
        ("wblock.missing", vec![model_ref(999)]),
    ];
    for (expected, refs) in cases {
        select_entities(&mut session, refs);
        let error = app
            .execute(
                &mut session,
                wblock_mode_command(WBlockMode::Selection, &path.to_string_lossy()),
            )
            .expect_err("the selection is refused");
        let text = format!("{error:?}");
        assert!(text.contains(expected), "{expected}: {text}");
        assert!(
            app.take_wblock_output().is_none(),
            "a refusal leaves no export bytes"
        );
        assert!(!path.exists(), "a refused export creates no file");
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
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn wblock_whole_and_selection_keep_the_path_and_extension_refusals() {
    let (mut app, mut session, source) = app_with_modes_fixture();
    select_entities(&mut session, vec![model_ref(30)]);
    let before_revision = app.workspace.documents[&DocumentId(1)].drawing.revision();
    let cases: [(WBlockMode, &str, &str); 8] = [
        (WBlockMode::WholeDrawing, "out.stl", "wblock.extension"),
        (WBlockMode::WholeDrawing, "/tmp/out", "wblock.path"),
        (WBlockMode::WholeDrawing, "/tmp/dir/", "wblock.path"),
        (WBlockMode::WholeDrawing, "out\u{0}.dxf", "wblock.path"),
        (WBlockMode::WholeDrawing, "   ", "wblock.path"),
        (WBlockMode::Selection, "out.stl", "wblock.extension"),
        (WBlockMode::Selection, "/tmp/out", "wblock.path"),
        (WBlockMode::Selection, "/tmp/dir/", "wblock.path"),
    ];
    for (mode, path, expected) in cases {
        let error = app
            .execute(&mut session, wblock_mode_command(mode, path))
            .expect_err("the destination is refused");
        let text = format!("{error:?}");
        assert!(text.contains(expected), "{mode:?}/{path:?}: {text}");
        assert!(app.take_wblock_output().is_none());
        assert_eq!(
            app.workspace.documents[&DocumentId(1)].drawing.revision(),
            before_revision
        );
        assert!(std::sync::Arc::ptr_eq(
            &source,
            &app.workspace.documents[&DocumentId(1)].drawing
        ));
    }
}

#[test]
fn wblock_whole_and_selection_dwg_report_the_experimental_writer() {
    let (mut app, mut session, _source) = app_with_drawing(std::sync::Arc::new(dwg_drawing()));
    let dir = temp_dir("modes-dwg");
    let whole = dir.join("whole.dwg");
    app.execute(
        &mut session,
        wblock_mode_command(WBlockMode::WholeDrawing, &whole.to_string_lossy()),
    )
    .expect("whole-drawing WBLOCK DWG succeeds");
    let output = app.take_wblock_output().expect("bytes");
    assert_eq!(output.mode, WBlockMode::WholeDrawing);
    assert_eq!(output.format, crate::WBlockFormat::Dwg);
    assert!(output.experimental, "DWG is the experimental writer");
    assert!(output.bytes.starts_with(b"AC1032"));
    std::fs::write(&whole, &output.bytes).expect("write exported DWG");

    select_entities(&mut session, vec![model_ref(30)]);
    let selected = dir.join("selected.dwg");
    app.execute(
        &mut session,
        wblock_mode_command(WBlockMode::Selection, &selected.to_string_lossy()),
    )
    .expect("selection WBLOCK DWG succeeds");
    let output = app.take_wblock_output().expect("bytes");
    assert_eq!(output.mode, WBlockMode::Selection);
    assert_eq!(output.format, crate::WBlockFormat::Dwg);
    assert!(output.experimental);
    assert!(output.bytes.starts_with(b"AC1032"));
    std::fs::write(&selected, &output.bytes).expect("write exported DWG");
    let _ = std::fs::remove_dir_all(&dir);
}
