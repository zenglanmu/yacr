//! DXF/DWG header variable import/export round trips for the variables this
//! build already models (document/session state + real consumers):
//!
//! | header | stored as | consumer |
//! |---|---|---|
//! | `$CECOLOR` | `DocumentFileSettings.current_color` (ACI) | create-funnel colour |
//! | `$CELTYPE` | `current_linetype` (LTYPE row token) | create-funnel linetype |
//! | `$CELWEIGHT` | `current_lineweight` (canonical token) | create-funnel lineweight |
//! | `$TEXTSTYLE` | `current_text_style` (STYLE row token) | text create funnel |
//! | `$TEXTSIZE` | `text_size` | text height default / `SYSVDLG TEXTSIZE` |
//! | `$INSBASE` | `insertion_base` | `BASE` / `SETVAR INSBASE` |
//! | `$LIMMIN` / `$LIMMAX` | `limits_min` / `limits_max` | `LIMITS` / `SETVAR LIMMIN|LIMMAX` |
//! | `$LTSCALE` | `linetype_scale` (existing path) | dashes / `LTSCALE` |
//! | `$INSUNITS` | `UnitContext` (existing path) | unit display |
//!
//! Every round trip here is writer + **our own** reader agreement, not a vendor
//! compatibility claim. DWG uses the upstream experimental `DwgWriter` the
//! same way the other connector DWG tests do.

use super::*;

use std::sync::Arc;

use crate::export::{
    export as export_document, AcisVersion, DxfTarget, ExportFormat, ExportLimits, ExportReport,
    ExportRequest, ExportSpace,
};
use crate::tests_multileader_fixtures::{import_bytes, read_dxf};
use cad_db::{DocumentFileSettings, DrawingDatabase, DrawingDatabaseBuilder, Layer};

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

fn import_report(bytes: &[u8]) -> ImportedDrawing {
    AcadrustImporter::new()
        .import(&request(bytes.to_vec()), &|| false)
        .expect("fixture imports")
}

/// A source drawing declaring one non-default value for every header variable
/// in the round-trip set. `NOTES` has no text entity using it, so the export
/// must still write its STYLE row for `$TEXTSTYLE` to resolve.
fn source_document() -> acadrust::CadDocument {
    let mut doc = acadrust::CadDocument::new();

    let mut dashed = acadrust::tables::LineType::new("DASHED");
    dashed.handle = doc.allocate_handle();
    dashed.add_element(acadrust::tables::LineTypeElement::dash(0.5));
    dashed.add_element(acadrust::tables::LineTypeElement::space(0.25));
    dashed.pattern_length = 0.75;
    doc.line_types.add_or_replace(dashed);

    let mut notes = acadrust::tables::TextStyle::new("NOTES");
    notes.handle = doc.allocate_handle();
    notes.font_file = "txt.shx".to_string();
    doc.text_styles.add_or_replace(notes);

    doc.header.current_entity_color = acadrust::Color::Index(2);
    doc.header.current_linetype_name = "DASHED".to_string();
    doc.header.current_line_weight = 25;
    doc.header.current_text_style_name = "NOTES".to_string();
    doc.header.text_height = 4.5;
    doc.header.model_space_insertion_base = acadrust::types::Vector3::new(1.5, -2.5, 3.5);
    doc.header.model_space_limits_min = acadrust::types::Vector2::new(-5.0, -2.5);
    doc.header.model_space_limits_max = acadrust::types::Vector2::new(100.0, 50.0);
    doc.header.linetype_scale = 2.0;
    doc.header.insertion_units = 4;

    let mut line = acadrust::entities::Line::new();
    line.start = acadrust::types::Vector3::new(0.0, 0.0, 0.0);
    line.end = acadrust::types::Vector3::new(10.0, 0.0, 0.0);
    doc.add_entity(EntityType::Line(line)).expect("add line");
    doc
}

/// A writer-produced DXF declaring `header`.
fn dxf_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::io::dxf::DxfWriter::new(doc)
        .write_to_vec()
        .expect("write DXF")
}

/// A writer-produced DWG declaring `header`.
fn dwg_bytes(doc: &acadrust::CadDocument) -> Vec<u8> {
    acadrust::DwgWriter::write_to_vec(doc).expect("write DWG")
}

