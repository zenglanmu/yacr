//! DXF/DWG round-trip of the stored-only DimStyle Batch A1 fields (minor 71).
//!
//! The ordinary exporter/importer is exercised (no second writer/reader): the
//! table pass writes every stored row, and a source-produced DXF/DWG is read
//! back through the same importer. The source path also pins the declared
//! normalisation diagnostics for out-of-range or DWG-only (true colour) values.

use super::*;
use crate::tests_multileader_fixtures::{export_db, import_bytes, read_dxf};
use cad_db::{DimStyle as DbDimStyle, DrawingDatabase};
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

fn batch_a1_style() -> DbDimStyle {
    let mut style = DbDimStyle::standard_metric(DimStyleId(1));
    style.name = "BatchA1".into();
    style.fixed_length_ext = true;
    style.fixed_length_ext_length = 2.5;
    style.radius_jog_angle = 60.0;
    style.text_fill = 2;
    style.text_fill_color = 4;
    style.text_direction = true;
    style.suppress_outside_arrows = true;
    style.text_move = 1;
    style.place_text_manually = true;
    style.angular_unit_format = 2;
    style.angular_decimals = 3;
    style.angular_zero_suppression = 3;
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
fn an_unreferenced_batch_a1_style_round_trips_through_dxf() {
    let database = db_with_style(batch_a1_style());
    let (bytes, report) = export_db(&database);
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.dimstyle_text_fill_color_dropped"
                || note.code == "export.dimstyle_jog_angle_clamped"),
        "a valid custom fill and 60 degree jog angle need no loss note: {:?}",
        report.notes
    );
    let parsed = read_dxf(&bytes);
    let exported = parsed
        .dim_styles
        .get("BatchA1")
        .expect("the unreferenced style is written to the DIMSTYLE table");
    assert!(exported.dimfxlon);
    assert!(approx(exported.dimfxl, 2.5));
    assert!(approx(exported.dimjogang, 60.0_f64.to_radians()));
    assert_eq!(exported.dimtfill, 2);
    assert_eq!(exported.dimtfillclr, 4);
    assert!(exported.dimtxtdirection);
    assert!(exported.dimsoxd);
    assert_eq!(exported.dimtmove, 1);
    assert!(exported.dimupt);
    assert_eq!(exported.dimaunit, 2);
    assert_eq!(exported.dimadec, 3);
    assert_eq!(exported.dimazin, 3);

    let reimported = import_bytes(&bytes);
    let row = reimported.dim_style_by_name("BatchA1").expect("BatchA1");
    assert!(row.fixed_length_ext);
    assert!(approx(row.fixed_length_ext_length, 2.5));
    assert!(approx(row.radius_jog_angle, 60.0));
    assert_eq!(row.text_fill, 2);
    assert_eq!(row.text_fill_color, 4);
    assert!(row.text_direction);
    assert!(row.suppress_outside_arrows);
    assert_eq!(row.text_move, 1);
    assert!(row.place_text_manually);
    assert_eq!(row.angular_unit_format, 2);
    assert_eq!(row.angular_decimals, 3);
    assert_eq!(row.angular_zero_suppression, 3);
}

#[test]
fn the_exported_record_keeps_the_stored_defaults_when_the_row_is_default() {
    let database = db_with_style(DbDimStyle::standard_metric(DimStyleId(1)));
    let (bytes, _report) = export_db(&database);
    let reimported = import_bytes(&bytes);
    let row = reimported
        .dim_style_by_name("Standard")
        .expect("the pinned Standard row");
    assert!(!row.fixed_length_ext);
    assert!(approx(row.fixed_length_ext_length, 1.0));
    assert!(approx(row.radius_jog_angle, 45.0));
    assert_eq!(row.text_fill, 0);
    assert_eq!(row.text_fill_color, 0);
    assert!(!row.text_direction);
    assert!(!row.suppress_outside_arrows);
    assert_eq!(row.text_move, 0);
    assert!(!row.place_text_manually);
    assert_eq!(row.angular_unit_format, 0);
    assert_eq!(row.angular_decimals, 0);
    assert_eq!(row.angular_zero_suppression, 0);
}

#[test]
fn export_reports_the_fill_color_omission_and_the_jog_angle_clamp() {
    let mut style = DbDimStyle::standard_metric(DimStyleId(1));
    style.name = "Lossy".into();
    style.text_fill = 0;
    style.text_fill_color = 5; // no background mode: groups 69+70 are not written
    style.radius_jog_angle = 120.0; // out of range: the upstream writer clamps to 90
    let database = db_with_style(style);
    let (bytes, report) = export_db(&database);
    assert!(
        report.notes.iter().any(|note| {
            note.code == "export.dimstyle_text_fill_color_dropped"
                && note.message.contains("Lossy")
        }),
        "the dropped fill colour must be reported instead of lost silently: {:?}",
        report.notes
    );
    assert!(
        report.notes.iter().any(|note| {
            note.code == "export.dimstyle_jog_angle_clamped" && note.message.contains("Lossy")
        }),
        "the clamped jog angle must be reported: {:?}",
        report.notes
    );
    let parsed = read_dxf(&bytes);
    let exported = parsed.dim_styles.get("Lossy").expect("Lossy");
    assert_eq!(exported.dimtfill, 0);
    assert_eq!(exported.dimtfillclr, 0, "the color does not round-trip");
    assert!(approx(exported.dimjogang, 90.0_f64.to_radians()));
}

