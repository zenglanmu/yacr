//! Export of field hosts other than TEXT/MTEXT.
//!
//! R56 modeled an `ATTDEF` default value, a `TABLE` cell `_text` field and an
//! `INSERT` attribute value in the field table but still exported them as
//! static text. The export pass now writes the real `FIELD`/`FIELDLIST` objects
//! for those rows and links them to the written host:
//!
//! * an `ATTDEF` default gets `ACAD_XDICTIONARY` -> `ACAD_FIELD` on the block
//!   member's own handle;
//! * an `INSERT` `ATTRIB` gets its own handle and the same dictionary chain;
//! * a `TABLE` cell content becomes a field content naming the container, and
//!   the table's field list names it.
//!
//! The tests build synthetic acadrust documents, import them, export and
//! re-import them; DXF and DWG both self-roundtrip. Nothing here is a vendor
//! compatibility claim: the bytes are read back only by our own
//! acadrust reader/importer.

use super::*;

use acadrust::entities::table::TableCellContentType;
use acadrust::objects::ObjectType;

const FORMATS: [crate::export::ExportFormat; 2] = [
    crate::export::ExportFormat::DxfText,
    crate::export::ExportFormat::Dwg,
];

fn dxf_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("the synthetic field DXF writes")
}

fn import(bytes: Vec<u8>) -> ImportedDrawing {
    AcadrustImporter::default()
        .import(&request(bytes), &|| false)
        .expect("the synthetic field drawing imports")
}

fn export_with(
    database: &cad_db::DrawingDatabase,
    format: crate::export::ExportFormat,
) -> (Vec<u8>, crate::export::ExportReport) {
    crate::export::export(&crate::export::ExportRequest {
        database,
        document_id: cad_domain::DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format,
        acis_version: crate::export::AcisVersion::default(),
        dxf_target: match format {
            crate::export::ExportFormat::DxfText => crate::export::DxfTarget::default(),
            crate::export::ExportFormat::Dwg => crate::export::DxfTarget::R2018,
        },
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the field drawing exports")
}

/// Parse exported bytes with the reader for `format` — the same bytes the
/// importer reads, but inspected directly for the FIELD wiring.
fn read_written(bytes: &[u8], format: crate::export::ExportFormat) -> acadrust::CadDocument {
    match format {
        crate::export::ExportFormat::DxfText => {
            acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.to_vec()))
                .expect("the written DXF parses")
                .read()
                .expect("the written DXF reads")
        }
        crate::export::ExportFormat::Dwg => {
            acadrust::DwgReader::from_stream(std::io::Cursor::new(bytes.to_vec()))
                .read()
                .expect("acadrust reads back its own DWG output")
        }
    }
}

fn has_code(diagnostics: &[Diagnostic], code: &str) -> bool {
    diagnostics.iter().any(|diagnostic| diagnostic.code == code)
}

fn has_report_code(report: &crate::export::ExportReport, code: &str) -> bool {
    report.notes.iter().any(|note| note.code == code)
}

/// The container FIELD a host's `ACAD_FIELD` dictionary names.
fn container_field(
    doc: &acadrust::CadDocument,
    host_xdictionary: acadrust::types::Handle,
) -> acadrust::types::Handle {
    let field_dictionary = match doc.objects.get(&host_xdictionary) {
        Some(ObjectType::Dictionary(dictionary)) => dictionary
            .get("ACAD_FIELD")
            .expect("the host xdictionary has an ACAD_FIELD entry"),
        other => panic!("the host xdictionary is not a Dictionary: {other:?}"),
    };
    match doc.objects.get(&field_dictionary) {
        Some(ObjectType::Dictionary(dictionary)) => dictionary
            .get("TEXT")
            .expect("the ACAD_FIELD dictionary names the TEXT container"),
        other => panic!("the ACAD_FIELD entry is not a Dictionary: {other:?}"),
    }
}

