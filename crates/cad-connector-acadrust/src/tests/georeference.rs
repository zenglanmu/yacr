//! GEODATA georeference import/export contract tests.
//!
//! Every source document is synthetic and written by acadrust's own
//! DXF/DWG writers; there is no real geodetic sample and no external EPSG
//! database. The EPSG:5514 code/name/unit/axes below are caller-supplied values
//! carried in the definition (the test does not verify geodetic correctness).
//! Export → re-import agreement is internal consistency only, never a
//! third-party CAD compatibility claim.

use std::io::Cursor;

use cad_db::{DatabaseId, DrawingDatabaseBuilder};
use cad_domain::{GeoReference, GeoReferenceAxis, GeoReferenceKind, Unit, UnitContext};

use super::*;
use crate::export::{
    AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportReport, ExportRequest, ExportSpace,
};

fn krovak_document(definition: Option<&str>) -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::with_version(acadrust::types::DxfVersion::AC1032);
    doc.header.insertion_units = 6;
    let crs = acadrust::GeoCoordinateSystem::projected(
        5514,
        "S-JTSK / Krovak East North",
        "m",
        [acadrust::GeoAxis::East, acadrust::GeoAxis::North],
    );
    let mut geodata = acadrust::objects::GeoData::georeference(
        &crs,
        doc.header.insertion_units,
        acadrust::types::Vector3::new(-742_925.25, -1_043_020.5, 0.0),
        acadrust::types::Vector3::new(-742_900.0, -1_043_000.0, 0.0),
    );
    if let Some(definition) = definition {
        geodata.coordinate_system_definition = definition.to_string();
    }
    doc.set_model_space_geodata(geodata)
        .expect("model space block record");
    doc
}

fn dxf_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::io::dxf::DxfWriter::new(doc)
        .write_to_vec()
        .expect("write DXF")
}

fn dwg_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DwgWriter::write_to_vec(doc).expect("write DWG")
}

fn import(bytes: Vec<u8>) -> ImportedDrawing {
    AcadrustImporter::new()
        .import(&request(bytes), &|| false)
        .expect("fixture imports")
}

fn export_bytes(db: &cad_db::DrawingDatabase, format: ExportFormat) -> (Vec<u8>, ExportReport) {
    let request = ExportRequest {
        database: db,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format,
        limits: ExportLimits::default(),
        units: Some(UnitContext {
            source: Unit::Meter,
            display: Unit::Meter,
            display_per_source: Some(1.0),
            decimal_places: 2,
        }),
        acis_version: AcisVersion::V7_0,
        dxf_target: DxfTarget::R2018,
    };
    crate::export::export(&request).expect("export")
}

fn assert_sample(georeference: &GeoReference) {
    assert!(georeference.is_georeferenced);
    assert_eq!(georeference.kind, Some(GeoReferenceKind::Projected));
    assert_eq!(
        georeference.crs_name.as_deref(),
        Some("S-JTSK / Krovak East North")
    );
    assert_eq!(georeference.epsg, Some(5514));
    assert_eq!(georeference.unit.as_deref(), Some("m"));
    assert_eq!(
        georeference.axes,
        Some([GeoReferenceAxis::East, GeoReferenceAxis::North])
    );
    assert_eq!(georeference.design_point, [-742_925.25, -1_043_020.5, 0.0]);
    assert_eq!(
        georeference.reference_point,
        [-742_900.0, -1_043_000.0, 0.0]
    );
    assert_eq!(georeference.north_direction, [0.0, 1.0]);
    assert_eq!(georeference.up_direction, [0.0, 0.0, 1.0]);
    assert_eq!(georeference.horizontal_units, 6);
    assert_eq!(georeference.vertical_units, 6);
    assert_eq!(georeference.horizontal_unit_scale, 1.0);
    assert_eq!(georeference.vertical_unit_scale, 1.0);
    assert_eq!(georeference.scale_estimation_method, 1);
    assert_eq!(georeference.user_scale_factor, 1.0);
    assert!(!georeference.sea_level_correction);
    assert_eq!(georeference.sea_level_elevation, 0.0);
    assert_eq!(georeference.coordinate_projection_radius, 0.0);
    assert!(georeference
        .definition
        .contains("<ProjectedCoordinateSystem id=\"EPSG:5514\">"));
}

#[test]
fn synthetic_dxf_georeference_imports_as_the_expected_domain_values() {
    let drawing = import(dxf_bytes(&krovak_document(None)));
    let georeference = drawing
        .database
        .georeference()
        .expect("the GEODATA is imported");
    assert_sample(&georeference);
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("import.geodata.")),
        "a canonical short-form definition is fully understood: {:?}",
        drawing.report.diagnostics
    );
    assert_eq!(drawing.units.source, Unit::Meter);
}

#[test]
fn synthetic_dwg_georeference_imports_as_the_expected_domain_values() {
    let drawing = import(dwg_bytes(&krovak_document(None)));
    let georeference = drawing
        .database
        .georeference()
        .expect("the GEODATA is imported");
    assert_sample(&georeference);
    assert!(
        !drawing
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("import.geodata.")),
        "a canonical short-form definition is fully understood: {:?}",
        drawing.report.diagnostics
    );
}

#[test]
fn a_georeference_survives_dxf_export_and_reimport() {
    let source = import(dxf_bytes(&krovak_document(None)))
        .database
        .georeference()
        .expect("source georeference");
    let db = import(dxf_bytes(&krovak_document(None))).database;
    let (bytes, report) = export_bytes(&db, ExportFormat::DxfText);
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code.contains("georeference")),
        "no georeference loss is reported: {:?}",
        report.entries
    );
    let reimported = import(bytes);
    assert_eq!(reimported.database.georeference(), Some(source));
}

