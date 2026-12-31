//! Static field import honesty contract.
//!
//! Field objects attached to TEXT/MTEXT/ATTDEF/ATTRIB or TABLE cells keep
//! their cached display text verbatim during import: a structurally
//! representable host becomes a `tables/fields.json` row (on the entity itself,
//! on the TABLE cell, or on the owning INSERT at the attribute index) and is
//! downgraded to `Partial` (no automatic update). A shape this build cannot
//! represent keeps its cached text, reports `import.field_static` and writes no
//! row. Unknown evaluators and malformed wiring get their own stable
//! diagnostics, and the report is aggregated once per import instead of once
//! per host.

use super::*;

fn dxf_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("the synthetic field DXF writes")
}

fn dwg_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DwgWriter::write_to_vec(doc).expect("the synthetic field DWG writes")
}

fn import(bytes: Vec<u8>) -> ImportedDrawing {
    AcadrustImporter::default()
        .import(&request(bytes), &|| false)
        .expect("the synthetic field drawing imports")
}

fn has_code(diagnostics: &[Diagnostic], code: &str) -> bool {
    diagnostics.iter().any(|diagnostic| diagnostic.code == code)
}

fn text_of(drawing: &ImportedDrawing) -> Option<String> {
    drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Text { text, .. } => Some(text.clone()),
            _ => None,
        })
}

fn field_row_of(drawing: &ImportedDrawing) -> Option<cad_domain::FieldRow> {
    drawing.database.entities().find_map(|entity| {
        if matches!(entity.geometry, SemanticGeometry::Text { .. }) {
            drawing.database.field_row(entity.id).cloned()
        } else {
            None
        }
    })
}

fn field_text_doc(value: &str) -> (acadrust::CadDocument, acadrust::Handle) {
    let mut doc = acadrust::CadDocument::new();
    let mut text = acadrust::entities::Text::new();
    text.insertion_point = acadrust::types::Vector3::new(1.0, 2.0, 0.0);
    text.height = 2.5;
    let host = doc.add_entity(EntityType::Text(text)).expect("add TEXT");
    doc.set_text_field(
        host,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new(
            "\\AcVar Date \\f \"yyyy-MM-dd\"",
            value,
        )],
    )
    .expect("attach a field to the TEXT");
    (doc, host)
}

const TWO_CHILD_TEMPLATE: &str = "%<\\_FldIdx 0>% / DRAWN: %<\\_FldIdx 1>%";
const TWO_CHILD_SHOWN: &str = "2026-12-31 / DRAWN: Pump Station";

/// Move the children of the field `parent` to each other's handles, so the
/// handles run against the FIELD child list; the list keeps the order in which
/// the fields were made. Mirrors acadrust's own `field_child_order` test.
fn turn_child_handles(doc: &mut acadrust::CadDocument, parent: acadrust::Handle) {
    let field =
        |doc: &acadrust::CadDocument, handle: acadrust::Handle| match doc.objects.get(&handle) {
            Some(acadrust::objects::ObjectType::Field(field)) => (**field).clone(),
            other => panic!("{handle:?} is a FIELD, not {other:?}"),
        };
    let mut list = field(doc, parent).child_fields;
    let children: Vec<_> = list.iter().map(|child| field(doc, *child)).collect();
    list.reverse();
    for (mut child, &handle) in children.into_iter().zip(&list) {
        assert!(
            child.child_fields.is_empty(),
            "only for fields without children"
        );
        child.handle = handle;
        let index = doc.fields.get_mut(&handle).expect("child definition");
        index.evaluator.clone_from(&child.evaluator_id);
        index.code.clone_from(&child.code);
        index.objects.clone_from(&child.referenced_objects);
        doc.objects.insert(
            handle,
            acadrust::objects::ObjectType::Field(Box::new(child)),
        );
    }
    let Some(acadrust::objects::ObjectType::Field(parent)) = doc.objects.get_mut(&parent) else {
        panic!("the parent is not a FIELD");
    };
    assert!(list
        .windows(2)
        .all(|pair| pair[0].value() > pair[1].value()));
    parent.child_fields = list;
}

