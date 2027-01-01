//! Export of nested child fields (`FieldSpan::children`, `.ymodel` minor 125).
//!
//! R58 modeled an `AcExpr` field's operand fields (and their own operands)
//! recursively but the export still wrote only the direct children, so an
//! import -> export -> import round trip lost the nested operands. The export
//! now writes the real FIELD child tree: every nested entry is a FIELD object
//! owned by its parent and named in the parent's `child_fields` list, in
//! `%<\_FldIdx N>%` order, with the row's evaluator, code, format, evaluation
//! option and cached display. The tree is checked on the bytes read back from
//! DXF and DWG and through a re-import of those bytes; the hosts covered are
//! TEXT, MTEXT, ATTDEF, ATTRIB and a TABLE cell. Flat rows are unchanged (no
//! child list, no extra FIELD object), and a nested shape the FIELD objects
//! cannot carry faithfully keeps the host's static text and reports its own
//! `export.field_*` diagnostic instead of silently dropping children.
//!
//! Evidence boundary: only our own acadrust reader/importer reads the bytes
//! back; this is not a vendor compatibility claim.

use super::*;

use acadrust::entities::table::TableCellContentType;
use acadrust::objects::ObjectType;
use cad_domain::{FieldChild, FieldHostKind, FieldRow, FieldSpan};

const FORMATS: [crate::export::ExportFormat; 2] = [
    crate::export::ExportFormat::DxfText,
    crate::export::ExportFormat::Dwg,
];

const TEMPLATE: &str = "%<\\_FldIdx 0>%";
const TEXT_VALUE: &str = "11";
const MTEXT_VALUE: &str = "22";
const ATTDEF_VALUE: &str = "33";
const ATTRIB_VALUE: &str = "44";
const TABLE_VALUE: &str = "55";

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

fn has_report_code(report: &crate::export::ExportReport, code: &str) -> bool {
    report.notes.iter().any(|note| note.code == code)
}

fn leaf(
    evaluator: &str,
    code: &str,
    format: &str,
    evaluation_option: i32,
    display: &str,
) -> FieldChild {
    FieldChild {
        evaluator: evaluator.into(),
        code: code.into(),
        format: format.into(),
        evaluation_option,
        display: display.into(),
        children: Vec::new(),
        object_refs: Vec::new(),
    }
}

