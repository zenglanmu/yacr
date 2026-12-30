//! The 2D midpoint/symmetric-constraint tier (`.ymodel` minor 87): a `midpoint`
//! or `symmetric` row in `tables/constraints.json` is stamped 87 and
//! round-trips, a `tangent` row stays 86, an ordinary constraint row keeps
//! minor 33, an ordinary document keeps minor 4, and a minor-86 archive
//! carrying either new kind is refused with `unsupported_minor` instead of
//! silently accepting or dropping the relation.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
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
        variables: serde_json::json!({}),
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

fn snapshot(rows: Option<Vec<Value>>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    if let Some(rows) = rows {
        document.tables.set(TableKind::Constraints, rows);
    }
    document
}

fn midpoint_row() -> Value {
    serde_json::json!({ "kind": "midpoint", "entities": [11, 12] })
}

fn symmetric_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [21, 22, 23] })
}

fn tangent_row() -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [31, 32] })
}

fn ordinary_rows() -> Vec<Value> {
    vec![
        serde_json::json!({ "kind": "horizontal", "entities": [1] }),
        serde_json::json!({ "kind": "length", "entities": [2], "value": 12.5 }),
    ]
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
fn midpoint_and_symmetric_rows_are_minor_eighty_seven_and_round_trip() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 111);
    let bytes = write_bytes(&snapshot(Some(vec![
        midpoint_row(),
        symmetric_row(),
        serde_json::json!({ "kind": "horizontal", "entities": [1] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 87);

    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_midpoint_constraint());
    assert!(loaded.snapshot.has_symmetric_constraint());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("constraint rows");
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["kind"], "midpoint");
    assert_eq!(rows[0]["entities"], serde_json::json!([11, 12]));
    assert!(rows[0].get("value").is_none());
    assert_eq!(rows[1]["kind"], "symmetric");
    assert_eq!(rows[1]["entities"], serde_json::json!([21, 22, 23]));
    assert!(rows[1].get("value").is_none());
    assert_eq!(rows[2]["kind"], "horizontal");

    // Writing the read-back snapshot again keeps the 87 tier.
    let rewritten = write_bytes(&loaded.snapshot);
    assert_eq!(manifest(&rewritten)["format"]["minor"], 87);
}

#[test]
fn a_tangent_row_still_takes_minor_eighty_six() {
    let bytes = write_bytes(&snapshot(Some(vec![
        tangent_row(),
        serde_json::json!({ "kind": "horizontal", "entities": [1] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 86);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_tangent_constraint());
    assert!(!loaded.snapshot.has_midpoint_constraint());
    assert!(!loaded.snapshot.has_symmetric_constraint());
}

#[test]
fn an_ordinary_constraint_table_keeps_minor_thirty_three() {
    let bytes = write_bytes(&snapshot(Some(ordinary_rows())));
    assert_eq!(manifest(&bytes)["format"]["minor"], 33);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_midpoint_constraint());
    assert!(!loaded.snapshot.has_symmetric_constraint());
}

#[test]
fn an_ordinary_document_keeps_minor_four() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_midpoint_constraint());
    assert!(!loaded.snapshot.has_symmetric_constraint());
}

#[test]
fn a_minor_eighty_six_archive_with_a_midpoint_row_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(vec![midpoint_row()]))), 86);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-86 archive carrying a midpoint row is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_eighty_six_archive_with_a_symmetric_row_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(vec![symmetric_row()]))), 86);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-86 archive carrying a symmetric row is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_eighty_six_archive_with_a_tangent_row_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(vec![tangent_row()]))), 86);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_tangent_constraint());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("constraint rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["kind"], "tangent");
}

#[test]
fn a_minor_eighty_six_archive_without_new_kinds_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(ordinary_rows()))), 86);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_midpoint_constraint());
    assert!(!loaded.snapshot.has_symmetric_constraint());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("constraint rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["kind"], "horizontal");
    assert_eq!(rows[1]["kind"], "length");
    assert_eq!(rows[1]["value"], 12.5);
}