#[test]
fn a_source_dxf_imports_the_twelve_fields_and_reports_out_of_range_values() {
    use acadrust::tables::DimStyle as DxfDimStyle;
    use acadrust::DxfWriter;

    let mut doc = acadrust::CadDocument::new();
    let mut style = DxfDimStyle::standard();
    style.name = "Source".into();
    style.dimfxlon = true;
    style.dimfxl = 0.0; // invalid: DIMFXL must be strictly positive
    style.dimjogang = 1.0; // radians -> 57.2958 degrees, in range
    style.dimtfill = 2;
    style.dimtfillclr = 300; // invalid: ACI range is 0..=256
    style.dimtxtdirection = true;
    style.dimsoxd = true;
    style.dimtmove = 1;
    style.dimupt = true;
    style.dimaunit = 3;
    style.dimadec = 12; // invalid: -1 or 0..=8
    style.dimazin = 2;
    doc.dim_styles.add_or_replace(style);
    let bytes = DxfWriter::new(&doc)
        .write_to_vec()
        .expect("write synthetic DXF");

    let imported = import_with_report(&bytes);
    let row = imported
        .database
        .dim_style_by_name("Source")
        .expect("the source style is imported");
    assert!(row.fixed_length_ext);
    assert!(approx(row.fixed_length_ext_length, 1.0), "DIMFXL 0 -> 1.0");
    assert!(
        approx(row.radius_jog_angle, 1.0_f64.to_degrees()),
        "DIMJOGANG stored in degrees"
    );
    assert_eq!(row.text_fill, 2);
    assert_eq!(row.text_fill_color, 0, "DIMTFILLCLR 300 -> 0");
    assert!(row.text_direction);
    assert!(row.suppress_outside_arrows);
    assert_eq!(row.text_move, 1);
    assert!(row.place_text_manually);
    assert_eq!(row.angular_unit_format, 3);
    assert_eq!(row.angular_decimals, 0, "DIMADEC 12 -> 0");
    assert_eq!(row.angular_zero_suppression, 2);

    for code in [
        "import.dimstyle_invalid_fixed_length",
        "import.dimstyle_invalid_text_fill_color",
        "import.dimstyle_invalid_angular_decimals",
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
fn a_source_dwg_imports_the_twelve_fields_and_reports_the_true_color_override() {
    use acadrust::tables::DimStyle as DxfDimStyle;
    use acadrust::{Color, DwgWriter};

    let mut doc = acadrust::CadDocument::new();
    let mut style = DxfDimStyle::standard();
    style.name = "DwgSource".into();
    style.dimfxlon = true;
    style.dimfxl = 2.0;
    style.dimjogang = 1.0; // radians
    style.dimtfill = 2;
    style.dimtfillclr_true_color = Some(Color::from_rgb(10, 20, 30));
    style.dimtxtdirection = true;
    style.dimsoxd = true;
    style.dimtmove = 2;
    style.dimupt = true;
    style.dimaunit = 3;
    style.dimadec = 4;
    style.dimazin = 2;
    doc.dim_styles.add_or_replace(style);
    let bytes = DwgWriter::write_to_vec(&doc).expect("write synthetic DWG");

    let imported = import_with_report(&bytes);
    let row = imported
        .database
        .dim_style_by_name("DwgSource")
        .expect("the DWG source style is imported");
    assert!(row.fixed_length_ext);
    assert!(approx(row.fixed_length_ext_length, 2.0));
    assert!(approx(row.radius_jog_angle, 1.0_f64.to_degrees()));
    assert_eq!(row.text_fill, 2);
    assert!((0..=256).contains(&row.text_fill_color));
    assert!(row.text_direction);
    assert!(row.suppress_outside_arrows);
    assert_eq!(row.text_move, 2);
    assert!(row.place_text_manually);
    assert_eq!(row.angular_unit_format, 3);
    assert_eq!(row.angular_decimals, 4);
    assert_eq!(row.angular_zero_suppression, 2);
    assert!(
        imported
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.dimstyle_text_fill_true_color_dropped"),
        "the DWG-only true colour override must be reported: {:?}",
        imported.report.diagnostics
    );
}
