//! The stored Layer Settings in the DXF/DWG connector:
//!
//! * `VISRETAIN` maps one-to-one to acadrust's `retain_xref_visibility`
//!   (`$VISRETAIN`), so a `false` source imports as `visretain = false`, a
//!   `false` export writes the header field, and the default `true` keeps the
//!   writer default without a diagnostic;
//! * `LAYEREVAL`, `LAYERNOTIFY` and `XREFOVERRIDE` have no acadrust header
//!   field: each non-default value is reported in one
//!   `export.layer_settings.not_written` Note and is neither written nor read.

use super::*;
use crate::tests_multileader_fixtures::{export_db, import_bytes, read_dxf};
use acadrust::{CadDocument, DxfVersion, DxfWriter};
use cad_db::{DocumentFileSettings, DrawingDatabase, DrawingDatabaseBuilder, Layer};
use cad_domain::{DatabaseId, LayerId};

fn layer_db(settings: DocumentFileSettings) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.set_file_settings(settings).unwrap();
    builder.finish().unwrap()
}

fn raw_dxf(retain: bool) -> Vec<u8> {
    let mut doc = CadDocument::with_version(DxfVersion::AC1032);
    doc.header.retain_xref_visibility = retain;
    DxfWriter::new(&doc).write_to_vec().expect("DXF write")
}

#[test]
fn visretain_false_round_trips_through_dxf_and_defaults_keep_the_writer_default() {
    let database = layer_db(DocumentFileSettings {
        visretain: false,
        ..DocumentFileSettings::default()
    });
    let (bytes, report) = export_db(&database);
    assert!(
        !report
            .notes
            .iter()
            .any(|note| note.code == "export.layer_settings.not_written"),
        "VISRETAIN is mapped, so a default LAYEREVAL/LAYERNOTIFY/XREFOVERRIDE reports nothing"
    );
    let parsed = read_dxf(&bytes);
    assert!(!parsed.header.retain_xref_visibility);
    let imported = import_bytes(&bytes);
    assert!(!imported.file_settings().visretain);
    assert_eq!(imported.file_settings().layereval, 0);
    assert_eq!(imported.file_settings().layernotify, 0);
    assert!(!imported.file_settings().xrefoverride);

    // Default VISRETAIN = true writes no diagnostic and keeps the writer default.
    let default_db = layer_db(DocumentFileSettings::default());
    let (bytes, report) = export_db(&default_db);
    assert!(!report
        .notes
        .iter()
        .any(|note| note.code == "export.layer_settings.not_written"));
    assert!(read_dxf(&bytes).header.retain_xref_visibility);
    assert!(import_bytes(&bytes).file_settings().visretain);
}

#[test]
fn dxf_reader_imports_visretain_false_and_true_from_raw_header_field() {
    let imported_false = import_bytes(&raw_dxf(false));
    assert!(!imported_false.file_settings().visretain);
    let imported_true = import_bytes(&raw_dxf(true));
    assert!(imported_true.file_settings().visretain);
}

#[test]
fn non_default_unwritten_layer_settings_produce_one_named_note() {
    let database = layer_db(DocumentFileSettings {
        layereval: 2,
        layernotify: 4,
        visretain: false,
        xrefoverride: true,
        ..DocumentFileSettings::default()
    });
    let (bytes, report) = export_db(&database);
    let notes: Vec<_> = report
        .notes
        .iter()
        .filter(|note| note.code == "export.layer_settings.not_written")
        .collect();
    assert_eq!(
        notes.len(),
        1,
        "one note lists every non-default unwritten key"
    );
    assert_eq!(notes[0].outcome, crate::export::ExportOutcome::Note);
    assert!(
        notes[0]
            .message
            .starts_with("LAYEREVAL, LAYERNOTIFY, XREFOVERRIDE not written"),
        "{}",
        notes[0].message
    );
    // Default values report nothing; one non-default key names only itself.
    let default_report = export_db(&layer_db(DocumentFileSettings::default())).1;
    assert!(!default_report
        .notes
        .iter()
        .any(|note| note.code == "export.layer_settings.not_written"));
    let one = export_db(&layer_db(DocumentFileSettings {
        layereval: 1,
        ..DocumentFileSettings::default()
    }))
    .1;
    let one_note = one
        .notes
        .iter()
        .find(|note| note.code == "export.layer_settings.not_written")
        .expect("LAYEREVAL=1 is non-default");
    assert!(
        one_note.message.starts_with("LAYEREVAL not written"),
        "{}",
        one_note.message
    );
    assert!(!one_note.message.contains("LAYERNOTIFY"));
    assert!(!one_note.message.contains("XREFOVERRIDE"));
    // The unwritten values are not read back from the DXF; only VISRETAIN maps.
    let imported = import_bytes(&bytes);
    assert_eq!(imported.file_settings().layereval, 0);
    assert_eq!(imported.file_settings().layernotify, 0);
    assert!(!imported.file_settings().xrefoverride);
    assert!(!imported.file_settings().visretain);
}