#[test]
fn a_georeference_survives_dwg_export_and_reimport() {
    let source = import(dwg_bytes(&krovak_document(None)))
        .database
        .georeference()
        .expect("source georeference");
    let db = import(dwg_bytes(&krovak_document(None))).database;
    let (bytes, report) = export_bytes(&db, ExportFormat::Dwg);
    assert!(
        !report
            .entries
            .iter()
            .any(|entry| entry.code.contains("georeference")),
        "no georeference loss is reported: {:?}",
        report.entries
    );
    let reimported = import(bytes);
    assert_eq!(reimported.database.georeference(), Some(source));
}

#[test]
fn an_incomplete_definition_is_partial_and_is_not_written_as_a_half_geodata() {
    let broken = "<Dictionary><Name>Broken CRS</Name></Dictionary>";
    let drawing = import(dxf_bytes(&krovak_document(Some(broken))));
    let codes: Vec<&str> = drawing
        .report
        .diagnostics
        .iter()
        .map(|diagnostic| diagnostic.code.as_str())
        .collect();
    assert!(codes.contains(&"import.geodata.kind"), "{codes:?}");
    assert!(codes.contains(&"import.geodata.unit"), "{codes:?}");
    assert!(codes.contains(&"import.geodata.axes"), "{codes:?}");
    assert!(
        matches!(&drawing.report.completeness, Completeness::Partial(_)),
        "unparsed fields make the import partial: {:?}",
        drawing.report.completeness
    );
    let georeference = drawing
        .database
        .georeference()
        .expect("what was parsed is stored");
    assert!(georeference.is_georeferenced);
    assert_eq!(georeference.crs_name.as_deref(), Some("Broken CRS"));
    assert_eq!(georeference.kind, None);
    assert_eq!(georeference.unit, None);
    assert_eq!(georeference.axes, None);
    assert_eq!(georeference.epsg, None);

    let (bytes, report) = export_bytes(&drawing.database, ExportFormat::DxfText);
    let dropped: Vec<&str> = report
        .entries
        .iter()
        .filter(|entry| entry.code == "export.georeference.not_expressible")
        .map(|entry| entry.code.as_str())
        .collect();
    assert_eq!(
        dropped.len(),
        1,
        "the incomplete georeference is reported by name"
    );
    let message = &report
        .entries
        .iter()
        .find(|entry| entry.code == "export.georeference.not_expressible")
        .expect("entry")
        .message;
    for field in ["kind", "epsg", "unit", "axes"] {
        assert!(
            message.contains(field),
            "missing field {field} is named: {message}"
        );
    }
    let doc = acadrust::io::dxf::DxfReader::from_reader(Cursor::new(bytes))
        .expect("DXF reader")
        .read()
        .expect("read exported DXF");
    assert!(
        doc.model_space_geodata().is_none(),
        "no partial GEODATA is written"
    );
}

#[test]
fn a_stored_wkt_is_written_to_the_domain_record_but_not_to_the_r2013_output() {
    let mut db_builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    let mut source = GeoReference {
        is_georeferenced: true,
        kind: Some(GeoReferenceKind::Geographic),
        crs_name: Some("WGS 84".into()),
        epsg: Some(4326),
        unit: Some("degree".into()),
        axes: Some([GeoReferenceAxis::North, GeoReferenceAxis::East]),
        wkt: Some("GEOGCS[\"WGS 84\"]".into()),
        definition: String::new(),
        design_point: [0.0, 0.0, 0.0],
        reference_point: [14.42, 50.08, 0.0],
        north_direction: [0.0, 1.0],
        up_direction: [0.0, 0.0, 1.0],
        horizontal_unit_scale: 1.0,
        vertical_unit_scale: 1.0,
        horizontal_units: 0,
        vertical_units: 0,
        scale_estimation_method: 1,
        user_scale_factor: 1.0,
        sea_level_correction: false,
        sea_level_elevation: 0.0,
        coordinate_projection_radius: 0.0,
    };
    db_builder
        .set_georeference(Some(source.clone()))
        .expect("set georeference");
    let db = db_builder.finish().expect("database");
    let (bytes, report) = export_bytes(&db, ExportFormat::DxfText);
    assert!(
        report
            .entries
            .iter()
            .any(|entry| entry.code == "export.georeference.wkt_not_written"),
        "the WKT loss is reported by name: {:?}",
        report.entries
    );
    let reimported = import(bytes);
    let stored = reimported
        .database
        .georeference()
        .expect("the GEODATA still re-imports");
    assert_eq!(stored.kind, source.kind);
    assert_eq!(stored.crs_name, source.crs_name);
    assert_eq!(stored.epsg, source.epsg);
    assert_eq!(stored.unit, source.unit);
    assert_eq!(stored.axes, source.axes);
    assert_eq!(stored.reference_point, source.reference_point);
    // The definition was empty in the domain record, so the exporter wrote the
    // canonical short form acadrust builds from the structured CRS fields.
    assert!(stored
        .definition
        .contains("<GeographicCoordinateSystem id=\"EPSG:4326\">"));
    assert_eq!(
        stored.wkt, None,
        "the upstream R2013+ writer carries no WKT"
    );
    source.wkt = None;
    source.definition = stored.definition.clone();
    assert_eq!(stored, source);
}