fn export_dxf(db: &DrawingDatabase, units: Option<UnitContext>) -> (Vec<u8>, ExportReport) {
    export_document(&ExportRequest {
        database: db,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::DxfText,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::default(),
        limits: ExportLimits::default(),
        units,
    })
    .expect("DXF export runs")
}

fn export_dwg(db: &DrawingDatabase, units: Option<UnitContext>) -> (Vec<u8>, ExportReport) {
    export_document(&ExportRequest {
        database: db,
        document_id: DocumentId(1),
        space: ExportSpace::Model,
        format: ExportFormat::Dwg,
        acis_version: AcisVersion::default(),
        dxf_target: DxfTarget::R2018,
        limits: ExportLimits::default(),
        units,
    })
    .expect("DWG export runs")
}

fn dxf_pairs(bytes: &[u8]) -> Vec<(i32, String)> {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text.lines().map(str::trim);
    let mut pairs = Vec::new();
    while let (Some(code), Some(value)) = (lines.next(), lines.next()) {
        if let Ok(code) = code.parse::<i32>() {
            pairs.push((code, value.to_string()));
        }
    }
    pairs
}

fn header_variable_pairs(bytes: &[u8], name: &str) -> Vec<(i32, String)> {
    let pairs = dxf_pairs(bytes);
    let Some(start) = pairs
        .iter()
        .position(|(code, value)| *code == 9 && value == name)
    else {
        panic!("no {name} header variable in the export");
    };
    pairs[start + 1..]
        .iter()
        .take_while(|(code, _)| *code != 9 && *code != 0)
        .cloned()
        .collect()
}

fn assert_non_default_settings(settings: &DocumentFileSettings) {
    assert_eq!(settings.current_color, 2, "$CECOLOR ACI 2");
    assert_eq!(settings.current_linetype, "DASHED", "$CELTYPE row name");
    assert_eq!(
        settings.current_lineweight, "0.25",
        "$CELWEIGHT 25 → 0.25 mm"
    );
    assert_eq!(settings.current_text_style, "NOTES", "$TEXTSTYLE row name");
    assert_eq!(settings.text_size, 4.5, "$TEXTSIZE");
    // Fields outside this round-trip stay at their documented defaults.
    assert!(!settings.grid && !settings.snap && !settings.ortho);
    assert_eq!(settings.current_transparency, "ByLayer");
    assert!(settings.visretain);
}

fn assert_non_default_database(db: &DrawingDatabase) {
    assert_non_default_settings(db.file_settings());
    assert_eq!(
        db.insertion_base(),
        Some(Point3 {
            x: 1.5,
            y: -2.5,
            z: 3.5
        }),
        "$INSBASE"
    );
    assert_eq!(db.limits_min(), Some([-5.0, -2.5]), "$LIMMIN");
    assert_eq!(db.limits_max(), Some([100.0, 50.0]), "$LIMMAX");
    assert_eq!(db.linetype_scale(), 2.0, "$LTSCALE");
}

fn assert_codes(pairs: &[(i32, String)], expected: &[(i32, &str)]) {
    let expected: Vec<(i32, String)> = expected
        .iter()
        .map(|(code, value)| (*code, (*value).to_string()))
        .collect();
    assert_eq!(pairs, expected.as_slice());
}