fn table_cell_text(
    database: &cad_db::DrawingDatabase,
    row: usize,
    column: usize,
) -> Option<String> {
    database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table) => table.cell(row, column).map(|cell| cell.text.clone()),
            _ => None,
        })
}

fn table_id_of(database: &cad_db::DrawingDatabase, text: &str) -> EntityId {
    database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table)
                if table.cell(0, 0).map(|cell| cell.text.as_str()) == Some(text) =>
            {
                Some(entity.id)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("a TABLE with cell (0, 0) '{text}' is imported"))
}

/// A 1 x 2 table whose first cell carries a `_text` field and whose second
/// cell is plain text.
fn table_with_field_cell_doc() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 2);
    table.set_column_width(0, 4.0);
    table.set_column_width(1, 4.0);
    table.set_row_height(0, 3.0);
    table.set_cell_text(0, 0, "");
    table.set_cell_text(0, 1, "plain");
    let table_handle = doc
        .add_entity(EntityType::Table(Box::new(table)))
        .expect("add TABLE");
    doc.set_table_cell_field(
        table_handle,
        0,
        0,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new(
            "\\AcVar Date",
            "2026-12-21",
        )],
    )
    .expect("attach a field to the TABLE cell");
    doc
}

#[test]
fn table_cell_field_exports_a_field_content_and_roundtrips_dxf_and_dwg() {
    let imported = import(dxf_bytes(&table_with_field_cell_doc()));
    let host = cad_domain::FieldHostKind::TableCell { row: 0, column: 0 };
    let table_id = table_id_of(&imported.database, "2026-12-21");
    let before = imported
        .database
        .field_row_at(table_id, host)
        .cloned()
        .expect("the TABLE cell field is modeled");
    assert_eq!(before.template, "%<\\_FldIdx 0>%");

    for format in FORMATS {
        let (bytes, report) = export_with(&imported.database, format);
        assert!(
            has_report_code(&report, "export.note.fields_written"),
            "{format:?}: {:?}",
            report.notes
        );
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code.starts_with("export.field_")),
            "{format:?}: {:?}",
            report.notes
        );

        let written = read_written(&bytes, format);
        let table = written
            .entities()
            .find_map(|entity| match entity {
                EntityType::Table(table) => Some(table),
                _ => None,
            })
            .expect("the TABLE is written");
        assert_eq!(table.rows[0].cells.len(), 2);
        let content = &table.rows[0].cells[0].contents[0];
        assert_eq!(content.content_type, TableCellContentType::Field);
        let container = content
            .field_handle
            .expect("the cell content names its FIELD container");
        let definition = written
            .fields
            .get(&container)
            .expect("the container field definition is indexed");
        assert_eq!(definition.evaluator, "_text");
        assert_eq!(definition.code, before.template);
        // The container is owned by the written table handle: the cell content
        // names the field and the field names the host, the same host-handle
        // link the TEXT/MTEXT dictionary chain provides.
        assert_eq!(
            definition.owner, table.common.handle,
            "the cell's FIELD container is owned by the TABLE handle"
        );
        // The second cell is not a field cell: no container and no field content.
        let plain = &table.rows[0].cells[1].contents[0];
        assert_eq!(plain.content_type, TableCellContentType::Value);
        assert!(plain.field_handle.is_none());
        assert_eq!(plain.value.display(), "plain");

        let round = import(bytes);
        let round_id = table_id_of(&round.database, "2026-12-21");
        let after = round
            .database
            .field_row_at(round_id, host)
            .cloned()
            .expect("the cell field row survives the round trip");
        assert_eq!(after.template, before.template);
        assert_eq!(after.mtext, before.mtext);
        assert_eq!(after.fields.len(), before.fields.len());
        assert_eq!(after.fields[0].evaluator, before.fields[0].evaluator);
        assert_eq!(after.fields[0].code, before.fields[0].code);
        assert_eq!(after.fields[0].format, before.fields[0].format);
        assert_eq!(
            after.fields[0].evaluation_option,
            before.fields[0].evaluation_option
        );
        assert_eq!(after.fields[0].display, before.fields[0].display);
        assert!(has_code(&round.report.diagnostics, "import.field_modeled"));
        assert!(!has_code(&round.report.diagnostics, "import.field_static"));
        assert!(!has_code(
            &round.report.diagnostics,
            "import.field_malformed"
        ));
        assert!(!has_code(&round.report.diagnostics, "import.field_unknown"));
    }
}