/// A TEXT host with two child fields whose handles run against the FIELD child
/// list order: list[0] is Date (higher handle), list[1] is Title (lower).
fn two_child_text_with_turned_handles(
) -> (acadrust::CadDocument, acadrust::Handle, acadrust::Handle) {
    let mut doc = acadrust::CadDocument::new();
    let mut text = acadrust::entities::Text::new();
    text.height = 2.5;
    let host = doc.add_entity(EntityType::Text(text)).expect("add TEXT");
    let container = doc
        .set_text_field(
            host,
            TWO_CHILD_TEMPLATE,
            vec![
                acadrust::fields::NewField::new("\\AcVar Date \\f \"yyyy-MM-dd\"", "2026-12-31"),
                acadrust::fields::NewField::new("\\AcVar Title", "Pump Station"),
            ],
        )
        .expect("attach two fields to the TEXT");
    turn_child_handles(&mut doc, container);
    (doc, host, container)
}

#[test]
fn multi_child_field_rows_follow_the_field_list_order_not_handle_order() {
    let (doc, _host, _container) = two_child_text_with_turned_handles();
    let drawing = import(dxf_bytes(&doc));

    assert_eq!(text_of(&drawing).as_deref(), Some(TWO_CHILD_SHOWN));
    let row = field_row_of(&drawing).expect("the two-child host is modeled");
    assert_eq!(row.template, TWO_CHILD_TEMPLATE);
    assert_eq!(row.fields.len(), 2);
    // The child list order (Date, Title), not the ascending handle order
    // (which would put Title first). `%<\_FldIdx N>%` names list index N.
    assert_eq!(row.fields[0].code, "\\AcVar Date \\f \"yyyy-MM-dd\"");
    assert_eq!(row.fields[0].display, "2026-12-31");
    assert_eq!(row.fields[1].code, "\\AcVar Title");
    assert_eq!(row.fields[1].display, "Pump Station");
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_modeled"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert_eq!((row.fields[0].start, row.fields[0].end), (0, 10));
    assert_eq!((row.fields[1].start, row.fields[1].end), (20, 32));
}

#[test]
fn cached_template_resolves_inline_fldidx_in_field_list_order() {
    let (doc, _host, container) = two_child_text_with_turned_handles();
    // The container's template is inline `%<\_FldIdx N>%`; the cached children
    // come from the FIELD child list (Date, Title), not ascending handles.
    assert_eq!(
        crate::fields_static::cached_cell_field_display(&doc, container).as_deref(),
        Some(TWO_CHILD_SHOWN)
    );
}

/// A block definition plus an INSERT whose ATTRIB child carries a field.
///
/// A standalone ATTRIB is deliberately not a model-space block child in
/// acadrust, so the real imported attribute path is the INSERT's trailing
/// ATTRIB child.
fn insert_with_field_attrib() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("TAGGED");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");

    let mut definition = acadrust::entities::AttributeDefinition::new(
        "TAG".into(),
        "Value?".into(),
        "cached".into(),
    );
    definition.common.owner_handle = block_handle;
    definition.insertion_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    definition.alignment_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    definition.height = 2.5;
    doc.add_entity(EntityType::AttributeDefinition(definition))
        .expect("add ATTDEF member");

    let mut insert =
        acadrust::entities::Insert::new("TAGGED", acadrust::types::Vector3::new(10.0, 20.0, 0.0));
    let attribute_handle = doc.allocate_handle();
    let mut attribute = acadrust::entities::AttributeEntity::new("TAG".into(), "cached".into());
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
        vec![acadrust::fields::NewField::new("\\AcVar Date", "cached")],
    )
    .expect("attach a field to the INSERT's ATTRIB");
    doc
}

