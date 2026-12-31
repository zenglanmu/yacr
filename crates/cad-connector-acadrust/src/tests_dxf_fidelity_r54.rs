//! Round-54 DXF/DWG fidelity regressions for acadrust 0.7.0.
//!
//! Every fixture here is synthesized with acadrust's own writers and parsed
//! back through the real readers before the connector sees it (or written into
//! a DWG and damaged at a documented byte range). These are writer/reader
//! agreement tests, **not** vendor-sample or AutoCAD acceptance.

use super::*;
use std::sync::Arc;

fn request(bytes: Vec<u8>) -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}

fn import_bytes(bytes: Vec<u8>) -> ImportedDrawing {
    AcadrustImporter::default()
        .import(&request(bytes), &|| false)
        .expect("the synthetic fixture imports")
}

fn dxf_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DxfWriter::new(doc)
        .write_to_vec()
        .expect("write synthetic DXF")
}

fn dwg_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DwgWriter::write_to_vec(doc).expect("write synthetic DWG")
}

fn convert_one(entity: &EntityType) -> (SemanticGeometry, Completeness) {
    let acad = acadrust::CadDocument::new();
    let req = request(Vec::new());
    let mut builder =
        ImporterBuilder::new(&req, &acad, ReadStats::default(), compute_identity(&[]));
    let common = entity.common().clone();
    builder.convert(entity, &common)
}

// ---------------------------------------------------------------------------
// Damaged AcDb:Handles (0.7.0 reports `handles-damaged` and counts it recovered)
// ---------------------------------------------------------------------------

#[test]
fn damaged_handles_dwg_is_corrupt_not_an_empty_success() {
    let mut doc = acadrust::CadDocument::new();
    // AC1015 (R2000) is the linear section format whose file header has six
    // 9-byte section locator records starting at 0x19; locator 2 is
    // AcDb:Handles: number (u8), seeker (i32 LE), size (i32 LE).
    doc.version = acadrust::DxfVersion::AC1015;
    let mut line = acadrust::entities::Line::new();
    line.start = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    line.end = acadrust::types::Vector3::new(4.0, 0.0, 0.0);
    doc.add_entity(EntityType::Line(line)).expect("add line");
    let mut bytes = dwg_bytes(&doc);
    let mut zeroed = false;
    for index in 0..6 {
        let at = 0x19 + index * 9;
        assert!(at + 9 <= bytes.len(), "AC1015 header is truncated");
        let number = bytes[at];
        let seeker =
            i32::from_le_bytes([bytes[at + 1], bytes[at + 2], bytes[at + 3], bytes[at + 4]]);
        let size = i32::from_le_bytes([bytes[at + 5], bytes[at + 6], bytes[at + 7], bytes[at + 8]]);
        if number == 2 {
            assert!(seeker >= 0 && size > 0);
            let start = seeker as usize;
            let length = size as usize;
            assert!(
                start + length <= bytes.len(),
                "the handles section lies outside the file"
            );
            bytes[start..start + length].fill(0);
            zeroed = true;
            break;
        }
    }
    assert!(zeroed, "the AC1015 header has an AcDb:Handles locator");

    let result = AcadrustImporter::default().import(&request(bytes), &|| false);
    match result {
        Err(CadError::CorruptData(message)) => assert!(
            message.contains("handles-damaged"),
            "CorruptData names the upstream diagnostic: {message}"
        ),
        _ => panic!("a DWG whose AcDb:Handles map was zeroed must not import as an empty success"),
    }
}

#[test]
fn recovered_read_diagnostics_are_named_in_the_report() {
    let mut stats = ReadStats::default();
    stats.recovered_errors = 1;
    stats.diagnostics.push(acadrust::ReadDiagnostic::new(
        "handles-damaged",
        acadrust::ReadStage::Handles,
        "The object map is damaged; 0 objects are left in it",
    ));
    let diagnostics = crate::recovered_read_diagnostics(&stats);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "import.read_handles_damaged");
    assert!(diagnostics[0].message.contains("handles-damaged"));
    assert!(diagnostics[0].message.contains("handles"));

    // A recovered count without a structured diagnostic still becomes a named
    // report row rather than disappearing.
    let mut generic = ReadStats::default();
    generic.recovered_errors = 2;
    let diagnostics = crate::recovered_read_diagnostics(&generic);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, "import.read_recovered");
}