/// A block definition with a field-bearing `ATTDEF` and an `INSERT` whose
/// `ATTRIB` value carries its own field.
fn block_with_field_hosts_doc() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("TAGGED");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");

    let mut definition = acadrust::entities::AttributeDefinition::new(
        "TAG".into(),
        "Value?".into(),
        "2026-12-21".into(),
    );
    definition.common.owner_handle = block_handle;
    definition.insertion_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    definition.alignment_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    definition.height = 2.5;
    let attdef = doc
        .add_entity(EntityType::AttributeDefinition(definition))
        .expect("add ATTDEF member");
    doc.set_text_field(
        attdef,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new(
            "\\AcVar Date \\f \"yyyy-MM-dd\"",
            "2026-12-21",
        )],
    )
    .expect("attach a field to the ATTDEF");

    let mut insert =
        acadrust::entities::Insert::new("TAGGED", acadrust::types::Vector3::new(10.0, 20.0, 0.0));
    let attribute_handle = doc.allocate_handle();
    let mut attribute = acadrust::entities::AttributeEntity::new("TAG".into(), "2026-12-22".into());
    attribute.common.handle = attribute_handle;
    attribute.insertion_point = acadrust::types::Vector3::new(10.0, 20.0, 0.0);
    attribute.alignment_point = acadrust::types::Vector3::new(10.0, 20.0, 0.0);
    attribute.height = 2.5;
    insert.attributes.push(attribute);
    doc.add_entity(EntityType::Insert(insert))
        .expect("add INSERT");
    doc.set_text_field(
        attribute_handle,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new(
            "\\AcVar Date \\f \"yyyy-MM-dd\"",
            "2026-12-22",
        )],
    )
    .expect("attach a field to the INSERT's ATTRIB");
    doc
}

fn attdef_id_of(database: &cad_db::DrawingDatabase, default_value: &str) -> EntityId {
    database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::AttributeDefinition(definition)
                if definition.default_value == default_value =>
            {
                Some(entity.id)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("an ATTDEF with default '{default_value}' is imported"))
}

fn insert_id_of(database: &cad_db::DrawingDatabase, value: &str) -> EntityId {
    database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert { attributes, .. }
                if attributes.iter().any(|attribute| attribute.value == value) =>
            {
                Some(entity.id)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("an INSERT with attribute value '{value}' is imported"))
}