#[test]
fn dxf_text_field_builds_a_field_row_and_keeps_the_cached_text() {
    let (doc, _host) = field_text_doc("2026-12-21");
    let drawing = import(dxf_bytes(&doc));

    assert_eq!(text_of(&drawing).as_deref(), Some("2026-12-21"));
    let row = field_row_of(&drawing).expect("the TEXT field host is modeled");
    assert_eq!(row.template, "%<\\_FldIdx 0>%");
    assert!(!row.mtext);
    assert_eq!(row.fields.len(), 1);
    assert_eq!(row.fields[0].evaluator, "AcVar");
    assert_eq!(row.fields[0].code, "\\AcVar Date \\f \"yyyy-MM-dd\"");
    assert_eq!(row.fields[0].format, "yyyy-MM-dd");
    assert_eq!(row.fields[0].evaluation_option, 32);
    assert_eq!(row.fields[0].display, "2026-12-21");
    assert_eq!((row.fields[0].start, row.fields[0].end), (0, 10));
    let diagnostics = &drawing.report.diagnostics;
    let modeled_diag = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.field_modeled")
        .unwrap_or_else(|| panic!("a modeled-field diagnostic must exist: {diagnostics:?}"));
    assert!(
        modeled_diag.message.contains("field table"),
        "{}",
        modeled_diag.message
    );
    assert!(
        modeled_diag.message.contains("1 TEXT/MTEXT host(s)"),
        "{}",
        modeled_diag.message
    );
    assert!(
        modeled_diag.message.contains("field object(s)"),
        "{}",
        modeled_diag.message
    );
    assert!(
        !has_code(diagnostics, "import.field_static"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_unknown"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert!(
        matches!(drawing.report.completeness, Completeness::Partial(_)),
        "{:?}",
        drawing.report.completeness
    );
    let capability = drawing
        .report
        .capabilities
        .iter()
        .find(|capability| capability.type_key == "AcDbText")
        .expect("the TEXT capability is recorded");
    assert_eq!(capability.semantic, SupportStatus::Partial);
}

#[test]
fn dwg_mtext_field_builds_an_mtext_field_row() {
    let mut doc = acadrust::CadDocument::new();
    let mut mtext = acadrust::entities::MText::new();
    mtext.height = 2.0;
    let host = doc
        .add_entity(EntityType::MText(Box::new(mtext)))
        .expect("add MTEXT");
    doc.set_text_field(
        host,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new(
            "\\AcVar Date",
            "2026-12-21",
        )],
    )
    .expect("attach a field to the MTEXT");

    let drawing = import(dwg_bytes(&doc));
    assert_eq!(text_of(&drawing).as_deref(), Some("2026-12-21"));
    let row = field_row_of(&drawing).expect("the MTEXT field host is modeled");
    assert!(row.mtext);
    assert_eq!(row.fields[0].display, "2026-12-21");
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_modeled"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_unknown"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
fn a_text_without_field_objects_has_no_field_diagnostic() {
    let mut doc = acadrust::CadDocument::new();
    let mut text = acadrust::entities::Text::new();
    // Field-looking characters without a field object are ordinary text.
    text.value = "%<\\AcVar Date>%".into();
    text.height = 1.0;
    doc.add_entity(EntityType::Text(text)).expect("add TEXT");

    let drawing = import(dxf_bytes(&doc));
    assert_eq!(
        text_of(&drawing).as_deref(),
        Some("%<\\AcVar Date>%"),
        "the literal text is preserved"
    );
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("import.field_")),
        "{:?}",
        drawing.report.diagnostics
    );
}

#[test]
fn many_field_hosts_report_one_bounded_static_diagnostic() {
    let mut doc = acadrust::CadDocument::new();
    for index in 0..4 {
        let mut text = acadrust::entities::Text::new();
        text.height = 1.0;
        let host = doc.add_entity(EntityType::Text(text)).expect("add TEXT");
        doc.set_text_field(
            host,
            "%<\\_FldIdx 0>%",
            vec![acadrust::fields::NewField::new(
                "\\AcVar Date",
                format!("2026-12-2{index}"),
            )],
        )
        .expect("attach a field");
    }

    let drawing = import(dxf_bytes(&doc));
    let static_diags: Vec<&Diagnostic> = drawing
        .report
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.code == "import.field_modeled")
        .collect();
    assert_eq!(static_diags.len(), 1, "{:?}", drawing.report.diagnostics);
    assert!(
        static_diags[0].message.contains("4 TEXT/MTEXT host(s)"),
        "{}",
        static_diags[0].message
    );
    assert!(
        static_diags[0].message.contains("field object(s)"),
        "{}",
        static_diags[0].message
    );
}

