//! The persisted read-only dynamic-block parameter list tier (`.ymodel`
//! minor 119): a block row carrying `dynamic_parameters` is stamped 119, an
//! ordinary document stays at 4, the row round-trips unchanged, a minor-118
//! archive carrying the list is refused instead of silently dropping the
//! descriptors, and a minor-118 archive without it still opens.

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
    document.tables.set(TableKind::Blocks, rows);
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

fn dynamic_parameter() -> Value {
    json!({
        "name": "Radial",
        "description": "radius",
        "type_code": 1,
        "units": 2,
        "value": { "kind": "real", "value": 5.0 },
        "allowed_values": [ { "kind": "real", "value": 5.0 } ],
        "show": true,
        "visible": true,
        "read_only": true,
        "parameter_handle": 9001,
        "source_unresolved": false
    })
}

fn block_rows(parameters: Vec<Value>) -> Vec<Value> {
    let mut row = json!({
        "id": 1,
        "name": "DYN",
        "entities": [],
        "dynamic_visibility": null,
        "source_handle": null,
        "registration_index": 0
    });
    if !parameters.is_empty() {
        row["dynamic_parameters"] = Value::Array(parameters);
    }
    vec![row]
}

#[test]
fn a_document_with_dynamic_block_parameters_is_minor_one_hundred_nineteen() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 132);
    let rows = block_rows(vec![dynamic_parameter()]);
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 119);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_dynamic_block_parameters());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::Blocks)
        .expect("block rows");
    assert_eq!(stored, rows.as_slice());
    assert_eq!(
        stored[0]["dynamic_parameters"][0]["value"],
        json!({ "kind": "real", "value": 5.0 })
    );
    assert_eq!(stored[0]["dynamic_parameters"][0]["read_only"], json!(true));
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_dynamic_block_parameters());
    assert!(loaded.snapshot.tables.get(TableKind::Blocks).is_none());
}

#[test]
fn an_empty_dynamic_parameter_array_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(block_rows(Vec::new())));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_dynamic_block_parameters());
}

#[test]
fn a_minor_one_hundred_eighteen_archive_with_dynamic_block_parameters_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(block_rows(vec![dynamic_parameter()]))),
        118,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-118 archive carrying dynamic parameters is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("dynamic_parameters"),
        "the refusal names the key: {message}"
    );
    assert!(
        message.contains("119"),
        "the refusal names the minor-119 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_eighteen_archive_without_dynamic_block_parameters_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(block_rows(Vec::new()))), 118);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_dynamic_block_parameters());
}