/// One direct `AcExpr` field with a two-level nested tree: two operand fields,
/// the second an `AcExpr` with two operands of its own. The cached displays,
/// formats and evaluation options differ per entry (including an empty cached
/// display and an operand of the nested formula that its code does not
/// reference) so the round trip shows every entry is written from the row.
fn nested_fields(display: &str) -> Vec<FieldSpan> {
    vec![FieldSpan {
        start: 0,
        end: 0,
        evaluator: "AcExpr".into(),
        code: "\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 1>%)".into(),
        format: String::new(),
        evaluation_option: 63,
        display: display.into(),
        children: vec![
            leaf("AcVar", "\\AcVar Title", "fmt-title", 32, "10"),
            FieldChild {
                evaluator: "AcExpr".into(),
                code: "\\AcExpr (%<\\_FldIdx 0>%*2)".into(),
                format: "fmt-expr".into(),
                evaluation_option: 36,
                display: "12".into(),
                children: vec![
                    leaf("AcVar", "\\AcVar Author", "fmt-author", 32, "6"),
                    leaf("AcVar", "\\AcVar Subject", "fmt-subject", 62, ""),
                ],
                object_refs: Vec::new(),
            },
        ],
        object_refs: Vec::new(),
    }]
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

/// Assert that a written FIELD object and its whole child tree carry exactly
/// the evaluator/code/format/evaluation option/cached display the row stores,
/// with `child_fields` in `%<\_FldIdx N>%` order and every nested object owned
/// by its parent.
fn assert_field_object(
    doc: &acadrust::CadDocument,
    handle: acadrust::types::Handle,
    owner: acadrust::types::Handle,
    evaluator: &str,
    code: &str,
    format: &str,
    evaluation_option: i32,
    display: &str,
    children: &[FieldChild],
) {
    let stored = match doc.objects.get(&handle) {
        Some(ObjectType::Field(field)) => field,
        other => panic!("{handle:?} is not a FIELD object: {other:?}"),
    };
    assert_eq!(stored.handle, handle);
    assert_eq!(
        stored.owner, owner,
        "the FIELD object is owned by its parent"
    );
    assert_eq!(stored.evaluator_id, evaluator);
    assert_eq!(stored.code, code);
    assert_eq!(stored.pre2007_format(), format);
    assert_eq!(stored.evaluation_option, evaluation_option);
    assert_eq!(stored.value.display(), display);
    assert_eq!(stored.value_string, display);
    assert_eq!(
        stored.value_string_length,
        display.encode_utf16().count() as i32
    );
    let definition = doc
        .fields
        .get(&handle)
        .unwrap_or_else(|| panic!("the FIELD definition of {handle:?} is indexed"));
    assert_eq!(definition.owner, owner);
    assert_eq!(definition.evaluator, evaluator);
    assert_eq!(definition.code, code);
    assert_eq!(
        stored.child_fields.len(),
        children.len(),
        "{evaluator} {code}: the FIELD child list carries every nested entry"
    );
    for (child_handle, child) in stored.child_fields.iter().zip(children) {
        assert_field_object(
            doc,
            *child_handle,
            handle,
            &child.evaluator,
            &child.code,
            &child.format,
            child.evaluation_option,
            &child.display,
            &child.children,
        );
    }
}

/// Assert the FIELD tree of one host container against the modeled fields.
fn assert_field_tree(
    doc: &acadrust::CadDocument,
    container: acadrust::types::Handle,
    fields: &[FieldSpan],
) {
    let stored = match doc.objects.get(&container) {
        Some(ObjectType::Field(field)) => field,
        other => panic!("the container {container:?} is not a FIELD: {other:?}"),
    };
    assert_eq!(stored.evaluator_id, "_text");
    assert_eq!(stored.child_fields.len(), fields.len());
    for (handle, field) in stored.child_fields.iter().zip(fields) {
        assert_field_object(
            doc,
            *handle,
            container,
            &field.evaluator,
            &field.code,
            &field.format,
            field.evaluation_option,
            &field.display,
            &field.children,
        );
    }
    // Every nested FIELD object is registered in the drawing's FIELDLIST.
    let listed: Vec<acadrust::types::Handle> = doc
        .objects
        .values()
        .find_map(|object| match object {
            ObjectType::FieldList(list) => Some(list.fields.clone()),
            _ => None,
        })
        .expect("the written drawing carries a FIELDLIST");
    let mut stack = vec![container];
    while let Some(handle) = stack.pop() {
        assert!(
            listed.contains(&handle),
            "{handle:?} is missing from the written FIELDLIST"
        );
        if let Some(ObjectType::Field(field)) = doc.objects.get(&handle) {
            stack.extend(field.child_fields.iter().copied());
        }
    }
}

/// One plain host per host kind: TEXT, MTEXT, a 1 x 1 TABLE and a block with
/// an ATTDEF plus an INSERT carrying one ATTRIB. Each host's text is distinct
/// so the imported entities are found by their text. No field objects yet.
fn plain_hosts_doc() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();

    let mut text = acadrust::entities::Text::new();
    text.value = TEXT_VALUE.into();
    text.height = 2.5;
    doc.add_entity(EntityType::Text(text)).expect("add TEXT");

    let mut mtext = acadrust::entities::MText::new();
    mtext.value = MTEXT_VALUE.into();
    mtext.height = 2.0;
    doc.add_entity(EntityType::MText(Box::new(mtext)))
        .expect("add MTEXT");

    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 1);
    table.set_column_width(0, 4.0);
    table.set_row_height(0, 3.0);
    table.set_cell_text(0, 0, TABLE_VALUE);
    doc.add_entity(EntityType::Table(Box::new(table)))
        .expect("add TABLE");

    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("NESTED");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");
    let mut definition = acadrust::entities::AttributeDefinition::new(
        "TAG".into(),
        "Value?".into(),
        ATTDEF_VALUE.into(),
    );
    definition.common.owner_handle = block_handle;
    definition.insertion_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    definition.alignment_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    definition.height = 2.5;
    doc.add_entity(EntityType::AttributeDefinition(definition))
        .expect("add ATTDEF member");

    let mut insert =
        acadrust::entities::Insert::new("NESTED", acadrust::types::Vector3::new(10.0, 20.0, 0.0));
    let mut attribute = acadrust::entities::AttributeEntity::new("TAG".into(), ATTRIB_VALUE.into());
    attribute.common.handle = doc.allocate_handle();
    attribute.insertion_point = acadrust::types::Vector3::new(10.0, 20.0, 0.0);
    attribute.alignment_point = acadrust::types::Vector3::new(10.0, 20.0, 0.0);
    attribute.height = 2.5;
    insert.attributes.push(attribute);
    doc.add_entity(EntityType::Insert(insert))
        .expect("add INSERT");
    doc
}