#[test]
fn attdef_and_attrib_fields_export_real_field_objects_and_roundtrip_dxf_and_dwg() {
    let imported = import(dxf_bytes(&block_with_field_hosts_doc()));
    let attdef_host = cad_domain::FieldHostKind::AttributeDefinition;
    let attrib_host = cad_domain::FieldHostKind::Attribute { index: 0 };
    let attdef_id = attdef_id_of(&imported.database, "2026-12-21");
    let insert_id = insert_id_of(&imported.database, "2026-12-22");
    let before_attdef = imported
        .database
        .field_row_at(attdef_id, attdef_host)
        .cloned()
        .expect("the ATTDEF field row is modeled");
    let before_attrib = imported
        .database
        .field_row_at(insert_id, attrib_host)
        .cloned()
        .expect("the INSERT attribute field row is modeled");

    for format in FORMATS {
        let (bytes, report) = export_with(&imported.database, format);
        assert!(
            has_report_code(&report, "export.note.fields_written"),
            "{format:?}: {:?}",
            report.notes
        );
        assert!(
            !report
                .notes
                .iter()
                .any(|note| note.code.starts_with("export.field_")),
            "{format:?}: {:?}",
            report.notes
        );

        let written = read_written(&bytes, format);
        let attdef = written
            .entities()
            .find_map(|entity| match entity {
                EntityType::AttributeDefinition(definition) if definition.tag == "TAG" => {
                    Some(definition)
                }
                _ => None,
            })
            .expect("the ATTDEF member is written");
        assert_eq!(attdef.default_value, "2026-12-21");
        let attdef_xdict = attdef
            .common
            .xdictionary_handle
            .expect("the ATTDEF keeps its ACAD_FIELD dictionary");
        let attdef_container = container_field(&written, attdef_xdict);
        let attdef_definition = written
            .fields
            .get(&attdef_container)
            .expect("the ATTDEF container field definition is indexed");
        assert_eq!(attdef_definition.evaluator, "_text");
        assert_eq!(attdef_definition.code, before_attdef.template);

        let insert = written
            .entities()
            .find_map(|entity| match entity {
                EntityType::Insert(insert) if insert.block_name == "TAGGED" => Some(insert),
                _ => None,
            })
            .expect("the INSERT is written");
        assert_eq!(insert.attributes.len(), 1);
        assert_eq!(insert.attributes[0].value, "2026-12-22");
        let attrib_xdict = insert.attributes[0]
            .common
            .xdictionary_handle
            .expect("the ATTRIB keeps its ACAD_FIELD dictionary");
        let attrib_container = container_field(&written, attrib_xdict);
        let attrib_definition = written
            .fields
            .get(&attrib_container)
            .expect("the ATTRIB container field definition is indexed");
        assert_eq!(attrib_definition.evaluator, "_text");
        assert_eq!(attrib_definition.code, before_attrib.template);

        let round = import(bytes);
        let round_attdef = attdef_id_of(&round.database, "2026-12-21");
        let round_insert = insert_id_of(&round.database, "2026-12-22");
        let after_attdef = round
            .database
            .field_row_at(round_attdef, attdef_host)
            .cloned()
            .expect("the ATTDEF field row survives the round trip");
        let after_attrib = round
            .database
            .field_row_at(round_insert, attrib_host)
            .cloned()
            .expect("the ATTRIB field row survives the round trip");
        assert_eq!(
            after_attdef.entity, round_attdef,
            "the ATTDEF row is hosted by the definition entity"
        );
        assert_eq!(after_attdef.host, attdef_host);
        assert_eq!(
            after_attrib.entity, round_insert,
            "the ATTRIB row is hosted by the owning INSERT"
        );
        assert_eq!(after_attrib.host, attrib_host);
        for (after, before) in [
            (&after_attdef, &before_attdef),
            (&after_attrib, &before_attrib),
        ] {
            assert_eq!(after.template, before.template);
            assert_eq!(after.mtext, before.mtext);
            assert_eq!(after.fields.len(), before.fields.len());
            assert_eq!(after.fields[0].evaluator, before.fields[0].evaluator);
            assert_eq!(after.fields[0].code, before.fields[0].code);
            assert_eq!(after.fields[0].format, before.fields[0].format);
            assert_eq!(
                after.fields[0].evaluation_option,
                before.fields[0].evaluation_option
            );
            assert_eq!(after.fields[0].display, before.fields[0].display);
        }
        assert!(has_code(&round.report.diagnostics, "import.field_modeled"));
        assert!(!has_code(&round.report.diagnostics, "import.field_static"));
        assert!(!has_code(
            &round.report.diagnostics,
            "import.field_malformed"
        ));
    }
}

