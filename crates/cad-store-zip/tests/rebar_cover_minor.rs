//! The persisted rebar cover-settings table tier (`.ymodel` minor 102): a
//! snapshot with a cover row is stamped 102, an ordinary document stays at 4,
//! the row round-trips unchanged, a minor-101 archive carrying the table is
//! refused instead of silently dropping the setting, and a minor-101 archive
//! without it still opens.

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
    document.tables.set(TableKind::RebarCover, rows);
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
fn a_document_with_rebar_cover_is_minor_one_hundred_two() {
    let rows = vec![json!({ "distance": 30.0, "name": "Concrete" })];
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 102);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_rebar_cover());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::RebarCover)
        .expect("cover rows");
    assert_eq!(stored, rows.as_slice());
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_rebar_cover());
    assert!(loaded.snapshot.tables.get(TableKind::RebarCover).is_none());
}

#[test]
fn an_empty_cover_table_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(Vec::new()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_rebar_cover());
}

#[test]
fn a_minor_one_hundred_one_archive_with_cover_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(vec![json!({
            "distance": 30.0,
            "name": "Concrete"
        })])),
        101,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-101 archive carrying cover settings is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("rebar-cover.json"),
        "the refusal names the table: {message}"
    );
    assert!(
        message.contains("102"),
        "the refusal names the minor-102 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_one_archive_without_cover_still_opens() {
    let bytes = with_minor(&write_bytes(&empty_snapshot()), 101);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_rebar_cover());
}
