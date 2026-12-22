//! The page-setup binding / named plot-name tier (`.ymodel` minor 75, shared
//! with the DimStyle Batch A3 fields).
//!
//! A layout whose plot row carries `page_setup_name`, or a named page-setup row
//! carrying `device_name`/`plot_style_sheet`, is stamped 75 and reads back with
//! every value; an ordinary document keeps its lower minor and omits the keys; a
//! minor-74 archive still opens, and a minor-74 archive that carries one of the
//! new keys is refused rather than silently losing it.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentPageSetups, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, Layout, MemorySink, MemorySource, NamedPageSetup, PlotMargins,
    PlotPaperUnits, PlotProvenance, PlotRotation, PlotSettingsRecord, PlotType, TableKind,
};
use cad_domain::{DatabaseId, DocumentIdentity, LayoutId, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn plot_record(
    bound: Option<&str>,
    device: Option<&str>,
    style: Option<&str>,
) -> PlotSettingsRecord {
    PlotSettingsRecord {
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
        page_setup_name: bound.map(str::to_string),
        provenance: PlotProvenance::Imported,
    }
}

fn named_setup(device: Option<&str>, style: Option<&str>) -> NamedPageSetup {
    NamedPageSetup {
        name: "Plot A4".into(),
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
    }
}

fn snapshot_with(
    record: Option<PlotSettingsRecord>,
    named: Option<NamedPageSetup>,
) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layout(Layout {
            id: LayoutId(1),
            name: "Sheet1".into(),
            viewports: Vec::new(),
        })
        .unwrap();
    if let Some(record) = record {
        builder.set_plot_settings(record).unwrap();
    }
    if let Some(setup) = named {
        builder
            .set_page_setups(DocumentPageSetups::new(vec![setup]).unwrap())
            .unwrap();
    }
    let db: DrawingDatabase = builder.finish().unwrap();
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

#[test]
fn a_bound_layout_round_trips_at_minor_seventy_five() {
    let bytes = write_bytes(&snapshot_with(
        Some(plot_record(Some("Plot A4"), None, None)),
        None,
    ));
    assert_eq!(minor_of(&bytes), 75);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_page_setup_binding());
    assert!(!loaded.snapshot.has_plot_device_style());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::PlotSettings)
        .expect("plot-settings row");
    assert_eq!(rows[0]["page_setup_name"], "Plot A4");
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let record = reopened.plot_settings(LayoutId(1)).expect("plot row");
    assert_eq!(record.page_setup_name.as_deref(), Some("Plot A4"));
}

#[test]
fn a_named_row_with_device_and_style_round_trips_at_minor_seventy_five() {
    let bytes = write_bytes(&snapshot_with(
        None,
        Some(named_setup(Some("DWG To PDF.pc3"), Some("monochrome.ctb"))),
    ));
    assert_eq!(minor_of(&bytes), 75);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_page_setup_binding());
    let rows = loaded
        .snapshot
        .header
        .variables
        .get("page_setups")
        .and_then(Value::as_array)
        .expect("page_setups block");
    assert_eq!(rows[0]["device_name"], "DWG To PDF.pc3");
    assert_eq!(rows[0]["plot_style_sheet"], "monochrome.ctb");
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let setup = reopened
        .page_setups()
        .resolve("Plot A4")
        .expect("named row");
    assert_eq!(setup.device_name.as_deref(), Some("DWG To PDF.pc3"));
    assert_eq!(setup.plot_style_sheet.as_deref(), Some("monochrome.ctb"));
}

#[test]
fn a_single_named_plot_name_raises_the_tier() {
    for setup in [
        named_setup(Some("DWG To PDF.pc3"), None),
        named_setup(None, Some("acad.ctb")),
    ] {
        let bytes = write_bytes(&snapshot_with(None, Some(setup)));
        assert_eq!(minor_of(&bytes), 75);
        assert!(read_bytes(&bytes).snapshot.has_page_setup_binding());
    }
}

#[test]
fn default_named_rows_omit_the_new_keys_and_keep_the_plain_minor() {
    let bytes = write_bytes(&snapshot_with(
        Some(plot_record(None, None, None)),
        Some(named_setup(None, None)),
    ));
    assert_eq!(minor_of(&bytes), 4, "an ordinary document is plain");
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_page_setup_binding());
    let plot_rows = loaded.snapshot.tables.get(TableKind::PlotSettings).unwrap();
    assert!(plot_rows[0].get("page_setup_name").is_none());
    let named_rows = loaded.snapshot.header.variables["page_setups"]
        .as_array()
        .expect("page_setups block");
    assert!(named_rows[0].get("device_name").is_none());
    assert!(named_rows[0].get("plot_style_sheet").is_none());
}

#[test]
fn a_minor_seventy_four_archive_opens_when_it_carries_no_binding_key() {
    let bytes = with_minor(
        &write_bytes(&snapshot_with(
            Some(plot_record(None, None, None)),
            Some(named_setup(None, None)),
        )),
        74,
    );
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_page_setup_binding());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(
        reopened
            .plot_settings(LayoutId(1))
            .expect("plot row")
            .page_setup_name,
        None
    );
}

#[test]
fn a_minor_seventy_four_archive_with_a_binding_key_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot_with(
            Some(plot_record(Some("Plot A4"), None, None)),
            None,
        )),
        74,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower-minor archive carrying page_setup_name is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_seventy_four_archive_with_a_named_plot_name_is_refused() {
    for setup in [
        named_setup(Some("DWG To PDF.pc3"), None),
        named_setup(None, Some("monochrome.ctb")),
    ] {
        let bytes = with_minor(&write_bytes(&snapshot_with(None, Some(setup))), 74);
        let mut source = MemorySource::new(bytes);
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a lower-minor archive carrying a named device/style is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}

#[test]
fn a_minor_above_the_ceiling_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot_with(None, None)),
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