/// A TEXT host with the plain text `5` and no field objects.
fn plain_text_drawing() -> ImportedDrawing {
    let mut doc = acadrust::CadDocument::new();
    let mut text = acadrust::entities::Text::new();
    text.value = "5".into();
    text.height = 2.5;
    doc.add_entity(EntityType::Text(text)).expect("add TEXT");
    import(dxf_bytes(&doc))
}

fn entity_id_by_text(database: &cad_db::DrawingDatabase, text: &str) -> EntityId {
    database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text: value, .. } if value == text => Some(entity.id),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a text host '{text}' is imported"))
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

fn set_nested_row(
    database: &mut cad_db::DrawingDatabase,
    entity: EntityId,
    host: FieldHostKind,
    mtext: bool,
    display: &str,
) {
    let row = FieldRow::from_parts_at(entity, host, TEMPLATE.into(), mtext, nested_fields(display))
        .expect("the nested field row is well formed");
    database.set_field_row(row);
}

fn assert_same_row(after: &FieldRow, before: &FieldRow, host: FieldHostKind) {
    assert_eq!(after.host, host);
    assert_eq!(after.template, before.template);
    assert_eq!(after.mtext, before.mtext);
    assert_eq!(after.fields, before.fields);
}

#[test]
fn nested_acexpr_fields_export_a_field_tree_and_roundtrip_on_every_host() {
    let mut drawing = import(dxf_bytes(&plain_hosts_doc()));
    let text_id = entity_id_by_text(&drawing.database, TEXT_VALUE);
    let mtext_id = entity_id_by_text(&drawing.database, MTEXT_VALUE);
    let attdef_id = attdef_id_of(&drawing.database, ATTDEF_VALUE);
    let insert_id = insert_id_of(&drawing.database, ATTRIB_VALUE);
    let table_id = table_id_of(&drawing.database, TABLE_VALUE);
    let hosts = [
        (text_id, FieldHostKind::Entity, false, TEXT_VALUE),
        (mtext_id, FieldHostKind::Entity, true, MTEXT_VALUE),
        (
            attdef_id,
            FieldHostKind::AttributeDefinition,
            false,
            ATTDEF_VALUE,
        ),
        (
            insert_id,
            FieldHostKind::Attribute { index: 0 },
            false,
            ATTRIB_VALUE,
        ),
        (
            table_id,
            FieldHostKind::TableCell { row: 0, column: 0 },
            false,
            TABLE_VALUE,
        ),
    ];
    for (entity, host, mtext, display) in hosts {
        set_nested_row(&mut drawing.database, entity, host, mtext, display);
    }
    let rows = drawing.database.field_rows();
    assert_eq!(rows.len(), 5, "all five hosts carry a field row");
    assert!(rows
        .values()
        .all(|row| row.fields[0].children.len() == 2
            && row.fields[0].children[1].children.len() == 2));

    for format in FORMATS {
        let (bytes, report) = export_with(&drawing.database, format);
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
        let note = report
            .notes
            .iter()
            .find(|note| note.code == "export.note.fields_written")
            .expect("the fields note");
        assert!(
            note.message.contains("nested child field(s)"),
            "{format:?}: {}",
            note.message
        );
        assert!(
            note.message.contains("20 nested child field(s)"),
            "{}",
            note.message
        );

        let written = read_written(&bytes, format);

        // TEXT: container -> one AcExpr -> two operands (second with two).
        let text = written
            .entities()
            .find_map(|entity| match entity {
                EntityType::Text(text) if text.value == TEXT_VALUE => Some(text),
                _ => None,
            })
            .expect("the TEXT host is written");
        let text_xdict = text
            .common
            .xdictionary_handle
            .expect("the TEXT keeps its ACAD_FIELD dictionary");
        assert_field_tree(
            &written,
            container_field(&written, text_xdict),
            &nested_fields(TEXT_VALUE),
        );

        // MTEXT.
        let mtext = written
            .entities()
            .find_map(|entity| match entity {
                EntityType::MText(mtext) if mtext.value == MTEXT_VALUE => Some(mtext),
                _ => None,
            })
            .expect("the MTEXT host is written");
        let mtext_xdict = mtext
            .common
            .xdictionary_handle
            .expect("the MTEXT keeps its ACAD_FIELD dictionary");
        assert_field_tree(
            &written,
            container_field(&written, mtext_xdict),
            &nested_fields(MTEXT_VALUE),
        );

        // ATTDEF default.
        let attdef = written
            .entities()
            .find_map(|entity| match entity {
                EntityType::AttributeDefinition(definition) if definition.tag == "TAG" => {
                    Some(definition)
                }
                _ => None,
            })
            .expect("the ATTDEF member is written");
        assert_eq!(attdef.default_value, ATTDEF_VALUE);
        let attdef_xdict = attdef
            .common
            .xdictionary_handle
            .expect("the ATTDEF keeps its ACAD_FIELD dictionary");
        assert_field_tree(
            &written,
            container_field(&written, attdef_xdict),
            &nested_fields(ATTDEF_VALUE),
        );

        // INSERT attribute value.
        let insert = written
            .entities()
            .find_map(|entity| match entity {
                EntityType::Insert(insert) if insert.block_name == "NESTED" => Some(insert),
                _ => None,
            })
            .expect("the INSERT is written");
        assert_eq!(insert.attributes.len(), 1);
        assert_eq!(insert.attributes[0].value, ATTRIB_VALUE);
        let attrib_xdict = insert.attributes[0]
            .common
            .xdictionary_handle
            .expect("the ATTRIB keeps its ACAD_FIELD dictionary");
        assert_field_tree(
            &written,
            container_field(&written, attrib_xdict),
            &nested_fields(ATTRIB_VALUE),
        );

        // TABLE cell field content.
        let table = written
            .entities()
            .find_map(|entity| match entity {
                EntityType::Table(table) => Some(table),
                _ => None,
            })
            .expect("the TABLE is written");
        let content = &table.rows[0].cells[0].contents[0];
        assert_eq!(content.content_type, TableCellContentType::Field);
        let container = content
            .field_handle
            .expect("the cell content names its FIELD container");
        assert_field_tree(&written, container, &nested_fields(TABLE_VALUE));

        // Re-import the same bytes: each row keeps its nested tree.
        let round = import(bytes);
        let after_text = round
            .database
            .field_row(entity_id_by_text(&round.database, TEXT_VALUE))
            .cloned()
            .expect("the TEXT row survives the round trip");
        let before_text = drawing
            .database
            .field_row(text_id)
            .cloned()
            .expect("the original TEXT row");
        assert_same_row(&after_text, &before_text, FieldHostKind::Entity);
        assert_eq!(
            after_text.fields[0].children,
            before_text.fields[0].children
        );

        let after_mtext = round
            .database
            .field_row(entity_id_by_text(&round.database, MTEXT_VALUE))
            .cloned()
            .expect("the MTEXT row survives the round trip");
        let before_mtext = drawing
            .database
            .field_row(mtext_id)
            .cloned()
            .expect("the original MTEXT row");
        assert_same_row(&after_mtext, &before_mtext, FieldHostKind::Entity);
        assert_eq!(
            after_mtext.fields[0].children,
            before_mtext.fields[0].children
        );

        let round_attdef = attdef_id_of(&round.database, ATTDEF_VALUE);
        let after_attdef = round
            .database
            .field_row_at(round_attdef, FieldHostKind::AttributeDefinition)
            .cloned()
            .expect("the ATTDEF row survives the round trip");
        let before_attdef = drawing
            .database
            .field_row_at(attdef_id, FieldHostKind::AttributeDefinition)
            .cloned()
            .expect("the original ATTDEF row");
        assert_same_row(
            &after_attdef,
            &before_attdef,
            FieldHostKind::AttributeDefinition,
        );
        assert_eq!(
            after_attdef.fields[0].children,
            before_attdef.fields[0].children
        );

        let round_insert = insert_id_of(&round.database, ATTRIB_VALUE);
        let attrib_host = FieldHostKind::Attribute { index: 0 };
        let after_attrib = round
            .database
            .field_row_at(round_insert, attrib_host)
            .cloned()
            .expect("the ATTRIB row survives the round trip");
        let before_attrib = drawing
            .database
            .field_row_at(insert_id, attrib_host)
            .cloned()
            .expect("the original ATTRIB row");
        assert_same_row(&after_attrib, &before_attrib, attrib_host);
        assert_eq!(
            after_attrib.fields[0].children,
            before_attrib.fields[0].children
        );

        let round_table = table_id_of(&round.database, TABLE_VALUE);
        let cell_host = FieldHostKind::TableCell { row: 0, column: 0 };
        let after_cell = round
            .database
            .field_row_at(round_table, cell_host)
            .cloned()
            .expect("the TABLE cell row survives the round trip");
        let before_cell = drawing
            .database
            .field_row_at(table_id, cell_host)
            .cloned()
            .expect("the original TABLE cell row");
        assert_same_row(&after_cell, &before_cell, cell_host);
        assert_eq!(
            after_cell.fields[0].children,
            before_cell.fields[0].children
        );

        let diagnostics = &round.report.diagnostics;
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "import.field_modeled"),
            "{format:?}: {diagnostics:?}"
        );
        assert!(
            !diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == "import.field_malformed"
                    || diagnostic.code == "import.field_static"
                    || diagnostic.code == "import.field_unknown"),
            "{format:?}: {diagnostics:?}"
        );
    }
}

