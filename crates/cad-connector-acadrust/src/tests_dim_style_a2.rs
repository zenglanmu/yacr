//! DXF/DWG round-trip of the stored-only DimStyle Batch A2 fields (minor 73):
//! Alternate Units and Tolerances. The ordinary exporter/importer is exercised
//! (no second writer/reader); a source DXF/DWG also pins the declared
//! normalisation diagnostics for out-of-range and unmodelled values.

use super::*;
use crate::tests_multileader_fixtures::{export_db, import_bytes, read_dxf};
use cad_db::{DimStyle as DbDimStyle, DrawingDatabase};
use cad_domain::{DimensionDefinition, DimensionGeometry, DimensionKind, DimensionPoints, Point3};
use std::sync::Arc;

fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

fn db_with_style(style: DbDimStyle) -> DrawingDatabase {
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
    builder.insert_dim_style(style).unwrap();
    builder.finish().unwrap()
}

fn batch_a2_style() -> DbDimStyle {
    let mut style = DbDimStyle::standard_metric(DimStyleId(1));
    style.name = "BatchA2".into();
    style.display_alternate_units = true;
    style.alt_unit_format = 3;
    style.alt_decimals = 4;
    style.alt_multiplier = 25.4;
    style.alt_round = 0.25;
    style.alt_post = "[]".into();
    style.alt_zero_suppression = 12;
    style.tolerance_generate = true;
    style.tolerance_limits = false;
    style.tolerance_decimals = 4;
    style.tolerance_upper = 0.2;
    style.tolerance_lower = 0.1;
    style.tolerance_vertical = 2;
    style.tolerance_zero_suppression = 15;
    style.alt_tolerance_decimals = 4;
    style.alt_tolerance_zero_suppression = 8;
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
fn an_unreferenced_batch_a2_style_round_trips_through_dxf() {
    let database = db_with_style(batch_a2_style());
    let (bytes, _report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let exported = parsed
        .dim_styles
        .get("BatchA2")
        .expect("the unreferenced style is written to the DIMSTYLE table");
    assert!(exported.dimalt);
    assert_eq!(exported.dimaltu, 3);
    assert_eq!(exported.dimaltd, 4);
    assert!(approx(exported.dimaltf, 25.4));
    assert!(approx(exported.dimaltrnd, 0.25));
    assert_eq!(exported.dimapost, "[]");
    assert_eq!(exported.dimaltz, 12);
    assert!(exported.dimtol);
    assert!(!exported.dimlim);
    assert_eq!(exported.dimtdec, 4);
    assert!(approx(exported.dimtp, 0.2));
    assert!(approx(exported.dimtm, 0.1));
    assert_eq!(exported.dimtolj, 2);
    assert_eq!(exported.dimtzin, 15);
    assert_eq!(exported.dimalttd, 4);
    assert_eq!(exported.dimalttz, 8);

    let reimported = import_bytes(&bytes);
    let row = reimported.dim_style_by_name("BatchA2").expect("BatchA2");
    assert!(row.display_alternate_units);
    assert_eq!(row.alt_unit_format, 3);
    assert_eq!(row.alt_decimals, 4);
    assert!(approx(row.alt_multiplier, 25.4));
    assert!(approx(row.alt_round, 0.25));
    assert_eq!(row.alt_post, "[]");
    assert_eq!(row.alt_zero_suppression, 12);
    assert!(row.tolerance_generate);
    assert!(!row.tolerance_limits);
    assert_eq!(row.tolerance_decimals, 4);
    assert!(approx(row.tolerance_upper, 0.2));
    assert!(approx(row.tolerance_lower, 0.1));
    assert_eq!(row.tolerance_vertical, 2);
    assert_eq!(row.tolerance_zero_suppression, 15);
    assert_eq!(row.alt_tolerance_decimals, 4);
    assert_eq!(row.alt_tolerance_zero_suppression, 8);
}

#[test]
fn the_exported_record_keeps_the_stored_defaults_when_the_row_is_default() {
    let database = db_with_style(DbDimStyle::standard_metric(DimStyleId(1)));
    let (bytes, _report) = export_db(&database);
    let reimported = import_bytes(&bytes);
    let row = reimported
        .dim_style_by_name("Standard")
        .expect("the pinned Standard row");
    assert!(!row.display_alternate_units);
    assert_eq!(row.alt_unit_format, 2);
    assert_eq!(row.alt_decimals, 3);
    assert!(approx(row.alt_multiplier, 0.0394));
    assert!(approx(row.alt_round, 0.0));
    assert_eq!(row.alt_post, "");
    assert_eq!(row.alt_zero_suppression, 0);
    assert!(!row.tolerance_generate);
    assert!(!row.tolerance_limits);
    assert_eq!(row.tolerance_decimals, 2);
    assert!(approx(row.tolerance_upper, 0.0));
    assert!(approx(row.tolerance_lower, 0.0));
    assert_eq!(row.tolerance_vertical, 1);
    assert_eq!(row.tolerance_zero_suppression, 8);
    assert_eq!(row.alt_tolerance_decimals, 3);
    assert_eq!(row.alt_tolerance_zero_suppression, 0);
}

#[test]
fn a_referenced_dimension_record_carries_the_table_rows_stored_only_values() {
    let style = batch_a2_style();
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
    let dimension = DimensionGeometry::synthesized(definition, "BatchA2".to_string(), values, None)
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
    let (bytes, _report) = export_db(&database);
    let parsed = read_dxf(&bytes);
    let record = parsed
        .dim_styles
        .get("BatchA2")
        .expect("the referenced style record is written");
    // The entity pass replaces the record from the snapshot for display-driving
    // values (including DIMTOLJ/DIMFRAC since `.ymodel` minor 126), while the
    // remaining stored Batch A2 values must come from the table row.
    assert!(record.dimalt);
    assert_eq!(record.dimaltu, 3);
    assert_eq!(record.dimaltd, 4);
    assert!(approx(record.dimaltf, 25.4));
    assert_eq!(record.dimapost, "[]");
    assert!(record.dimtol);
    assert_eq!(record.dimtdec, 4);
    assert!(approx(record.dimtp, 0.2));
    assert!(approx(record.dimtm, 0.1));
    assert_eq!(record.dimtolj, 2);
    assert_eq!(record.dimtzin, 15);
    assert_eq!(record.dimalttd, 4);
    assert_eq!(record.dimalttz, 8);
}

#[test]
fn a_source_dxf_imports_the_sixteen_fields_and_reports_out_of_range_values() {
    use acadrust::tables::DimStyle as DxfDimStyle;
    use acadrust::DxfWriter;

    let mut doc = acadrust::CadDocument::new();
    let mut style = DxfDimStyle::standard();
    style.name = "Source".into();
    style.dimalt = true;
    style.dimaltu = 9; // invalid: 1..=8
    style.dimaltd = 9; // invalid: 0..=8
    style.dimaltf = -1.0; // invalid: strictly positive
    style.dimaltrnd = -0.5; // invalid: non-negative
    style.dimapost = "mm".into();
    style.dimaltz = 16; // invalid: 0..=15
    style.dimtol = true;
    style.dimlim = true; // both set: reported, not rewritten
    style.dimtdec = 9; // invalid: 0..=8
    style.dimtp = 0.2;
    style.dimtm = -0.1; // finite negative is accepted
    style.dimtolj = 3; // invalid: 0..=2
    style.dimtzin = 16; // invalid: 0..=15
    style.dimalttd = 9; // invalid: 0..=8
    style.dimalttz = 16; // invalid: 0..=15
    doc.dim_styles.add_or_replace(style);
    let bytes = DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write synthetic DXF");

    let imported = import_with_report(&bytes);
    let row = imported
        .database
        .dim_style_by_name("Source")
        .expect("the source style is imported");
    assert!(row.display_alternate_units);
    assert_eq!(row.alt_unit_format, 2, "DIMALTU 9 -> 2");
    assert_eq!(row.alt_decimals, 3, "DIMALTD 9 -> 3");
    assert!(approx(row.alt_multiplier, 0.0394), "DIMALTF -1 -> 0.0394");
    assert!(approx(row.alt_round, 0.0), "DIMALTRND -0.5 -> 0");
    assert_eq!(row.alt_post, "mm");
    assert_eq!(row.alt_zero_suppression, 0, "DIMALTZ 16 -> 0");
    assert!(row.tolerance_generate);
    assert!(row.tolerance_limits, "both flags are kept and reported");
    assert_eq!(row.tolerance_decimals, 2, "DIMTDEC 9 -> 2");
    assert!(approx(row.tolerance_upper, 0.2));
    assert!(approx(row.tolerance_lower, -0.1));
    assert_eq!(row.tolerance_vertical, 1, "DIMTOLJ 3 -> 1");
    assert_eq!(row.tolerance_zero_suppression, 8, "DIMTZIN 16 -> 8");
    assert_eq!(row.alt_tolerance_decimals, 3, "DIMALTTD 9 -> 3");
    assert_eq!(row.alt_tolerance_zero_suppression, 0, "DIMALTTZ 16 -> 0");

    for code in [
        "import.dimstyle_invalid_alt_unit_format",
        "import.dimstyle_invalid_alt_decimals",
        "import.dimstyle_invalid_alt_multiplier",
        "import.dimstyle_invalid_alt_round",
        "import.dimstyle_invalid_alt_zero_suppression",
        "import.dimstyle_invalid_tolerance_decimals",
        "import.dimstyle_invalid_tolerance_vertical",
        "import.dimstyle_invalid_tolerance_zero_suppression",
        "import.dimstyle_invalid_alt_tolerance_decimals",
        "import.dimstyle_invalid_alt_tolerance_zero_suppression",
        "import.dimstyle_tolerance_tol_and_lim_both_set",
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

#[test]
fn a_source_dwg_imports_the_sixteen_fields_and_maps_the_subunits() {
    use acadrust::tables::DimStyle as DxfDimStyle;
    use acadrust::DwgWriter;

    let mut doc = acadrust::CadDocument::new();
    let mut style = DxfDimStyle::standard();
    style.name = "DwgSource".into();
    style.dimalt = true;
    style.dimaltu = 3;
    style.dimaltd = 4;
    style.dimaltf = 25.4;
    style.dimaltrnd = 0.5;
    style.dimapost = "[]".into();
    style.dimaltz = 5;
    style.dimtol = true;
    style.dimlim = false;
    style.dimtdec = 3;
    style.dimtp = 0.2;
    style.dimtm = 0.05;
    style.dimtolj = 2;
    style.dimtzin = 4;
    style.dimalttd = 5;
    style.dimalttz = 6;
    style.dimmzf = 50.0;
    style.dimaltmzs = "cm".into();
    doc.dim_styles.add_or_replace(style);
    let bytes = DwgWriter::write_to_vec(&doc).expect("write synthetic DWG");

    let imported = import_with_report(&bytes);
    let row = imported
        .database
        .dim_style_by_name("DwgSource")
        .expect("the DWG source style is imported");
    assert!(row.display_alternate_units);
    assert_eq!(row.alt_unit_format, 3);
    assert_eq!(row.alt_decimals, 4);
    assert!(approx(row.alt_multiplier, 25.4));
    assert!(approx(row.alt_round, 0.5));
    assert_eq!(row.alt_post, "[]");
    assert_eq!(row.alt_zero_suppression, 5);
    assert!(row.tolerance_generate);
    assert!(!row.tolerance_limits);
    assert_eq!(row.tolerance_decimals, 3);
    assert!(approx(row.tolerance_upper, 0.2));
    assert!(approx(row.tolerance_lower, 0.05));
    assert_eq!(row.tolerance_vertical, 2);
    assert_eq!(row.tolerance_zero_suppression, 4);
    assert_eq!(row.alt_tolerance_decimals, 5);
    assert_eq!(row.alt_tolerance_zero_suppression, 6);
    // Batch A3 (minor 75) now stores the sub-unit values instead of reporting
    // them as unmodelled.
    assert!(approx(row.sub_units_factor, 50.0));
    assert_eq!(row.sub_unit_suffix, "");
    assert!(approx(row.alt_sub_units_factor, 100.0));
    assert_eq!(row.alt_sub_unit_suffix, "cm");
    for code in [
        "import.dimstyle_subunits_not_modelled",
        "import.dimstyle_alt_subunits_not_modelled",
    ] {
        assert!(
            !imported
                .report
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == code),
            "the old unmodelled diagnostic {code} must be gone: {:?}",
            imported.report.diagnostics
        );
    }
}
