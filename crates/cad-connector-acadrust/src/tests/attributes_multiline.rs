//! Multi-line attributes (minor 74): embedded MTEXT import/export.
//!
//! The fixture is built by acadrust itself with the R2018+ embedded MTEXT on an
//! `ATTDEF` and an `ATTRIB`; the importer must map the `mtext_flag`/embedded
//! MTEXT onto the domain `multiple_lines` flag plus the existing
//! `AttributeText` layout fields, and the exporter must write them back so a
//! re-import is equal (both the R2018 embedded form and the pre-R2018
//! `ACAD_MLATT` down-save).

use super::*;

const ATTDEF_POSITION: (f64, f64) = (1.5, 2.5);
const INSERT_POSITION: (f64, f64) = (10.0, 20.0);
const VALUE: &str = "line one\\Pline two";

fn fixture_document() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("TAGGED");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");
    doc.layers
        .add_or_replace(acadrust::tables::Layer::new("ATTRIBS"));

    let mut definition =
        acadrust::entities::AttributeDefinition::new("NOTES".into(), "Notes?".into(), VALUE.into());
    definition.common.owner_handle = block_handle;
    definition.common.layer = "ATTRIBS".into();
    definition.insertion_point =
        acadrust::types::Vector3::new(ATTDEF_POSITION.0, ATTDEF_POSITION.1, 0.0);
    definition.alignment_point =
        acadrust::types::Vector3::new(ATTDEF_POSITION.0, ATTDEF_POSITION.1, 0.0);
    definition.height = 2.5;
    definition.text_style = "Standard".into();
    definition.mtext_flag = acadrust::entities::MTextFlag::MultiLine;
    definition.is_multiline = true;
    let mut mtext =
        acadrust::entities::MText::with_value(VALUE.to_string(), definition.insertion_point);
    mtext.height = 2.5;
    mtext.rectangle_width = 12.0;
    mtext.style = "Standard".into();
    mtext.attachment_point = acadrust::entities::AttachmentPoint::BottomLeft;
    mtext.line_spacing_factor = 1.25;
    mtext.line_spacing_style = acadrust::entities::LineSpacingStyle::Exactly;
    definition.embedded_mtext = Some(Box::new(mtext));
    doc.add_entity(EntityType::AttributeDefinition(definition))
        .expect("add ATTDEF member");

    let mut insert = acadrust::entities::Insert::new(
        "TAGGED",
        acadrust::types::Vector3::new(INSERT_POSITION.0, INSERT_POSITION.1, 0.0),
    );
    insert.common.layer = "0".into();
    let mut value = acadrust::entities::AttributeEntity::new("NOTES".into(), VALUE.into());
    value.common.layer = "ATTRIBS".into();
    value.insertion_point = acadrust::types::Vector3::new(
        INSERT_POSITION.0 + ATTDEF_POSITION.0,
        INSERT_POSITION.1 + ATTDEF_POSITION.1,
        0.0,
    );
    value.alignment_point = value.insertion_point;
    value.height = 2.5;
    value.text_style = "Standard".into();
    value.mtext_flag = acadrust::entities::MTextFlag::MultiLine;
    value.is_multiline = true;
    let mut mtext = acadrust::entities::MText::with_value(VALUE.to_string(), value.insertion_point);
    mtext.height = 2.5;
    mtext.rectangle_width = 12.0;
    mtext.style = "Standard".into();
    mtext.attachment_point = acadrust::entities::AttachmentPoint::BottomLeft;
    mtext.line_spacing_factor = 1.25;
    mtext.line_spacing_style = acadrust::entities::LineSpacingStyle::Exactly;
    value.embedded_mtext = Some(Box::new(mtext));
    insert.attributes.push(value);
    doc.add_entity(EntityType::Insert(insert))
        .expect("add INSERT");
    doc
}

fn import(bytes: Vec<u8>) -> cad_db::DrawingDatabase {
    AcadrustImporter::default()
        .import(&request(bytes), &|| false)
        .expect("the synthetic DXF imports")
        .database
}

fn definition_of(db: &cad_db::DrawingDatabase, block: BlockId) -> &AttributeDefinition {
    db.block_entities(block)
        .into_iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::AttributeDefinition(definition) => Some(definition.as_ref()),
            _ => None,
        })
        .expect("the block owns one ATTDEF")
}

fn values_of(db: &cad_db::DrawingDatabase) -> Vec<AttributeValue> {
    db.entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert {
                block, attributes, ..
            } if db.block_name(*block) == Some("TAGGED") => Some(attributes.clone()),
            _ => None,
        })
        .expect("the drawing owns one INSERT of TAGGED")
}

