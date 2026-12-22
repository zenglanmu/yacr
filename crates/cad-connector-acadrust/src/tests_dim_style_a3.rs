//! DXF/DWG round-trip of the stored-only DimStyle Batch A3 fields (minor 75):
//! Annotative (`AcadAnnotative` XDATA), extension-line linetypes
//! (`DIMLTEX1`/`DIMLTEX2` groups 346/347) and the sub-unit pairs (no DIMSTYLE
//! DXF group code: a declared DXF drop with a Note). The ordinary
//! exporter/importer is exercised; a synthetic source also pins the import
//! diagnostics for dangling handles and invalid sub-unit values.

use super::*;
use crate::tests_multileader_fixtures::{export_db, import_bytes, read_dxf};
use cad_db::{DimStyle as DbDimStyle, DrawingDatabase, LineType, LinetypePattern};
use cad_domain::{
    DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints, LinetypeId, Point3,
};
use std::sync::Arc;

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn db_with(style: DbDimStyle, linetypes: &[&str]) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(cad_db::Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    for (index, name) in linetypes.iter().enumerate() {
        builder
            .insert_linetype(LineType {
                id: LinetypeId(index as u128 + 1),
                name: (*name).into(),
                pattern: LinetypePattern::from_elements([0.5, -0.25]),
                complex: false,
            })
            .unwrap();
    }
    builder.insert_dim_style(style).unwrap();
    builder.finish().unwrap()
}

fn batch_a3_style() -> DbDimStyle {
    let mut style = DbDimStyle::standard_metric(DimStyleId(1));
    style.name = "BatchA3".into();
    style.annotative = true;
    style.ext_line1_linetype = "DASHED".into();
    style.ext_line2_linetype = "ByLayer".into();
    style.sub_units_factor = 10.0;
    style.sub_unit_suffix = "cm".into();
    style.alt_sub_units_factor = 25.4;
    style.alt_sub_unit_suffix = "in".into();
    style
}

fn import_with_report(bytes: &[u8]) -> ImportedDrawing {
    let request = ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.to_vec().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("import")
}

#[test]
fn annotative_and_extension_linetypes_round_trip_through_dxf() {
    let database = db_with(batch_a3_style(), &["DASHED"]);
    let (bytes, _report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let dashed = parsed.line_types.get("DASHED").expect("DASHED LTYPE");
    let by_layer = parsed.line_types.get("ByLayer").expect("ByLayer LTYPE");
    assert!(!dashed.handle.is_null());
    assert!(!by_layer.handle.is_null());
    let record = parsed
        .dim_styles
        .get("BatchA3")
        .expect("the unreferenced style is written to the DIMSTYLE table");
    assert!(
        record.annotative,
        "annotative lives in AcadAnnotative XDATA"
    );
    assert_eq!(
        record.dimltex1_handle, dashed.handle,
        "group 346 points at the DASHED LTYPE handle"
    );
    assert_eq!(
        record.dimltex2_handle, by_layer.handle,
        "group 347 points at the ByLayer LTYPE handle"
    );

    let reimported = import_bytes(&bytes);
    let row = reimported.dim_style_by_name("BatchA3").expect("BatchA3");
    assert!(row.annotative);
    assert_eq!(row.ext_line1_linetype, "DASHED");
    assert_eq!(row.ext_line2_linetype, "ByLayer");
}

#[test]
fn non_default_subunits_are_reported_as_a_declared_dxf_drop() {
    let database = db_with(batch_a3_style(), &["DASHED"]);
    let (bytes, report) = export_db(&database);
    assert!(
        report.notes.iter().any(|note| {
            note.code == "export.dimstyle_subunits_not_written"
                && note.message.contains("BatchA3")
                && note.message.contains("DIMTMZF")
        }),
        "the DXF sub-unit drop must be declared, not silent: {:?}",
        report.notes
    );
    // The DXF record cannot carry the four sub-unit values, so a DXF re-import
    // lands on the pinned defaults; the .ymodel row is the round-trip carrier.
    let parsed = read_dxf(&bytes);
    let record = parsed.dim_styles.get("BatchA3").expect("BatchA3 record");
    assert!(approx(record.dimmzf, 100.0));
    assert_eq!(record.dimmzs, "");
    assert!(approx(record.dimaltmzf, 100.0));
    assert_eq!(record.dimaltmzs, "");
    let reimported = import_bytes(&bytes);
    let row = reimported.dim_style_by_name("BatchA3").expect("BatchA3");
    assert!(approx(row.sub_units_factor, 100.0));
    assert_eq!(row.sub_unit_suffix, "");
    assert!(approx(row.alt_sub_units_factor, 100.0));
    assert_eq!(row.alt_sub_unit_suffix, "");
    // The fields DXF can carry still round-trip.
    assert!(row.annotative);
    assert_eq!(row.ext_line1_linetype, "DASHED");
}

#[test]
fn an_unresolved_extension_linetype_name_is_reported_and_left_unset() {
    let mut style = batch_a3_style();
    style.name = "MissingLtype".into();
    style.ext_line1_linetype = "NOPE".into();
    style.ext_line2_linetype = "ByLayer".into();
    let database = db_with(style, &[]);
    let (bytes, report) = export_db(&database);
    assert!(
        report.notes.iter().any(|note| {
            note.code == "export.dimstyle_linetype_unresolved"
                && note.message.contains("MissingLtype")
                && note.message.contains("NOPE")
        }),
        "an unresolvable linetype name must be reported: {:?}",
        report.notes
    );
    let parsed = read_dxf(&bytes);
    let record = parsed
        .dim_styles
        .get("MissingLtype")
        .expect("MissingLtype record");
    assert!(
        record.dimltex1_handle.is_null(),
        "the unresolved handle is left unset instead of dangling"
    );
    let reimported = import_bytes(&bytes);
    let row = reimported
        .dim_style_by_name("MissingLtype")
        .expect("MissingLtype");
    assert_eq!(row.ext_line1_linetype, "ByBlock");
    assert_eq!(row.ext_line2_linetype, "ByLayer");
}

#[test]
fn a_dimension_entity_keeps_its_style_batch_a3_fields_on_export() {
    let style = batch_a3_style();
    let values = style.resolved("Standard".into(), StyleId(0), None);
    let definition = DimensionDefinition {
        kind: DimensionKind::Aligned,
        points: DimensionPoints::Linear {
            first: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            second: Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
            dimension_line: Point3 {
                x: 5.0,
                y: -5.0,
                z: 0.0,
            },
        },
        text_middle: Point3 {
            x: 5.0,
            y: -5.0,
            z: 0.0,
        },
        text_rotation: 0.0,
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    };
    let dimension = DimensionGeometry::synthesized(definition, "BatchA3".to_string(), values, None)
        .expect("synthesized dimension");
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_style(cad_db::Style {
            id: StyleId(0),
            name: "Standard".into(),
            resource_keys: Vec::new(),
        })
        .unwrap();
    builder
        .insert_linetype(LineType {
            id: LinetypeId(1),
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.5, -0.25]),
            complex: false,
        })
        .unwrap();
    builder.insert_dim_style(style).unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbDimension".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Dimension(Box::new(dimension)),
            draw_order: 0,
        })
        .unwrap();
    let database = builder.finish().unwrap();
    let (bytes, report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let dashed = parsed.line_types.get("DASHED").expect("DASHED LTYPE");
    let by_layer = parsed.line_types.get("ByLayer").expect("ByLayer LTYPE");
    let record = parsed
        .dim_styles
        .get("BatchA3")
        .expect("the referenced style record is written");
    // The entity pass replaces the record from the snapshot for display-driving
    // values, but the stored-only Batch A3 values must come from the table row.
    assert!(
        record.annotative,
        "the entity pass must keep the table row's annotative flag"
    );
    assert_eq!(
        record.dimltex1_handle, dashed.handle,
        "the entity pass must keep the table row's DIMLTEX1 handle"
    );
    assert_eq!(
        record.dimltex2_handle, by_layer.handle,
        "the entity pass must keep the table row's DIMLTEX2 handle"
    );
    assert!(
        report
            .notes
            .iter()
            .any(|note| note.code == "export.dimstyle_subunits_not_written"),
        "the DXF sub-unit drop is still declared for the referenced style"
    );
}