/// A block definition carrying a field-bearing `ATTDEF` that no written INSERT
/// references: the definition is not written, so its field row is reported.
fn unreferenced_attdef_doc() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("TAGGED");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");
    let mut definition = acadrust::entities::AttributeDefinition::new(
        "TAG".into(),
        "Value?".into(),
        "2026-12-21".into(),
    );
    definition.common.owner_handle = block_handle;
    definition.height = 2.5;
    let attdef = doc
        .add_entity(EntityType::AttributeDefinition(definition))
        .expect("add ATTDEF member");
    doc.set_text_field(
        attdef,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new(
            "\\AcVar Date",
            "2026-12-21",
        )],
    )
    .expect("attach a field to the ATTDEF");
    doc
}

#[test]
fn an_unwritten_attdef_field_reports_host_not_written() {
    let imported = import(dxf_bytes(&unreferenced_attdef_doc()));
    let attdef_id = attdef_id_of(&imported.database, "2026-12-21");
    assert!(imported
        .database
        .field_row_at(attdef_id, cad_domain::FieldHostKind::AttributeDefinition)
        .is_some());
    let (_, report) = export_with(&imported.database, crate::export::ExportFormat::DxfText);
    assert!(
        has_report_code(&report, "export.field_host_not_written"),
        "{:?}",
        report.notes
    );
    assert!(report.counts.dropped > 0);
    assert!(matches!(report.completeness, Completeness::Missing(_)));
}

#[test]
fn unrepresentable_cell_field_rows_are_reported_and_keep_static_text() {
    let mut drawing = import(dxf_bytes(&table_with_field_cell_doc()));
    let host = cad_domain::FieldHostKind::TableCell { row: 0, column: 0 };
    let table_id = table_id_of(&drawing.database, "2026-12-21");
    let original = drawing
        .database
        .field_row_at(table_id, host)
        .cloned()
        .expect("the cell field row is modeled");

    // A row with no template: not a well-formed field template.
    let mut malformed = original.clone();
    malformed.template = String::new();
    drawing.database.set_field_row(malformed);
    let (bytes, report) = export_with(&drawing.database, crate::export::ExportFormat::DxfText);
    assert!(
        has_report_code(&report, "export.field_invalid_row"),
        "{:?}",
        report.notes
    );
    assert!(matches!(report.completeness, Completeness::Missing(_)));
    // The host text is still the static cell text.
    let round = import(bytes);
    assert_eq!(
        table_cell_text(&round.database, 0, 0).as_deref(),
        Some("2026-12-21")
    );

    // A valid template whose literals no longer fit the cell text: stale.
    drawing.database.set_field_row(original.clone());
    let mut stale = original.clone();
    stale.template = "STALE %<\\_FldIdx 0>%".into();
    drawing.database.set_field_row(stale);
    let (_, report) = export_with(&drawing.database, crate::export::ExportFormat::DxfText);
    assert!(
        has_report_code(&report, "export.field_stale"),
        "{:?}",
        report.notes
    );

    // An MTEXT-escaped row cannot be written on a single-line cell host.
    drawing.database.set_field_row(original.clone());
    let mut mtext = original.clone();
    mtext.mtext = true;
    drawing.database.set_field_row(mtext);
    let (_, report) = export_with(&drawing.database, crate::export::ExportFormat::DxfText);
    assert!(
        has_report_code(&report, "export.field_mtext_mismatch"),
        "{:?}",
        report.notes
    );

    // A row that addresses a cell the table no longer has.
    drawing.database.set_field_row(original.clone());
    let mut missing_cell = original.clone();
    missing_cell.host = cad_domain::FieldHostKind::TableCell { row: 5, column: 5 };
    drawing.database.set_field_row(missing_cell);
    let (_, report) = export_with(&drawing.database, crate::export::ExportFormat::DxfText);
    assert!(
        has_report_code(&report, "export.field_host_not_text"),
        "{:?}",
        report.notes
    );

    // Restored: the row is written again and no field diagnostic remains.
    assert!(drawing
        .database
        .remove_field_row_at(
            table_id,
            cad_domain::FieldHostKind::TableCell { row: 5, column: 5 },
        )
        .is_some());
    drawing.database.set_field_row(original);
    let (_, report) = export_with(&drawing.database, crate::export::ExportFormat::DxfText);
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code.starts_with("export.field_")),
        "{:?}",
        report.notes
    );
    assert!(has_report_code(&report, "export.note.fields_written"));
}

