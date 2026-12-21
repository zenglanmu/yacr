//! Static field import honesty contract.
//!
//! The importer has no field model, evaluation or update path. Field objects
//! attached to TEXT/MTEXT/ATTRIB or TABLE cells keep their cached display text
//! verbatim, report `import.field_static` and downgrade the host to `Partial`.
//! Unknown evaluators and malformed wiring get their own stable diagnostics,
//! and the report is aggregated once per import instead of once per host.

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
fn dxf_text_field_keeps_cached_text_and_reports_static_partial() {
    let (doc, _host) = field_text_doc("2026-12-21");
    let drawing = import(dxf_bytes(&doc));

    assert_eq!(text_of(&drawing).as_deref(), Some("2026-12-21"));
    let diagnostics = &drawing.report.diagnostics;
    let static_diag = diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.field_static")
        .unwrap_or_else(|| panic!("a static field diagnostic must exist: {diagnostics:?}"));
    assert!(
        static_diag.message.contains("static text"),
        "{}",
        static_diag.message
    );
    assert!(
        static_diag.message.contains("1 host(s)"),
        "{}",
        static_diag.message
    );
    assert!(
        static_diag.message.contains("field object(s)"),
        "{}",
        static_diag.message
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
fn dwg_mtext_field_keeps_cached_text_and_reports_static() {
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
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_static"),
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
        .filter(|diagnostic| diagnostic.code == "import.field_static")
        .collect();
    assert_eq!(static_diags.len(), 1, "{:?}", drawing.report.diagnostics);
    assert!(
        static_diags[0].message.contains("4 host(s)"),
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
        has_code(diagnostics, "import.field_static"),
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
fn attrib_field_keeps_cached_text_and_reports_static() {
    let doc = insert_with_field_attrib();
    let drawing = import(dxf_bytes(&doc));
    let value = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert { attributes, .. } => attributes
                .iter()
                .find(|attribute| attribute.tag == "TAG")
                .map(|attribute| attribute.value.clone()),
            _ => None,
        })
        .expect("the INSERT attribute value is imported");
    assert_eq!(value, "cached");
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_static"),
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
fn table_cell_field_keeps_cached_text_and_reports_static() {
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
    let cell_text = drawing
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table) => table.cell(0, 0).map(|cell| cell.text.clone()),
            _ => None,
        })
        .expect("the TABLE is imported");
    assert_eq!(cell_text, "2026-12-21");
    let diagnostics = &drawing.report.diagnostics;
    assert!(
        has_code(diagnostics, "import.field_static"),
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