// ---------------------------------------------------------------------------
// DXF POINT angle units + named partial for the unmodelled display rotation
// ---------------------------------------------------------------------------

#[test]
fn dxf_point_angle_is_degrees_and_a_turned_point_is_named_partial() {
    let mut doc = acadrust::CadDocument::new();
    let mut point = acadrust::entities::Point::at(acadrust::types::Vector3::new(3.0, 4.0, 0.0));
    point.x_axis_angle = std::f64::consts::FRAC_PI_4;
    doc.add_entity(EntityType::Point(point)).expect("add point");
    let bytes = dxf_bytes(&doc);

    let parsed = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
        .expect("DXF reader")
        .read()
        .expect("the POINT DXF parses");
    let read_angle = parsed
        .entities()
        .find_map(|entity| match entity {
            EntityType::Point(point) => Some(point.x_axis_angle),
            _ => None,
        })
        .expect("the POINT is readable");
    assert!(
        (read_angle - std::f64::consts::FRAC_PI_4).abs() < 1e-12,
        "DXF group 50 is degrees while the in-memory angle stays radians: {read_angle}"
    );

    let imported = import_bytes(bytes);
    let diagnostic = imported
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.point_partial")
        .unwrap_or_else(|| panic!("{:?}", imported.report.diagnostics));
    assert!(diagnostic.message.contains("x_axis_angle"));
    assert!(
        matches!(&imported.report.completeness, Completeness::Partial(_)),
        "{:?}",
        imported.report.completeness
    );
    let point = imported
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Point(point) => Some(*point),
            _ => None,
        })
        .expect("the POINT imports");
    assert!((point.x - 3.0).abs() < 1e-12 && (point.y - 4.0).abs() < 1e-12);
}

// ---------------------------------------------------------------------------
// DXF LIGHT angle units + explicit report that the light is not modelled
// ---------------------------------------------------------------------------

#[test]
fn dxf_light_angles_round_trip_in_degrees_and_the_light_is_reported() {
    let mut doc = acadrust::CadDocument::new();
    doc.classes
        .add_or_update(acadrust::classes::DxfClass::new("ACDBLIGHT", "AcDbLight"));
    let mut light = acadrust::entities::Light::new();
    light.name = "SPOT".into();
    light.light_type = 3;
    light.position = acadrust::types::Vector3::new(1.0, 2.0, 3.0);
    light.target = acadrust::types::Vector3::new(4.0, 5.0, 6.0);
    light.plot_glyph = false;
    light.hotspot_angle = 0.5;
    light.falloff_angle = 0.75;
    doc.add_entity(EntityType::Light(Box::new(light)))
        .expect("add light");
    let bytes = dxf_bytes(&doc);

    let parsed = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
        .expect("DXF reader")
        .read()
        .expect("the LIGHT DXF parses");
    let read = parsed
        .entities()
        .find_map(|entity| match entity {
            EntityType::Light(light) => Some(light.as_ref()),
            _ => None,
        })
        .expect("the LIGHT is readable");
    assert!(
        (read.hotspot_angle - 0.5).abs() < 1e-12,
        "DXF 50/51 are degrees and the in-memory cone angles stay radians: {}",
        read.hotspot_angle
    );
    assert!((read.falloff_angle - 0.75).abs() < 1e-12);

    let imported = import_bytes(bytes);
    let diagnostic = imported
        .report
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "import.light_unmodelled")
        .unwrap_or_else(|| panic!("{:?}", imported.report.diagnostics));
    assert!(diagnostic.message.contains("LIGHT"));
    assert!(
        matches!(&imported.report.completeness, Completeness::Partial(_)),
        "{:?}",
        imported.report.completeness
    );
}

