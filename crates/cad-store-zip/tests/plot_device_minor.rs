//! The read-only plot device/style tier (`.ymodel` minor 66).
//!
//! A plot-settings row carrying a non-default `device_name` or
//! `plot_style_sheet` is stamped 66 and reads back verbatim; an ordinary page
//! setup keeps the plain minor and omits both keys, and a pre-66 archive still
//! opens (while a pre-66 archive that carries the fields is refused).

#![allow(unused_imports, unused_macros)]

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentSnapshot, DocumentStore, DrawingDatabase, DrawingDatabaseBuilder, Layout,
    MemorySink, MemorySource, PlotMargins, PlotPaperUnits, PlotProvenance, PlotRotation,
    PlotSettingsRecord, PlotType, TableKind,
};
use cad_domain::{DatabaseId, DocumentIdentity, LayoutId, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn database(device: Option<&str>, style: Option<&str>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Layout1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    builder
        .set_plot_settings(PlotSettingsRecord {
            layout: LayoutId(1),
            paper_size_name: "ISO_A4".into(),
            paper_width: 210.0,
            paper_height: 297.0,
            margins: PlotMargins::default(),
            rotation: PlotRotation::None,
            scale_numerator: 1.0,
            scale_denominator: 1.0,
            plot_type: PlotType::Layout,
            paper_units: PlotPaperUnits::Millimeters,
            device_name: device.map(str::to_string),
            plot_style_sheet: style.map(str::to_string),
            provenance: PlotProvenance::Imported,
        })
        .unwrap();
    builder.finish().unwrap()
}

fn snapshot(device: Option<&str>, style: Option<&str>) -> DocumentSnapshot {
    let db = database(device, style);
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .unwrap()
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write");
    sink.committed_bytes().expect("committed").to_vec()
}

fn read_bytes(bytes: &[u8]) -> cad_db::LoadedDocument {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new().read(&mut source).expect("read")
}

fn minor_of(bytes: &[u8]) -> u64 {
    let mut archive = ZipArchive::new(Cursor::new(bytes.to_vec())).expect("zip");
    let mut file = archive.by_name(MANIFEST_ENTRY).expect("manifest");
    let mut body = Vec::new();
    file.read_to_end(&mut body).expect("manifest body");
    let manifest: Value = serde_json::from_slice(&body).expect("manifest json");
    manifest["format"]["minor"].as_u64().expect("minor")
}

fn with_minor(bytes: &[u8], minor: u64) -> Vec<u8> {
    with_manifest(bytes, |manifest| {
        manifest["format"]["read"] = Value::from(2);
        manifest["format"]["minor"] = Value::from(minor);
    })
}

fn reopened_plot(snapshot: &DocumentSnapshot) -> PlotSettingsRecord {
    let reopened = DrawingDatabase::from_snapshot(snapshot).expect("reopen");
    reopened
        .plot_settings(LayoutId(1))
        .cloned()
        .expect("plot row")
}

#[test]
fn a_device_and_style_name_is_written_at_minor_sixty_six_and_reads_back() {
    let bytes = write_bytes(&snapshot(Some("DWG To PDF.pc3"), Some("monochrome.ctb")));
    assert_eq!(minor_of(&bytes), 66, "the plot device/style tier");
    assert_eq!(
        minor_of(&bytes),
        u64::from(cad_domain::ymodel::FORMAT_MINOR)
    );
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_plot_device_style());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::PlotSettings)
        .expect("plot-settings row");
    assert_eq!(rows[0]["device_name"], "DWG To PDF.pc3");
    assert_eq!(rows[0]["plot_style_sheet"], "monochrome.ctb");
    let plot = reopened_plot(&loaded.snapshot);
    assert_eq!(plot.device_name.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(plot.plot_style_sheet.as_deref(), Some("monochrome.ctb"));
}

#[test]
fn a_style_only_plot_name_also_takes_minor_sixty_six() {
    let bytes = write_bytes(&snapshot(None, Some("acad.ctb")));
    assert_eq!(minor_of(&bytes), 66);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_plot_device_style());
    let rows = loaded.snapshot.tables.get(TableKind::PlotSettings).unwrap();
    assert!(rows[0].get("device_name").is_none());
    let plot = reopened_plot(&loaded.snapshot);
    assert_eq!(plot.device_name, None);
    assert_eq!(plot.plot_style_sheet.as_deref(), Some("acad.ctb"));
}

#[test]
fn a_default_plot_row_keeps_the_plain_minor_and_omits_both_keys() {
    let bytes = write_bytes(&snapshot(None, None));
    assert_eq!(minor_of(&bytes), 4, "an ordinary document is plain");
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_plot_device_style());
    let rows = loaded.snapshot.tables.get(TableKind::PlotSettings).unwrap();
    assert!(rows[0].get("device_name").is_none());
    assert!(rows[0].get("plot_style_sheet").is_none());
    let plot = reopened_plot(&loaded.snapshot);
    assert_eq!(plot.device_name, None);
    assert_eq!(plot.plot_style_sheet, None);
}

#[test]
fn a_minor_sixty_five_archive_still_opens_without_the_plot_names() {
    let bytes = with_minor(&write_bytes(&snapshot(None, None)), 65);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_plot_device_style());
    let plot = reopened_plot(&loaded.snapshot);
    assert_eq!(plot.device_name, None);
    assert_eq!(plot.plot_style_sheet, None);
}

#[test]
fn a_minor_sixty_five_archive_with_plot_names_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(Some("DWG To PDF.pc3"), Some("monochrome.ctb"))),
        65,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower minor with the new plot names is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_above_the_ceiling_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(None, None)),
        u64::from(cad_domain::ymodel::FORMAT_MINOR) + 1,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a newer minor is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}
