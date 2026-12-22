//! `ADCINSERT` source extraction contracts.
//!
//! The fixtures are synthetic drawings written by acadrust's own writers, so
//! the bytes are real drawings. The tests pin: an ordinary block plus its nested
//! block and layer/linetype/text-style dependencies, the stable missing-block
//! refusal, and the zero-data refusals for dynamic blocks.

use super::*;
use crate::design_center_insert::{
    extract_block_from_database, extract_design_center_block, ADCINSERT_BLOCK_MISSING,
    ADCINSERT_BLOCK_UNSUPPORTED,
};
use cad_db::{
    BlockDefinition, DbEntity, DbObject, DrawingDatabaseBuilder, DynamicBlockVisibility, Layer,
};
use cad_domain::{
    BlockId, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, Transform3,
};

/// A synthetic source drawing:
///
/// * linetype `DASHED` (dash + gap);
/// * layer `WALLS` using `DASHED`;
/// * text style `NOTES` (`txt.shx`);
/// * block `INNER` with one line on `WALLS`;
/// * block `TITLE` with one line on `WALLS`, one TEXT using `NOTES`, and one
///   INSERT of `INNER`.
fn source_document() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();

    let mut dashed = acadrust::tables::LineType::new("DASHED");
    dashed.add_element(acadrust::tables::LineTypeElement::dash(0.5));
    dashed.add_element(acadrust::tables::LineTypeElement::space(0.25));
    dashed.pattern_length = 0.75;
    doc.line_types.add_or_replace(dashed);

    let mut walls = acadrust::tables::Layer::new("WALLS");
    walls.line_type = "DASHED".to_string();
    doc.layers.add_or_replace(walls);

    let mut notes = acadrust::tables::TextStyle::new("NOTES");
    notes.handle = doc.allocate_handle();
    notes.font_file = "txt.shx".to_string();
    doc.text_styles.add_or_replace(notes);

    let inner_handle = doc.allocate_handle();
    let mut inner_record = acadrust::tables::BlockRecord::new("INNER");
    inner_record.handle = inner_handle;
    doc.block_records
        .add(inner_record)
        .expect("add INNER record");
    let mut inner_line = acadrust::entities::Line::new();
    inner_line.start = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    inner_line.end = acadrust::types::Vector3::new(1.0, 0.0, 0.0);
    inner_line.common.layer = "WALLS".to_string();
    inner_line.common.owner_handle = inner_handle;
    doc.add_entity(EntityType::Line(inner_line))
        .expect("add INNER member");

    let title_handle = doc.allocate_handle();
    let mut title_record = acadrust::tables::BlockRecord::new("TITLE");
    title_record.handle = title_handle;
    doc.block_records
        .add(title_record)
        .expect("add TITLE record");
    let mut line = acadrust::entities::Line::new();
    line.start = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    line.end = acadrust::types::Vector3::new(2.0, 0.0, 0.0);
    line.common.layer = "WALLS".to_string();
    line.common.owner_handle = title_handle;
    doc.add_entity(EntityType::Line(line))
        .expect("add TITLE line");
    let mut text = acadrust::entities::Text::new();
    text.value = "TITLE".to_string();
    text.style = "NOTES".to_string();
    text.common.layer = "WALLS".to_string();
    text.common.owner_handle = title_handle;
    doc.add_entity(EntityType::Text(text))
        .expect("add TITLE text");
    let mut nested =
        acadrust::entities::Insert::new("INNER", acadrust::types::Vector3::new(1.0, 1.0, 0.0));
    nested.common.layer = "WALLS".to_string();
    nested.common.owner_handle = title_handle;
    doc.add_entity(EntityType::Insert(nested))
        .expect("add TITLE nested insert");
    doc
}

fn dxf_bytes() -> Vec<u8> {
    acadrust::DxfWriter::new(&source_document())
        .write_to_vec()
        .expect("write synthetic DXF")
}