// ---------------------------------------------------------------------------
// Wide heavy POLYLINE: a vertex of width 0 keeps its own width in DXF 40/41
// ---------------------------------------------------------------------------

#[test]
fn wide_polyline_vertex_zero_width_survives_dxf_and_is_reported_as_a_taper() {
    let mut doc = acadrust::CadDocument::new();
    let mut pl = acadrust::entities::Polyline2D::new();
    pl.start_width = 0.4;
    pl.end_width = 0.4;
    let mut first = acadrust::entities::Vertex2D::new(acadrust::types::Vector3::new(0.0, 0.0, 0.0));
    first.start_width = 0.0;
    first.end_width = 0.0;
    first.handle = doc.allocate_handle();
    let mut second =
        acadrust::entities::Vertex2D::new(acadrust::types::Vector3::new(4.0, 0.0, 0.0));
    second.start_width = 0.4;
    second.end_width = 0.4;
    second.handle = doc.allocate_handle();
    pl.vertices.push(first);
    pl.vertices.push(second);
    pl.seqend_handle = Some(doc.allocate_handle());
    doc.add_entity(EntityType::Polyline2D(pl))
        .expect("add heavy polyline");
    let bytes = dxf_bytes(&doc);

    let parsed = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
        .expect("DXF reader")
        .read()
        .expect("the POLYLINE DXF parses");
    let read_polyline = parsed
        .entities()
        .find_map(|entity| match entity {
            EntityType::Polyline2D(polyline) => Some(polyline),
            _ => None,
        })
        .expect("the heavy POLYLINE is readable");
    assert_eq!(read_polyline.vertices.len(), 2);
    assert_eq!(read_polyline.vertices[0].start_width, 0.0);
    assert_eq!(read_polyline.vertices[0].end_width, 0.0);
    assert!((read_polyline.vertices[1].start_width - 0.4).abs() < 1e-12);
    assert!((read_polyline.vertices[1].end_width - 0.4).abs() < 1e-12);

    let (geometry, completeness) = convert_one(&EntityType::Polyline2D(read_polyline.clone()));
    match geometry {
        SemanticGeometry::Polyline { width, .. } => assert_eq!(
            width, 0.0,
            "the tapered polyline has no uniform width; no average is invented"
        ),
        other => panic!("expected a polyline, got {other:?}"),
    }
    match completeness {
        Completeness::Partial(reasons) => assert!(
            reasons.iter().any(|reason| reason.contains("taper")),
            "the per-vertex width override is named: {reasons:?}"
        ),
        other => panic!("a per-vertex width override must be Partial, got {other:?}"),
    }

    let imported = import_bytes(bytes);
    let imported_width = imported
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Polyline { width, .. } => Some(*width),
            _ => None,
        })
        .expect("the polyline imports");
    assert_eq!(imported_width, 0.0);
}

// ---------------------------------------------------------------------------
// Non-justified ATTDEF/ATTRIB keep their elevation instead of a zero point 11
// ---------------------------------------------------------------------------

fn attribute_elevation_doc(z: f64) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    let block_handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new("TAGGED");
    record.handle = block_handle;
    doc.block_records.add(record).expect("add block record");
    doc.layers
        .add_or_replace(acadrust::tables::Layer::new("ATTRIBS"));

    let mut definition = acadrust::entities::AttributeDefinition::new(
        "PART".into(),
        "Part number?".into(),
        "PN-0001".into(),
    );
    definition.common.owner_handle = block_handle;
    definition.common.layer = "ATTRIBS".into();
    definition.horizontal_alignment = acadrust::entities::HorizontalAlignment::Left;
    definition.vertical_alignment = acadrust::entities::VerticalAlignment::Baseline;
    definition.insertion_point = acadrust::types::Vector3::new(1.5, 2.5, z);
    definition.alignment_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    definition.height = 2.5;
    definition.text_style = "Standard".into();
    doc.add_entity(EntityType::AttributeDefinition(definition))
        .expect("add ATTDEF");

    let mut insert =
        acadrust::entities::Insert::new("TAGGED", acadrust::types::Vector3::new(10.0, 20.0, 0.0));
    let mut value = acadrust::entities::AttributeEntity::new("PART".into(), "PN-0001".into());
    value.common.layer = "ATTRIBS".into();
    value.horizontal_alignment = acadrust::entities::HorizontalAlignment::Left;
    value.vertical_alignment = acadrust::entities::VerticalAlignment::Baseline;
    value.insertion_point = acadrust::types::Vector3::new(11.5, 22.5, z);
    value.alignment_point = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    value.height = 2.5;
    value.text_style = "Standard".into();
    insert.attributes.push(value);
    doc.add_entity(EntityType::Insert(insert))
        .expect("add INSERT");
    doc
}

