//! The persisted model-document detail/section view record tier (`.ymodel`
//! minor 129): a records table carrying a `kind`/`detail`/`section` row
//! (`VIEWDETAIL`/`VIEWSECTION`) is stamped 129, a base/projected-only table
//! keeps the minor-128 tier, the rows round-trip unchanged, a minor-128 archive
//! carrying a detail/section row is refused instead of silently dropping the
//! parameters, and a minor-128 archive with only base rows still opens.

mod common;

use std::io::{Cursor, Read};

use serde_json::{json, Value};
use zip::ZipArchive;

use cad_db::{ChangeScope, DocumentSnapshot, DocumentStore, MemorySink, MemorySource, TableKind};
use cad_domain::ymodel::{DocumentHeader, IdCounters};
use cad_domain::{DatabaseId, DocumentIdentity, Revision, Unit, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn header() -> DocumentHeader {
    DocumentHeader {
        database: DatabaseId(9),
        units: UnitContext {
            source: Unit::Millimeter,
            display: Unit::Millimeter,
            display_per_source: Some(1.0),
            decimal_places: 2,
        },
        identity: DocumentIdentity::Temporary(4),
        resource_keys: Vec::new(),
        embed_resources: false,
        application_domain: None,
        variables: json!({}),
        next: IdCounters {
            entity: 1,
            block: 1,
            layer: 1,
            layout: 1,
            style: 1,
            dim_style: 1,
            mleader_style: 1,
            linetype: 1,
            scale: 1,
        },
    }
}

fn empty_snapshot() -> DocumentSnapshot {
    DocumentSnapshot {
        header: header(),
        revision: Revision(1),
        models: Vec::new(),
        shards: Vec::new(),
        tables: Default::default(),
        textures: Default::default(),
        resources: Default::default(),
        resource_names: Default::default(),
        resource_sources: Default::default(),
    }
}

fn base_record(layout: u64, layer: u64) -> Value {
    json!({
        "layout": layout,
        "layer": layer,
        "hidden_layer": null,
        "direction": "FRONT",
        "scale": 1.0,
        "hidden": false,
        "sources": [50, 51],
        "parent": null,
    })
}

fn detail_record(layout: u64, layer: u64, parent: u64) -> Value {
    json!({
        "layout": layout,
        "layer": layer,
        "hidden_layer": null,
        "direction": "FRONT",
        "scale": 2.0,
        "hidden": false,
        "sources": [50, 51],
        "parent": parent,
        "kind": "detail",
        "detail": { "center": [1.0, 2.0], "radius": 5.0, "letter": "A" },
    })
}

fn section_record(layout: u64, layer: u64, parent: u64) -> Value {
    json!({
        "layout": layout,
        "layer": layer,
        "hidden_layer": layer + 1,
        "direction": "FRONT",
        "scale": 1.0,
        "hidden": true,
        "sources": [50],
        "parent": parent,
        "kind": "section",
        "section": { "start": [0.0, 5.0], "end": [10.0, 5.0], "angle": 30.0, "letter": "A" },
    })
}

fn snapshot(rows: Vec<Value>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    document.tables.set(TableKind::DrawingViewRecords, rows);
    document
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write archive");
    sink.committed_bytes().expect("bytes").to_vec()
}

fn manifest(bytes: &[u8]) -> Value {
    let mut archive = ZipArchive::new(Cursor::new(bytes)).expect("zip");
    let mut entry = archive.by_name(MANIFEST_ENTRY).expect("manifest");
    let mut text = String::new();
    entry.read_to_string(&mut text).expect("manifest text");
    serde_json::from_str(&text).expect("manifest json")
}

fn with_minor(bytes: &[u8], minor: u64) -> Vec<u8> {
    with_manifest(bytes, |manifest| {
        manifest["format"]["read"] = Value::from(2);
        manifest["format"]["minor"] = Value::from(minor);
    })
}

#[test]
fn a_document_with_detail_and_section_rows_is_minor_one_hundred_twenty_nine() {
    let rows = vec![
        base_record(1, 7),
        detail_record(1, 9, 7),
        section_record(1, 11, 7),
    ];
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 129);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_drawing_view_records());
    assert!(loaded.snapshot.has_drawing_view_detail_section_records());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::DrawingViewRecords)
        .expect("view record rows");
    assert_eq!(stored, rows.as_slice());
}

#[test]
fn a_base_only_records_table_keeps_the_minor_one_hundred_twenty_eight_tier() {
    let rows = vec![base_record(1, 7)];
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 128);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_drawing_view_records());
    assert!(!loaded.snapshot.has_drawing_view_detail_section_records());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::DrawingViewRecords)
        .expect("view record rows");
    assert_eq!(stored, rows.as_slice());
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_drawing_view_detail_section_records());
}

#[test]
fn a_minor_one_hundred_twenty_eight_archive_with_a_detail_row_is_refused() {
    let rows = vec![base_record(1, 7), detail_record(1, 9, 7)];
    let bytes = with_minor(&write_bytes(&snapshot(rows)), 128);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-128 archive carrying a detail row is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("drawing-view-records.json"),
        "the refusal names the table: {message}"
    );
    assert!(
        message.contains("129"),
        "the refusal names the minor-129 tier: {message}"
    );
    assert!(
        message.contains("VIEWDETAIL"),
        "the refusal names the dropped detail/section records: {message}"
    );
}

#[test]
fn a_minor_one_hundred_twenty_eight_archive_with_a_section_row_is_refused() {
    let rows = vec![base_record(1, 7), section_record(1, 11, 7)];
    let bytes = with_minor(&write_bytes(&snapshot(rows)), 128);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-128 archive carrying a section row is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    assert!(format!("{error}").contains("VIEWSECTION"));
}

#[test]
fn a_minor_one_hundred_twenty_eight_archive_with_base_rows_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(vec![base_record(1, 7)])), 128);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_drawing_view_records());
    assert!(!loaded.snapshot.has_drawing_view_detail_section_records());
}

#[test]
fn an_empty_view_record_table_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(Vec::new()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_drawing_view_detail_section_records());
}