#[test]
fn header_variables_round_trip_through_dxf_import_and_export() {
    let source = source_document();
    let imported = import_report(&dxf_bytes(&source));
    assert_non_default_database(&imported.database);
    assert_eq!(imported.units.source, Unit::Millimeter, "$INSUNITS 4");
    assert!(
        !imported
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code.starts_with("import.cecolor")
                || diagnostic.code.starts_with("import.celtype")
                || diagnostic.code.starts_with("import.celweight")
                || diagnostic.code.starts_with("import.textstyle")
                || diagnostic.code.starts_with("import.textsize")
                || diagnostic.code.starts_with("import.insbase")
                || diagnostic.code.starts_with("import.limm")),
        "representable header values import without a loss diagnostic: {:?}",
        imported.report.diagnostics
    );

    let (bytes, report) = export_dxf(&imported.database, Some(imported.units.clone()));
    assert_eq!(
        header_variable_pairs(&bytes, "$CECOLOR"),
        vec![(62, "2".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$CELTYPE"),
        vec![(6, "DASHED".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$CELWEIGHT"),
        vec![(370, "25".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$TEXTSTYLE"),
        vec![(7, "NOTES".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$TEXTSIZE"),
        vec![(40, "4.5".to_string())]
    );
    assert_codes(
        &header_variable_pairs(&bytes, "$LIMMIN"),
        &[(10, "-5.0"), (20, "-2.5")],
    );
    assert_codes(
        &header_variable_pairs(&bytes, "$LIMMAX"),
        &[(10, "100.0"), (20, "50.0")],
    );
    assert_codes(
        &header_variable_pairs(&bytes, "$INSBASE"),
        &[(10, "1.5"), (20, "-2.5"), (30, "3.5")],
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$LTSCALE"),
        vec![(40, "2.0".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$INSUNITS"),
        vec![(70, "4".to_string())]
    );
    assert!(
        !report.notes.iter().any(|note| {
            note.code.starts_with("export.note.cecolor")
                || note.code == "export.note.celtype"
                || note.code == "export.note.celweight"
                || note.code == "export.note.textstyle"
                || note.code == "export.note.textsize"
                || note.code == "export.note.limits_half_stored"
        }),
        "representable values need no loss note: {:?}",
        report
            .notes
            .iter()
            .map(|note| &note.code)
            .collect::<Vec<_>>()
    );

    // Export → import is equivalent: the re-imported database carries the same
    // header state and the current text style resolves (its STYLE row exists).
    let reopened = read_dxf(&bytes);
    assert_eq!(reopened.header.current_text_style_name, "NOTES");
    let reimported = import_bytes(&bytes);
    assert_non_default_database(&reimported);
    assert_eq!(reimported.linetype_scale(), 2.0);
}

#[test]
fn header_variables_round_trip_through_dwg_import_and_export() {
    let source = source_document();
    let imported = import_report(&dwg_bytes(&source));
    assert_non_default_database(&imported.database);
    assert_eq!(imported.units.source, Unit::Millimeter, "$INSUNITS 4");

    let (bytes, report) = export_dwg(&imported.database, Some(imported.units.clone()));
    assert!(
        !report.notes.iter().any(|note| {
            note.code.starts_with("export.note.cecolor")
                || note.code == "export.note.celtype"
                || note.code == "export.note.celweight"
                || note.code == "export.note.textstyle"
                || note.code == "export.note.textsize"
        }),
        "representable values need no loss note in DWG: {:?}",
        report
            .notes
            .iter()
            .map(|note| &note.code)
            .collect::<Vec<_>>()
    );
    let reimported = import_report(&bytes);
    assert_non_default_database(&reimported.database);
    assert_eq!(reimported.units.source, Unit::Millimeter, "$INSUNITS 4");
}

#[test]
fn a_default_source_imports_as_defaults_and_default_export_is_unchanged() {
    let default_source = dwg_bytes(&acadrust::CadDocument::new());
    let imported = import_report(&default_source);
    assert_eq!(
        imported.database.file_settings(),
        &DocumentFileSettings::default(),
        "acadrust's materialised defaults map to the documented defaults (no import diagnostic)"
    );
    // acadrust materialises `$INSBASE` (0,0,0) and the limits (0,0)/(0,0), and
    // the importer stores exactly those materialised values.
    assert_eq!(
        imported.database.insertion_base(),
        Some(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0
        })
    );
    assert_eq!(imported.database.limits_min(), Some([0.0, 0.0]));
    assert_eq!(imported.database.limits_max(), Some([0.0, 0.0]));

    // A database that never had a file-settings block must produce exactly the
    // bytes of one whose explicit settings equal the defaults.
    let plain = header_db(None);
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .set_file_settings(DocumentFileSettings::default())
        .unwrap();
    let explicit = builder.finish().unwrap();
    let (plain_bytes, plain_report) = export_dxf(&plain, None);
    let (explicit_bytes, explicit_report) = export_dxf(&explicit, None);
    assert_eq!(
        plain_bytes, explicit_bytes,
        "default file settings leave the exported DXF bytes unchanged"
    );
    for report in [&plain_report, &explicit_report] {
        assert!(
            !report.notes.iter().any(|note| {
                note.code.starts_with("export.note.cecolor")
                    || note.code == "export.note.celtype"
                    || note.code == "export.note.celweight"
                    || note.code == "export.note.textstyle"
                    || note.code == "export.note.textsize"
                    || note.code == "export.note.limits_half_stored"
            }),
            "default values produce no loss note: {:?}",
            report
                .notes
                .iter()
                .map(|note| &note.code)
                .collect::<Vec<_>>()
        );
    }
    assert_eq!(
        header_variable_pairs(&plain_bytes, "$CECOLOR"),
        vec![(62, "256".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&plain_bytes, "$CELWEIGHT"),
        vec![(370, "-1".to_string())]
    );
    assert_eq!(
        header_variable_pairs(&plain_bytes, "$TEXTSIZE"),
        vec![(40, "2.5".to_string())]
    );
}

fn header_db(settings: Option<DocumentFileSettings>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    if let Some(settings) = settings {
        builder.set_file_settings(settings).unwrap();
    }
    builder.finish().unwrap()
}

#[test]
fn unsupported_import_values_are_reported_and_fall_back_to_defaults() {
    // DXF writes `$CELTYPE`/`$TEXTSTYLE` as names, so a source can name rows
    // the tables do not define. (A DWG stores only handles; the upstream
    // writer resolves an unknown name to the default style's handle, so the
    // unknown-name path is only reachable through DXF.)
    let mut doc = acadrust::CadDocument::new();
    doc.header.current_linetype_name = "MISSING_LT".to_string();
    doc.header.current_line_weight = 25;
    doc.header.current_text_style_name = "MISSING_STYLE".to_string();
    doc.header.text_height = -1.0;
    let imported = import_report(&dxf_bytes(&doc));

    let settings = imported.database.file_settings();
    assert_eq!(settings.current_color, 256, "CECOLOR falls back to ByLayer");
    assert_eq!(settings.current_linetype, "ByLayer");
    assert_eq!(
        settings.current_lineweight, "0.25",
        "a valid weight still imports"
    );
    assert_eq!(settings.current_text_style, "Standard");
    assert_eq!(settings.text_size, 2.5);
    for code in [
        "import.celtype_unknown",
        "import.textstyle_unknown",
        "import.textsize_invalid",
    ] {
        assert!(
            imported
                .report
                .diagnostics
                .iter()
                .any(|diagnostic| diagnostic.code == code),
            "{code} must name the unsupported source value: {:?}",
            imported.report.diagnostics
        );
    }
    assert!(
        !imported
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.celweight_unsupported"),
        "a valid lineweight code is not reported"
    );
}

#[test]
fn a_true_colour_dwg_header_color_has_no_aci_and_is_reported() {
    // A DWG `CMC` colour can carry true colour; the stored CECOLOR model only
    // holds an ACI (0 ByBlock, 1..=255, 256 ByLayer), so the value is reported
    // by name and the default ByLayer is kept instead of approximated.
    let mut doc = acadrust::CadDocument::new();
    doc.header.current_entity_color = acadrust::Color::Rgb { r: 1, g: 2, b: 3 };
    let imported = import_report(&dwg_bytes(&doc));
    assert_eq!(imported.database.file_settings().current_color, 256);
    assert!(
        imported
            .report
            .diagnostics
            .iter()
            .any(|diagnostic| diagnostic.code == "import.cecolor_unrepresentable"),
        "the true-colour header value must be named: {:?}",
        imported.report.diagnostics
    );
}

#[test]
fn unrepresentable_export_tokens_are_named_and_keep_the_writer_default() {
    let database = header_db(Some(DocumentFileSettings {
        current_linetype: "GHOST_LT".into(),
        current_lineweight: "0.03".into(),
        current_text_style: "GHOST_STYLE".into(),
        ..DocumentFileSettings::default()
    }));
    let (bytes, report) = export_dxf(&database, None);
    for code in [
        "export.note.celtype",
        "export.note.celweight",
        "export.note.textstyle",
    ] {
        assert!(
            report.notes.iter().any(|note| note.code == code),
            "{code} must name the stored token: {:?}",
            report
                .notes
                .iter()
                .map(|note| &note.code)
                .collect::<Vec<_>>()
        );
    }
    assert_eq!(
        header_variable_pairs(&bytes, "$CELTYPE"),
        vec![(6, "ByLayer".to_string())],
        "an unknown linetype leaves the writer default"
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$CELWEIGHT"),
        vec![(370, "-1".to_string())],
        "a weight outside the DXF table leaves the writer default"
    );
    assert_eq!(
        header_variable_pairs(&bytes, "$TEXTSTYLE"),
        vec![(7, "Standard".to_string())],
        "an unknown text style leaves the writer default"
    );
}