#[test]
fn non_justified_attribute_elevation_survives_dxf_without_a_zero_point_11() {
    let doc = attribute_elevation_doc(5.0);
    let bytes = dxf_bytes(&doc);

    let parsed = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
        .expect("DXF reader")
        .read()
        .expect("the attribute DXF parses");
    let read_definition = parsed
        .entities()
        .find_map(|entity| match entity {
            EntityType::AttributeDefinition(definition) => Some(definition),
            _ => None,
        })
        .expect("the ATTDEF is readable");
    assert!(
        (read_definition.insertion_point.z - 5.0).abs() < 1e-12,
        "the elevation stays in group 10/30"
    );
    assert!(
        read_definition.alignment_point.z.abs() < 1e-12,
        "the writer emits no point 11 for a non-justified attribute"
    );

    let imported = import_bytes(bytes);
    let block = imported
        .database
        .block_by_name("TAGGED")
        .expect("the block definition imports");
    let definition = imported
        .database
        .block_entities(block.id)
        .into_iter()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::AttributeDefinition(definition) => Some(definition.as_ref()),
            _ => None,
        })
        .expect("the block owns an ATTDEF");
    assert!(
        (definition.text.position.z - 5.0).abs() < 1e-12,
        "ATTDEF elevation kept: {:?}",
        definition.text.position
    );
    let attributes = imported
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Insert { attributes, .. } if !attributes.is_empty() => {
                Some(attributes.clone())
            }
            _ => None,
        })
        .expect("the INSERT carries its ATTRIB values");
    assert!(
        (attributes[0].text.position.z - 5.0).abs() < 1e-12,
        "ATTRIB elevation kept: {:?}",
        attributes[0].text.position
    );
}

// ---------------------------------------------------------------------------
// Duplicate LTYPE names stay independent rows
// ---------------------------------------------------------------------------

#[test]
fn duplicate_linetype_names_stay_independent_rows_from_dwg() {
    let mut doc = acadrust::CadDocument::new();
    let mut first = acadrust::LineType::new("DASHED_DUP");
    first.handle = doc.allocate_handle();
    first.description = "first row".into();
    first.add_element(acadrust::tables::LineTypeElement::dash(0.5));
    first.add_element(acadrust::tables::LineTypeElement::space(0.25));
    first.pattern_length = 0.75;
    doc.line_types.add_allow_duplicate(first);

    let mut second = acadrust::LineType::new("DASHED_DUP");
    second.handle = doc.allocate_handle();
    second.description = "second row".into();
    second.add_element(acadrust::tables::LineTypeElement::dash(1.5));
    second.add_element(acadrust::tables::LineTypeElement::space(0.5));
    second.pattern_length = 2.0;
    doc.line_types.add_allow_duplicate(second);

    let imported = import_bytes(dwg_bytes(&doc));
    let rows: Vec<_> = imported
        .database
        .linetypes()
        .filter(|row| row.name.eq_ignore_ascii_case("DASHED_DUP"))
        .collect();
    assert_eq!(rows.len(), 2, "both LTYPE rows import: {rows:?}");
    assert_ne!(rows[0].id, rows[1].id);
    let patterns: Vec<Vec<f64>> = rows
        .iter()
        .map(|row| row.pattern.elements.clone())
        .collect();
    assert!(
        patterns.contains(&vec![0.5, -0.25]),
        "first row pattern kept: {patterns:?}"
    );
    assert!(
        patterns.contains(&vec![1.5, -0.5]),
        "second row pattern kept: {patterns:?}"
    );
}