fn field_object_count(doc: &acadrust::CadDocument) -> usize {
    doc.objects
        .values()
        .filter(|object| matches!(object, ObjectType::Field(_)))
        .count()
}

#[test]
fn flat_field_rows_still_write_no_nested_children_or_extra_field_objects() {
    let mut doc = acadrust::CadDocument::new();
    let mut text = acadrust::entities::Text::new();
    text.height = 2.5;
    let host = doc.add_entity(EntityType::Text(text)).expect("add TEXT");
    doc.set_text_field(
        host,
        TEMPLATE,
        vec![acadrust::fields::NewField::new(
            "\\AcVar Date \\f \"yyyy-MM-dd\"",
            "2026-12-21",
        )],
    )
    .expect("attach a flat Date field to the TEXT");
    let before = import(dxf_bytes(&doc));
    let row = before
        .database
        .field_row(entity_id_by_text(&before.database, "2026-12-21"))
        .cloned()
        .expect("the flat row is modeled");
    assert!(row.fields[0].children.is_empty());

    for format in FORMATS {
        let (bytes, report) = export_with(&before.database, format);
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
        let note = report
            .notes
            .iter()
            .find(|note| note.code == "export.note.fields_written")
            .expect("the fields note");
        assert!(
            !note.message.contains("nested child field(s)"),
            "{format:?}: {}",
            note.message
        );

        let written = read_written(&bytes, format);
        // Exactly the container and its one direct child: no nested FIELD
        // object was added and the direct child's child list stays empty.
        assert_eq!(
            field_object_count(&written),
            2,
            "{format:?}: the flat row writes only container + direct child"
        );
        assert_eq!(written.fields.len(), 2);
        let list = written
            .objects
            .values()
            .find_map(|object| match object {
                ObjectType::FieldList(list) => Some(list),
                _ => None,
            })
            .expect("the FIELDLIST is written");
        assert_eq!(list.fields.len(), 2);
        let text = written
            .entities()
            .find_map(|entity| match entity {
                EntityType::Text(text) if text.value == "2026-12-21" => Some(text),
                _ => None,
            })
            .expect("the TEXT host is written");
        let container = container_field(
            &written,
            text.common.xdictionary_handle.expect("TEXT xdict"),
        );
        let stored = match written.objects.get(&container) {
            Some(ObjectType::Field(field)) => field,
            other => panic!("the container is not a FIELD: {other:?}"),
        };
        assert_eq!(stored.child_fields.len(), 1);
        match written.objects.get(&stored.child_fields[0]) {
            Some(ObjectType::Field(child)) => {
                assert_eq!(child.evaluator_id, "AcVar");
                assert!(child.child_fields.is_empty(), "{format:?}");
            }
            other => panic!("the direct child is not a FIELD: {other:?}"),
        }

        let round = import(bytes);
        let after = round
            .database
            .field_row(entity_id_by_text(&round.database, "2026-12-21"))
            .cloned()
            .expect("the flat row survives the round trip");
        assert_eq!(after.template, row.template);
        assert_eq!(after.host, row.host);
        assert_eq!(after.mtext, row.mtext);
        assert_eq!(after.fields, row.fields);
        assert!(after.fields[0].children.is_empty());
    }
}