/// A table cell with plain text, an `ATTDEF` with a plain default and an
/// `INSERT` with a plain attribute value: no field objects anywhere.
fn plain_table_and_attributes_doc() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 1);
    table.set_column_width(0, 4.0);
    table.set_row_height(0, 3.0);
    table.set_cell_text(0, 0, "plain cell");
    doc.add_entity(EntityType::Table(Box::new(table)))
        .expect("add TABLE");

    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("TAGGED");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");
    let mut definition = acadrust::entities::AttributeDefinition::new(
        "TAG".into(),
        "Value?".into(),
        "plain default".into(),
    );
    definition.common.owner_handle = block_handle;
    definition.height = 2.5;
    doc.add_entity(EntityType::AttributeDefinition(definition))
        .expect("add ATTDEF member");
    let mut insert =
        acadrust::entities::Insert::new("TAGGED", acadrust::types::Vector3::new(10.0, 20.0, 0.0));
    let mut attribute =
        acadrust::entities::AttributeEntity::new("TAG".into(), "plain value".into());
    attribute.common.handle = doc.allocate_handle();
    attribute.insertion_point = acadrust::types::Vector3::new(10.0, 20.0, 0.0);
    attribute.alignment_point = acadrust::types::Vector3::new(10.0, 20.0, 0.0);
    attribute.height = 2.5;
    insert.attributes.push(attribute);
    doc.add_entity(EntityType::Insert(insert))
        .expect("add INSERT");
    doc
}

#[test]
fn plain_tables_and_attributes_write_no_field_objects() {
    let imported = import(dxf_bytes(&plain_table_and_attributes_doc()));
    assert!(imported.database.field_rows().is_empty());
    let (bytes, report) = export_with(&imported.database, crate::export::ExportFormat::DxfText);
    assert!(!has_report_code(&report, "export.note.fields_written"));
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code.starts_with("export.field_")),
        "{:?}",
        report.notes
    );

    let written = read_written(&bytes, crate::export::ExportFormat::DxfText);
    assert!(written.fields.is_empty(), "no FIELD definition is written");
    assert!(
        written
            .objects
            .values()
            .all(|object| !matches!(object, ObjectType::Field(_))),
        "no FIELD object is written"
    );
    let table = written
        .entities()
        .find_map(|entity| match entity {
            EntityType::Table(table) => Some(table),
            _ => None,
        })
        .expect("the TABLE is written");
    let cell = &table.rows[0].cells[0].contents[0];
    assert_eq!(cell.content_type, TableCellContentType::Value);
    assert!(cell.field_handle.is_none());
    assert_eq!(cell.value.display(), "plain cell");

    let attdef = written
        .entities()
        .find_map(|entity| match entity {
            EntityType::AttributeDefinition(definition) if definition.tag == "TAG" => {
                Some(definition)
            }
            _ => None,
        })
        .expect("the ATTDEF is written");
    assert_eq!(attdef.default_value, "plain default");
    assert!(attdef.common.xdictionary_handle.is_none());

    let insert = written
        .entities()
        .find_map(|entity| match entity {
            EntityType::Insert(insert) if insert.block_name == "TAGGED" => Some(insert),
            _ => None,
        })
        .expect("the INSERT is written");
    assert_eq!(insert.attributes.len(), 1);
    assert_eq!(insert.attributes[0].value, "plain value");
    assert!(insert.attributes[0].common.xdictionary_handle.is_none());
}