// ---------------------------------------------------------------------------
// DXF TABLESTYLE row without a fill colour reads back Color::None
// ---------------------------------------------------------------------------

#[test]
fn dxf_tablestyle_without_fill_colour_reads_back_none_and_imports_no_fill() {
    let mut doc = acadrust::CadDocument::new();
    // The default document already owns the linked Standard table style; edit
    // that row set so the TABLESTYLE object is written and read through the
    // normal object dictionary chain.
    let style = doc
        .objects
        .values_mut()
        .find_map(|object| match object {
            acadrust::objects::ObjectType::TableStyle(style) if style.name == "Standard" => {
                Some(style)
            }
            _ => None,
        })
        .expect("the default Standard table style");
    style.title_suppressed = true;
    style.header_suppressed = true;
    for row in [
        &mut style.data_row_style,
        &mut style.title_row_style,
        &mut style.header_row_style,
    ] {
        row.fill_enabled = true;
        row.fill_color = acadrust::Color::None;
    }
    let bytes = dxf_bytes(&doc);

    let mut parsed = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes))
        .expect("DXF reader")
        .read()
        .expect("the TABLESTYLE DXF parses");
    let (read_style_handle, read_style) = parsed
        .objects
        .values()
        .find_map(|object| match object {
            acadrust::objects::ObjectType::TableStyle(style) if style.name == "Standard" => {
                Some((style.handle, style.as_ref()))
            }
            _ => None,
        })
        .expect("the TABLESTYLE object is readable");
    assert_eq!(
        read_style.data_row_style.fill_color,
        acadrust::Color::None,
        "63 = 257 is no fill, not red"
    );
    assert!(read_style.data_row_style.fill_enabled);
    assert_eq!(read_style.title_row_style.fill_color, acadrust::Color::None);
    assert_eq!(
        read_style.header_row_style.fill_color,
        acadrust::Color::None
    );

    let mut table = acadrust::entities::Table::new(acadrust::types::Vector3::ZERO, 1, 1);
    table.set_column_width(0, 4.0);
    table.set_row_height(0, 3.0);
    table.table_style_handle = Some(read_style_handle);
    parsed
        .add_entity(EntityType::Table(Box::new(table)))
        .expect("add table");
    let req = request(Vec::new());
    let builder = ImporterBuilder::new(&req, &parsed, ReadStats::default(), compute_identity(&[]));
    let imported = builder.run().expect("the in-memory table imports");
    let table = imported
        .database
        .entities()
        .find_map(|entity| match &entity.geometry {
            SemanticGeometry::Table(table) => Some(table.as_ref()),
            _ => None,
        })
        .expect("the table geometry imports");
    assert_eq!(
        table.cell(0, 0).expect("the cell exists").fill_color,
        None,
        "Color::None must not become a fill colour"
    );
}

// ---------------------------------------------------------------------------
// Named view: UCS work plane plus the named/base UCS references
// ---------------------------------------------------------------------------