#[test]
fn unknown_field_evaluator_gets_a_separate_stable_diagnostic() {
    let mut doc = acadrust::CadDocument::new();
    let mut text = acadrust::entities::Text::new();
    text.height = 1.0;
    let host = doc.add_entity(EntityType::Text(text)).expect("add TEXT");
    doc.set_text_field(
        host,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new("\\AcBogus Value", "cached")],
    )
    .expect("attach an unknown-evaluator field");

    let drawing = import(dxf_bytes(&doc));
    assert_eq!(text_of(&drawing).as_deref(), Some("cached"));
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_modeled"),
        "{diagnostics:?}"
    );
    assert!(
        has_code(diagnostics, "import.field_unknown"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
fn exported_text_fields_write_field_objects_and_reimport_the_same_row() {
    let (doc, _host) = field_text_doc("2026-12-21");
    let imported = import(dxf_bytes(&doc));
    let before = field_row_of(&imported).expect("the imported row");
    let (bytes, report) = crate::export::export(&crate::export::ExportRequest {
        database: &imported.database,
        document_id: cad_domain::DocumentId(1),
        space: crate::export::ExportSpace::Model,
        format: crate::export::ExportFormat::DxfText,
        acis_version: crate::export::AcisVersion::default(),
        dxf_target: crate::export::DxfTarget::default(),
        limits: crate::export::ExportLimits::default(),
        units: None,
    })
    .expect("the field drawing exports");
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.note.fields_written"),
        "{:?}",
        report.notes
    );
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code.starts_with("export.field_")),
        "{:?}",
        report.notes
    );
    let round = import(bytes);
    assert_eq!(text_of(&round).as_deref(), Some("2026-12-21"));
    let after = field_row_of(&round).expect("the re-imported row");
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
}

#[test]
fn a_display_text_mismatch_is_reported_as_malformed() {
    let (mut doc, host) = field_text_doc("cached");
    if let Some(EntityType::Text(text)) = doc.get_entity_mut(host) {
        text.value = "edited cached display".into();
    }

    let drawing = import(dxf_bytes(&doc));
    assert_eq!(
        text_of(&drawing).as_deref(),
        Some("edited cached display"),
        "the cached display text is still kept verbatim"
    );
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_static"),
        "{diagnostics:?}"
    );
    assert!(
        has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_unknown"),
        "{diagnostics:?}"
    );
}

#[test]
fn attrib_field_is_modeled_on_the_owning_insert_and_keeps_the_cached_text() {
    let doc = insert_with_field_attrib();
    let drawing = import(dxf_bytes(&doc));
    let (insert_id, value) = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert { attributes, .. } => attributes
                .iter()
                .find(|attribute| attribute.tag == "TAG")
                .map(|attribute| (entity.id, attribute.value.clone())),
            _ => None,
        })
        .expect("the INSERT attribute value is imported");
    assert_eq!(value, "cached");
    let row = drawing
        .database
        .field_row_at(insert_id, cad_domain::FieldHostKind::Attribute { index: 0 })
        .expect("the ATTRIB field is modeled on the INSERT at attribute 0");
    assert_eq!(row.entity, insert_id);
    assert_eq!(row.template, "%<\\_FldIdx 0>%");
    assert!(!row.mtext);
    assert_eq!(row.fields.len(), 1);
    assert_eq!(row.fields[0].evaluator, "AcVar");
    assert_eq!(row.fields[0].code, "\\AcVar Date");
    assert_eq!(row.fields[0].display, "cached");
    assert!(row.validate_against_text("cached"));
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_modeled"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_static"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_unknown"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

#[test]
fn table_cell_field_is_modeled_on_the_cell_and_keeps_the_cached_text() {
    let mut doc = acadrust::CadDocument::new();
    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 1);
    table.set_column_width(0, 4.0);
    table.set_row_height(0, 3.0);
    table.set_cell_text(0, 0, "");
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

    let drawing = import(dxf_bytes(&doc));
    let (table_id, cell_text) = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table) => {
                table.cell(0, 0).map(|cell| (entity.id, cell.text.clone()))
            }
            _ => None,
        })
        .expect("the TABLE is imported");
    assert_eq!(cell_text, "2026-12-21");
    let row = drawing
        .database
        .field_row_at(
            table_id,
            cad_domain::FieldHostKind::TableCell { row: 0, column: 0 },
        )
        .expect("the TABLE cell field is modeled on cell (0, 0)");
    assert_eq!(row.entity, table_id);
    assert_eq!(row.template, "%<\\_FldIdx 0>%");
    assert!(!row.mtext);
    assert_eq!(row.fields.len(), 1);
    assert_eq!(row.fields[0].evaluator, "AcVar");
    assert_eq!(row.fields[0].code, "\\AcVar Date");
    assert_eq!(row.fields[0].display, "2026-12-21");
    assert!(row.validate_against_text("2026-12-21"));
    let rows = drawing.database.table_cell_field_rows(table_id);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].0, (0, 0));
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_modeled"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_static"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_unknown"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
    assert!(matches!(
        drawing.report.completeness,
        Completeness::Partial(_)
    ));
}