#[test]
fn multiline_attributes_import_and_round_trip_both_dxf_targets() {
    let source = acadrust::DxfWriter::new(&fixture_document())
        .write_to_vec()
        .expect("acadrust writes the fixture DXF");
    let db = import(source);
    let block = db.block_by_name("TAGGED").expect("block imported");
    let definition = definition_of(&db, block.id);
    assert!(definition.flags.multiple_lines);
    assert_eq!(definition.default_value, VALUE);
    assert_eq!(definition.text.wrap_width, Some(12.0));
    assert_eq!(definition.text.line_spacing.factor, 1.25);
    assert_eq!(
        definition.text.line_spacing.style,
        cad_domain::TextLineSpacingStyle::Exactly
    );
    let values = values_of(&db);
    assert_eq!(values.len(), 1);
    assert!(values[0].flags.multiple_lines);
    assert_eq!(values[0].value, VALUE);
    assert_eq!(values[0].text.wrap_width, Some(12.0));
    assert_eq!(values[0].text.line_spacing.factor, 1.25);

    for dxf_target in [
        crate::export::DxfTarget::R2010,
        crate::export::DxfTarget::R2018,
    ] {
        let (bytes, report) = crate::export::export(&crate::export::ExportRequest {
            database: &db,
            document_id: DocumentId(1),
            space: crate::export::ExportSpace::Model,
            format: crate::export::ExportFormat::DxfText,
            acis_version: crate::export::AcisVersion::default(),
            dxf_target,
            limits: crate::export::ExportLimits::default(),
            units: None,
        })
        .expect("the drawing exports");
        assert!(
            report
                .entries
                .iter()
                .all(|entry| entry.code != "attribute_definition"),
            "the ATTDEF is written: {:?}",
            report.entries
        );
        let again = import(bytes.to_vec());
        let block_again = again.block_by_name("TAGGED").expect("block survives");
        let definition_again = definition_of(&again, block_again.id);
        assert!(definition_again.flags.multiple_lines, "{dxf_target:?}");
        assert_eq!(definition_again.default_value, VALUE);
        assert_eq!(definition_again.text.wrap_width, Some(12.0));
        assert_eq!(definition_again.text.line_spacing.factor, 1.25);
        assert_eq!(
            AttributeDefinition {
                source_handle: None,
                ..definition_again.clone()
            },
            AttributeDefinition {
                source_handle: None,
                ..definition.clone()
            },
            "{dxf_target:?}"
        );
        let values_again = values_of(&again);
        assert_eq!(
            AttributeValue {
                source_handle: None,
                ..values_again[0].clone()
            },
            AttributeValue {
                source_handle: None,
                ..values[0].clone()
            },
            "{dxf_target:?}"
        );
    }
}

#[test]
fn single_line_attributes_stay_single_line() {
    let mut doc = fixture_document();
    for entity in doc.entities_mut() {
        match entity {
            EntityType::AttributeDefinition(d) => {
                d.mtext_flag = acadrust::entities::MTextFlag::SingleLine;
                d.is_multiline = false;
                d.embedded_mtext = None;
            }
            EntityType::Insert(i) => {
                for a in &mut i.attributes {
                    a.mtext_flag = acadrust::entities::MTextFlag::SingleLine;
                    a.is_multiline = false;
                    a.embedded_mtext = None;
                }
            }
            _ => {}
        }
    }
    let source = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write plain fixture");
    let db = import(source);
    let block = db.block_by_name("TAGGED").expect("block imported");
    let definition = definition_of(&db, block.id);
    assert!(!definition.flags.multiple_lines);
    assert_eq!(definition.text.wrap_width, None);
    let values = values_of(&db);
    assert!(!values[0].flags.multiple_lines);
}

#[test]
fn single_line_values_keep_special_character_codes_and_round_trip() {
    let mut doc = fixture_document();
    for entity in doc.entities_mut() {
        match entity {
            EntityType::AttributeDefinition(d) => {
                d.default_value = "Ø70".into();
                d.single_line_value = Some("%%C70".into());
                if let Some(mtext) = d.embedded_mtext.as_mut() {
                    mtext.value = "Ø70".into();
                }
            }
            EntityType::Insert(i) => {
                for a in &mut i.attributes {
                    a.value = "Ø70".into();
                    a.single_line_value = Some("%%C70".into());
                    if let Some(mtext) = a.embedded_mtext.as_mut() {
                        mtext.value = "Ø70".into();
                    }
                }
            }
            _ => {}
        }
    }
    let source = acadrust::DxfWriter::new(&doc)
        .write_to_vec()
        .expect("acadrust writes the fixture DXF");
    let db = import(source);
    let block = db.block_by_name("TAGGED").expect("block imported");
    let definition = definition_of(&db, block.id);
    assert_eq!(definition.single_line_value.as_deref(), Some("%%C70"));
    let values = values_of(&db);
    assert_eq!(values[0].single_line_value.as_deref(), Some("%%C70"));

    for dxf_target in [
        crate::export::DxfTarget::R2010,
        crate::export::DxfTarget::R2018,
    ] {
        let (bytes, _report) = crate::export::export(&crate::export::ExportRequest {
            database: &db,
            document_id: DocumentId(1),
            space: crate::export::ExportSpace::Model,
            format: crate::export::ExportFormat::DxfText,
            acis_version: crate::export::AcisVersion::default(),
            dxf_target,
            limits: crate::export::ExportLimits::default(),
            units: None,
        })
        .expect("the drawing exports");
        let again = import(bytes.to_vec());
        let block_again = again.block_by_name("TAGGED").expect("block survives");
        let definition_again = definition_of(&again, block_again.id);
        // R2018 writes the stored group-1 value (with its %%C code) beside the
        // embedded MTEXT. A pre-R2018 target down-saves the attribute through
        // acadrust's single-line lines + ACAD_MLATT record, whose merge derives
        // the single-line value from the MTEXT content; the special code is
        // therefore canonicalised to the plain `Ø70` there (the content itself
        // is preserved).
        let expected = match dxf_target {
            crate::export::DxfTarget::R2018 => "%%C70",
            _ => "Ø70",
        };
        assert_eq!(
            definition_again.single_line_value.as_deref(),
            Some(expected),
            "{dxf_target:?}"
        );
        let values_again = values_of(&again);
        assert_eq!(
            values_again[0].single_line_value.as_deref(),
            Some(expected),
            "{dxf_target:?}"
        );
    }
}