#[test]
fn a_source_dxf_with_a_dangling_extension_linetype_handle_stores_byblock_and_reports() {
    use acadrust::tables::DimStyle as DxfDimStyle;
    use acadrust::{DxfWriter, Handle};

    let mut doc = acadrust::CadDocument::new();
    let mut style = DxfDimStyle::standard();
    style.name = "Dangling".into();
    style.dimltex1_handle = Handle::new(0xDEAD);
    doc.dim_styles.add_or_replace(style);
    let bytes = DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write synthetic DXF");

    let imported = import_with_report(&bytes);
    let row = imported
        .database
        .dim_style_by_name("Dangling")
        .expect("the source style is imported");
    assert_eq!(row.ext_line1_linetype, "ByBlock");
    assert_eq!(row.ext_line2_linetype, "ByBlock");
    assert!(
        imported
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.dimstyle_unknown_linetype_handle"),
        "the dangling handle must be reported: {:?}",
        imported.report.diagnostics
    );
}

#[test]
fn a_source_dwg_with_invalid_subunit_values_stores_defaults_and_reports() {
    use acadrust::tables::DimStyle as DxfDimStyle;
    use acadrust::DwgWriter;

    let mut doc = acadrust::CadDocument::new();
    let mut style = DxfDimStyle::standard();
    style.name = "BadSubunits".into();
    style.dimmzf = 0.0; // invalid: strictly positive
    style.dimmzs = "x".repeat(300); // invalid: over 255 characters
    style.dimaltmzf = 25.4; // valid: kept
    style.dimaltmzs = "a\tb".into(); // invalid: control character
    doc.dim_styles.add_or_replace(style);
    let bytes = DwgWriter::write_to_vec(&doc).expect("write synthetic DWG");

    let imported = import_with_report(&bytes);
    let row = imported
        .database
        .dim_style_by_name("BadSubunits")
        .expect("the source style is imported");
    assert!(approx(row.sub_units_factor, 100.0));
    assert_eq!(row.sub_unit_suffix, "");
    assert!(approx(row.alt_sub_units_factor, 25.4));
    assert_eq!(row.alt_sub_unit_suffix, "");
    for code in [
        "import.dimstyle_invalid_sub_units_factor",
        "import.dimstyle_invalid_sub_unit_suffix",
        "import.dimstyle_invalid_alt_sub_unit_suffix",
    ] {
        assert!(
            imported
                .report
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == code),
            "expected import diagnostic {code}: {:?}",
            imported.report.diagnostics
        );
    }
}