fn valid_nested_row(entity: EntityId) -> FieldRow {
    FieldRow::from_parts_at(
        entity,
        FieldHostKind::Entity,
        TEMPLATE.into(),
        false,
        nested_fields("5"),
    )
    .expect("the nested row is well formed")
}

/// Export one crafted row on a TEXT host whose static text is `5`; assert the
/// row is dropped with exactly `expected` as its `export.field_*` diagnostic
/// and that no FIELD object is written (the host keeps its static text).
fn assert_dropped(row: FieldRow, expected: &str) {
    let mut drawing = plain_text_drawing();
    let host = entity_id_by_text(&drawing.database, "5");
    let mut row = row;
    row.entity = host;
    drawing.database.set_field_row(row);
    let (bytes, report) = export_with(&drawing.database, crate::export::ExportFormat::DxfText);
    let field_notes: Vec<&str> = report
        .notes
        .iter()
        .filter(|note| note.code.starts_with("export.field_"))
        .map(|note| note.code.as_str())
        .collect();
    assert_eq!(field_notes, [expected], "{:?}", report.notes);
    assert!(report.counts.dropped > 0, "{expected}");
    assert!(
        matches!(report.completeness, Completeness::Missing(_)),
        "{expected}: {:?}",
        report.completeness
    );
    let written = read_written(&bytes, crate::export::ExportFormat::DxfText);
    assert_eq!(field_object_count(&written), 0, "{expected}");
    assert!(written.fields.is_empty(), "{expected}");
    let round = import(bytes);
    assert_eq!(
        round.database.field_rows().len(),
        0,
        "{expected}: no field row is invented"
    );
    let text = round
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        });
    assert_eq!(text.as_deref(), Some("5"), "{expected}: static text stays");
}