#[test]
fn a_block_extracts_with_nested_blocks_and_dependency_rows() {
    let bundle =
        extract_design_center_block("plan.dxf", &dxf_bytes(), "TITLE").expect("extract TITLE");
    assert_eq!(bundle.top_block, "TITLE");
    let names: Vec<&str> = bundle
        .blocks
        .iter()
        .map(|block| block.name.as_str())
        .collect();
    assert!(names.contains(&"TITLE"), "{names:?}");
    assert!(names.contains(&"INNER"), "{names:?}");

    let title = bundle
        .blocks
        .iter()
        .find(|block| block.name == "TITLE")
        .expect("TITLE block");
    assert_eq!(title.members.len(), 3);
    assert_eq!(title.display_states.len(), 3);

    assert!(
        bundle
            .dependencies
            .layers
            .iter()
            .any(|row| row.layer.name == "WALLS"),
        "the WALLS layer dependency is copied"
    );
    let walls = bundle
        .dependencies
        .layers
        .iter()
        .find(|row| row.layer.name == "WALLS")
        .expect("WALLS row");
    assert_eq!(walls.attributes.linetype, "DASHED");
    assert!(
        bundle
            .dependencies
            .linetypes
            .iter()
            .any(|row| row.name == "DASHED"),
        "the DASHED linetype dependency is copied"
    );
    assert!(
        bundle
            .dependencies
            .text_styles
            .iter()
            .any(|row| row.style.name == "NOTES"),
        "the NOTES text style dependency is copied"
    );

    // Every referenced style id and nested block id belongs to the bundle.
    let style_ids: Vec<StyleId> = bundle
        .dependencies
        .text_styles
        .iter()
        .map(|row| row.style.id)
        .collect();
    let block_ids: Vec<BlockId> = bundle.blocks.iter().map(|block| block.source_id).collect();
    for member in &title.members {
        match &member.geometry {
            SemanticGeometry::Text { style, .. } => {
                assert!(
                    style_ids.contains(style),
                    "text style {style:?} must be in the bundle"
                )
            }
            SemanticGeometry::Insert { block, .. } => {
                assert!(
                    block_ids.contains(block),
                    "nested block {block:?} must be in the bundle"
                )
            }
            _ => {}
        }
    }
}

#[test]
fn an_unknown_block_refuses_by_name() {
    let error = extract_design_center_block("plan.dxf", &dxf_bytes(), "NOPE")
        .expect_err("unknown block must be refused");
    assert!(error.starts_with(ADCINSERT_BLOCK_MISSING), "{error}");
}

#[test]
fn a_dynamic_block_is_refused_without_returning_rows() {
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
            id: BlockId(1),
            entities: Vec::new(),
            dynamic_visibility: Some(DynamicBlockVisibility {
                member_entities: Vec::new(),
                states: Vec::new(),
                active_state: None,
            }),
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(1), "DYN", Point3::default())
        .unwrap();
    let db = builder.finish().expect("valid fixture");
    let error = extract_block_from_database(&db, "DYN").expect_err("dynamic block must be refused");
    assert!(error.starts_with(ADCINSERT_BLOCK_UNSUPPORTED), "{error}");
    assert!(error.contains("DYN"), "{error}");
}

#[test]
fn an_anonymous_nested_block_is_refused_without_returning_rows() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(10),
                type_key: "AcDbBlockReference".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(10),
            layer: LayerId(0),
            space: SpaceId::Block(BlockId(2)),
            geometry: SemanticGeometry::Insert {
                block: BlockId(3),
                transform: Transform3::identity(),
                attributes: Vec::new(),
            },
            draw_order: 0,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(2),
            entities: vec![EntityId(10)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(2), "TITLE", Point3::default())
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: BlockId(3),
            entities: Vec::new(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(BlockId(3), "*U1", Point3::default())
        .unwrap();
    let db = builder.finish().expect("valid fixture");
    let error =
        extract_block_from_database(&db, "TITLE").expect_err("anonymous nested block must refuse");
    assert!(error.starts_with(ADCINSERT_BLOCK_UNSUPPORTED), "{error}");
    assert!(error.contains("anonymous"), "{error}");
}

#[test]
fn wrong_extensions_and_empty_bytes_refuse_with_stable_codes() {
    let error = extract_design_center_block("notes.txt", b"0\nSECTION\n", "TITLE")
        .expect_err("not a drawing name");
    assert!(error.starts_with("adcinsert.unsupported_format"), "{error}");
    let error = extract_design_center_block("plan.dxf", &[], "TITLE").expect_err("empty bytes");
    assert!(error.starts_with("adcinsert.invalid_drawing"), "{error}");
}