/// A block definition whose ATTDEF default value carries a field.
fn attdef_with_field_doc() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("TAGGED");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");

    let mut definition = acadrust::entities::AttributeDefinition::new(
        "TAG".into(),
        "Value?".into(),
        "cached".into(),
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
fn attdef_field_is_modeled_on_the_definition_entity() {
    let drawing = import(dxf_bytes(&attdef_with_field_doc()));
    let (id, default_value) = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::AttributeDefinition(definition) if definition.tag == "TAG" => {
                Some((entity.id, definition.default_value.clone()))
            }
            _ => None,
        })
        .expect("the ATTDEF is imported");
    assert_eq!(default_value, "2026-12-21");
    let row = drawing
        .database
        .field_row_at(id, cad_domain::FieldHostKind::AttributeDefinition)
        .expect("the ATTDEF field row is hosted by the definition entity");
    assert_eq!(row.template, "%<\\_FldIdx 0>%");
    assert!(!row.mtext);
    assert_eq!(row.fields[0].evaluator, "AcVar");
    assert_eq!(row.fields[0].code, "\\AcVar Date");
    assert_eq!(row.fields[0].display, "2026-12-21");
    assert!(row.validate_against_text("2026-12-21"));
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_modeled"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_static"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_unknown"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
}

#[test]
fn an_unknown_table_cell_evaluator_keeps_its_cache_and_reports_unknown() {
    let mut doc = acadrust::CadDocument::new();
    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 1);
    table.set_column_width(0, 4.0);
    table.set_row_height(0, 3.0);
    table.set_cell_text(0, 0, "");
    let table_handle = doc
        .add_entity(EntityType::Table(Box::new(table)))
        .expect("add TABLE");
    doc.set_table_cell_field(
        table_handle,
        0,
        0,
        "%<\\_FldIdx 0>%",
        vec![acadrust::fields::NewField::new("\\AcBogus Value", "cached")],
    )
    .expect("attach an unknown-evaluator field to the TABLE cell");

    let drawing = import(dxf_bytes(&doc));
    let (table_id, cell_text) = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table) => {
                table.cell(0, 0).map(|cell| (entity.id, cell.text.clone()))
            }
            _ => None,
        })
        .expect("the TABLE is imported");
    assert_eq!(cell_text, "cached");
    let row = drawing
        .database
        .field_row_at(
            table_id,
            cad_domain::FieldHostKind::TableCell { row: 0, column: 0 },
        )
        .expect("the cell field is still modeled so UPDATEFIELD can report it");
    assert_eq!(row.fields[0].evaluator, "AcBogus");
    assert_eq!(row.fields[0].display, "cached");
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_modeled"),
        "{diagnostics:?}"
    );
    assert!(
        has_code(diagnostics, "import.field_unknown"),
        "{diagnostics:?}"
    );
    assert!(
        !has_code(diagnostics, "import.field_malformed"),
        "{diagnostics:?}"
    );
}

#[test]
fn plain_tables_and_attributes_without_field_objects_keep_no_rows_or_diagnostics() {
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

    let drawing = import(dxf_bytes(&doc));
    let table_id = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table)
                if table.cell(0, 0).map(|c| c.text.as_str()) == Some("plain cell") =>
            {
                Some(entity.id)
            }
            _ => None,
        })
        .expect("the plain TABLE is imported");
    assert!(drawing.database.table_cell_field_rows(table_id).is_empty());
    let insert_id = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert { attributes, .. }
                if attributes
                    .iter()
                    .any(|attribute| attribute.value == "plain value") =>
            {
                Some(entity.id)
            }
            _ => None,
        })
        .expect("the plain INSERT is imported");
    assert!(drawing
        .database
        .insert_attribute_field_rows(insert_id)
        .is_empty());
    let attdef_id = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::AttributeDefinition(definition)
                if definition.default_value == "plain default" =>
            {
                Some(entity.id)
            }
            _ => None,
        })
        .expect("the plain ATTDEF is imported");
    assert!(drawing.database.field_row(attdef_id).is_none());
    assert!(drawing.database.fields().is_empty());
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("import.field_")),
        "{:?}",
        drawing.report.diagnostics
    );
}