#[test]
fn unexpressible_nested_shapes_keep_static_text_and_name_their_diagnostic() {
    let host = EntityId(1);

    // A nested child using the `_text` container evaluator (the import models
    // no nested `_text` container).
    let mut row = valid_nested_row(host);
    row.fields[0].children[0] = leaf("_text", TEMPLATE, "", 63, "5");
    assert_dropped(row, "export.field_nested_container_not_modeled");

    // A nested child code referencing an object handle (`_ObjIdx`).
    let mut row = valid_nested_row(host);
    row.fields[0].children[0] = leaf(
        "AcObjProp",
        "\\AcObjProp Object(%<\\_ObjIdx 0>%).Area",
        "",
        63,
        "5",
    );
    assert_dropped(row, "export.field_referenced_objects_not_modeled");

    // The same object reference on a flat direct child keeps the old refusal.
    let mut row = valid_nested_row(host);
    row.fields[0].children.clear();
    row.fields[0].code = "\\AcObjProp Object(%<\\_ObjIdx 0>%).Area".into();
    assert_dropped(row, "export.field_referenced_objects_not_modeled");

    // A direct child code naming a nested operand the row does not store.
    let mut row = valid_nested_row(host);
    row.fields[0].code = "\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 7>%)".into();
    assert_dropped(row, "export.field_nested_operand_missing");

    // A flat direct child whose code references a nested operand with no
    // children at all (the R57 refusal, now named for the missing operand).
    let mut row = valid_nested_row(host);
    row.fields[0].children.clear();
    row.fields[0].code = "\\AcExpr (%<\\_FldIdx 0>%)".into();
    assert_dropped(row, "export.field_nested_operand_missing");

    // A nested child whose own code references a missing grandchild operand.
    let mut row = valid_nested_row(host);
    row.fields[0].children[1].code = "\\AcExpr (%<\\_FldIdx 0>%+%<\\_FldIdx 4>%)".into();
    assert_dropped(row, "export.field_nested_operand_missing");

    // A direct child that both writes operands inline and models nested
    // children: acadrust would split the inline operand into an extra child.
    let mut row = valid_nested_row(host);
    row.fields[0].code = "\\AcExpr (%<\\AcVar Title>%+%<\\_FldIdx 0>%)".into();
    row.fields[0].children.truncate(1);
    assert_dropped(row, "export.field_nested_inline_operands");

    // A nested tree deeper than the 16-level cap (17 entries below the direct
    // child: the leaf sits at level 17).
    let mut deep = leaf("AcVar", "\\AcVar Title", "", 63, "5");
    for _ in 0..16 {
        deep = FieldChild {
            evaluator: "AcExpr".into(),
            code: "\\AcExpr 1".into(),
            format: String::new(),
            evaluation_option: 63,
            display: "1".into(),
            children: vec![deep],
            object_refs: Vec::new(),
        };
    }
    let mut row = valid_nested_row(host);
    row.fields[0].code = "\\AcExpr 1".into();
    row.fields[0].children = vec![deep];
    assert_dropped(row, "export.field_nested_depth");

    // Direct plus nested entries over the 64 field-entry cap (one direct child
    // plus 64 nested leaves = 65 entries).
    let mut row = valid_nested_row(host);
    row.fields[0].code = "\\AcExpr 1".into();
    row.fields[0].children = (0..64)
        .map(|_| leaf("AcVar", "\\AcVar Title", "", 63, "5"))
        .collect();
    assert_dropped(row, "export.field_nested_count");

    // A nested entry with an empty evaluator.
    let mut row = valid_nested_row(host);
    row.fields[0].children[0].evaluator.clear();
    assert_dropped(row, "export.field_nested_invalid");
}
