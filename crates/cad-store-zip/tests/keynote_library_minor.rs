//! The persisted keynote-library table tier (`.ymodel` minor 111): a snapshot
//! with a keynote library is stamped 111, an ordinary document stays at 4, the
//! rows round-trip unchanged, a minor-110 archive carrying the table is refused
//! instead of silently dropping the library, and a minor-110 archive without it
//! still opens.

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

fn snapshot(rows: Vec<Value>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    document.tables.set(TableKind::KeynoteLibrary, rows);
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

fn library_rows() -> Vec<Value> {
    vec![
        json!({ "key": "A1", "text": "Wall" }),
        json!({ "key": "A2", "text": "Load Bearing Wall" }),
    ]
}

fn global_parameter_rows() -> Vec<Value> {
    vec![json!({ "name": "Width", "formula": "2 + 3", "value": 5.0 })]
}

fn parameter_view_filter_rows() -> Vec<Value> {
    vec![json!({
        "name": "Fire walls",
        "category": "IfcWall",
        "parameter": "FireRating",
        "value": "2h"
    })]
}

#[test]
fn a_document_with_a_keynote_library_is_minor_one_hundred_eleven() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 118);
    let rows = library_rows();
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 111);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_keynote_library());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::KeynoteLibrary)
        .expect("keynote library rows");
    assert_eq!(stored, rows.as_slice());
    assert_eq!(stored[1]["key"], json!("A2"));
    assert_eq!(stored[1]["text"], json!("Load Bearing Wall"));
}

#[test]
fn a_document_with_older_tables_and_a_keynote_library_is_minor_one_hundred_eleven() {
    let mut document = empty_snapshot();
    document
        .tables
        .set(TableKind::GlobalParameters, global_parameter_rows());
    document
        .tables
        .set(TableKind::ViewFilters, parameter_view_filter_rows());
    document
        .tables
        .set(TableKind::KeynoteLibrary, library_rows());
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 111);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_global_parameters());
    assert!(loaded.snapshot.has_view_filter_params());
    assert!(loaded.snapshot.has_keynote_library());
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_keynote_library());
    assert!(loaded
        .snapshot
        .tables
        .get(TableKind::KeynoteLibrary)
        .is_none());
}

#[test]
fn an_empty_keynote_library_table_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(Vec::new()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_keynote_library());
}

#[test]
fn a_minor_one_hundred_ten_archive_with_a_keynote_library_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(library_rows())), 110);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-110 archive carrying a keynote library is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("keynote-library.json"),
        "the refusal names the table: {message}"
    );
    assert!(
        message.contains("111"),
        "the refusal names the minor-111 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_ten_archive_without_a_keynote_library_still_opens() {
    let mut document = empty_snapshot();
    document
        .tables
        .set(TableKind::GlobalParameters, global_parameter_rows());
    let bytes = with_minor(&write_bytes(&document), 110);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_keynote_library());
    assert!(loaded.snapshot.has_global_parameters());
}