#[test]
fn named_view_ucs_work_plane_and_references_survive_dxf_import() {
    let mut doc = acadrust::CadDocument::new();
    let named_ucs = doc.allocate_handle();
    let base_ucs = doc.allocate_handle();
    let mut view = acadrust::tables::View::new("PLAN_UCS");
    view.handle = doc.allocate_handle();
    view.height = 12.0;
    view.width = 16.0;
    view.direction = acadrust::types::Vector3::new(0.0, 0.0, 1.0);
    view.target = acadrust::types::Vector3::new(1.0, 2.0, 3.0);
    view.ucs_associated = true;
    view.ucs_origin = acadrust::types::Vector3::new(1.5, -2.5, 0.25);
    view.ucs_x_axis = acadrust::types::Vector3::new(0.0, 1.0, 0.0);
    view.ucs_y_axis = acadrust::types::Vector3::new(-1.0, 0.0, 0.0);
    view.named_ucs_handle = named_ucs;
    view.base_ucs_handle = base_ucs;
    doc.views.add_or_replace(view);
    let bytes = dxf_bytes(&doc);

    let parsed = acadrust::DxfReader::from_reader(std::io::Cursor::new(bytes.clone()))
        .expect("DXF reader")
        .read()
        .expect("the VIEW DXF parses");
    let source = parsed.views.get("PLAN_UCS").expect("the VIEW row");
    assert_eq!(
        source.named_ucs_handle, named_ucs,
        "group 345 is the named UCS reference"
    );
    assert_eq!(
        source.base_ucs_handle, base_ucs,
        "group 346 is the base UCS reference"
    );

    let imported = import_bytes(bytes);
    let saved = imported
        .database
        .named_views()
        .resolve("plan_ucs")
        .expect("the named view imports");
    assert!((saved.work_plane.origin.x - 1.5).abs() < 1e-12);
    assert!((saved.work_plane.origin.y + 2.5).abs() < 1e-12);
    assert!((saved.work_plane.origin.z - 0.25).abs() < 1e-12);
    assert!((saved.work_plane.u.y - 1.0).abs() < 1e-12);
    assert!((saved.work_plane.v.x + 1.0).abs() < 1e-12);
}

// ---------------------------------------------------------------------------
// XREF block group 70 overlay / group 71 unloaded flags survive DXF read
// ---------------------------------------------------------------------------

fn add_xref_block(
    doc: &mut acadrust::CadDocument,
    name: &str,
    path: &str,
    overlay: bool,
    unloaded: bool,
) {
    let handle = doc.allocate_handle();
    let mut record = acadrust::tables::BlockRecord::new(name);
    record.handle = handle;
    record.block_entity_handle = doc.allocate_handle();
    record.block_end_handle = doc.allocate_handle();
    record.flags.is_xref = true;
    record.flags.is_xref_overlay = overlay;
    record.flags.is_xref_unloaded = unloaded;
    record.xref_path = path.to_string();
    doc.block_records
        .add(record)
        .expect("add xref block record");
}

fn xref_host_doc(name: &str, path: &str, overlay: bool, unloaded: bool) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();
    add_xref_block(&mut doc, name, path, overlay, unloaded);
    let insert = acadrust::entities::Insert::new(name, acadrust::types::Vector3::ZERO);
    doc.add_entity(EntityType::Insert(insert))
        .expect("add xref insert");
    doc
}

#[test]
fn xref_overlay_and_unloaded_flags_survive_dxf_groups_70_71() {
    let overlay_doc = xref_host_doc("OVERLAY_REF", "overlay.dxf", true, false);
    let drawing = import_bytes(dxf_bytes(&overlay_doc));
    let reference = drawing
        .database
        .external_reference("OVERLAY_REF")
        .expect("the overlay attachment is recorded");
    assert!(
        reference.overlay,
        "DXF BLOCK group 70 bit 8 marks the overlay"
    );
    assert_eq!(
        reference.status,
        ExternalReferenceStatus::BrowserUnavailable,
        "an xref with no loader is an explicit unavailable status"
    );
    assert!(
        drawing
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.xref_unavailable"),
        "{:?}",
        drawing.report.diagnostics
    );

    let unloaded_doc = xref_host_doc("UNLOADED_REF", "unloaded.dxf", true, true);
    let drawing = import_bytes(dxf_bytes(&unloaded_doc));
    let reference = drawing
        .database
        .external_reference("UNLOADED_REF")
        .expect("the unloaded attachment is recorded");
    assert!(
        reference.overlay,
        "the overlay bit beside the unloaded flag is kept"
    );
    assert_eq!(reference.status, ExternalReferenceStatus::Unloaded);
    assert!(
        drawing
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.xref_unloaded"),
        "{:?}",
        drawing.report.diagnostics
    );
}
