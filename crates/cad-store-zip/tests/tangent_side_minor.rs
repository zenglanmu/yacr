//! The 2D tangent-side tier (`.ymodel` minor 90): a `tangent` row in
//! `tables/constraints.json` that stores its side in `value` (`+1.0` or
//! `-1.0`) is stamped 90 and round-trips, a legacy `tangent` row without a
//! side keeps 86, a `pierce` row stays 89, a `fix` row stays 88, a
//! `midpoint`/`symmetric` row stays 87, an ordinary constraint row keeps minor
//! 33, an ordinary document keeps minor 4, and a minor-89 archive carrying a
//! valued `tangent` row is refused with `unsupported_minor` instead of silently
//! accepting or dropping the side.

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

fn tangent_side_row(side: f64) -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [11, 12], "value": side })
}

fn legacy_tangent_row() -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [11, 12] })
}

fn pierce_row() -> Value {
    serde_json::json!({ "kind": "pierce", "entities": [61, 62] })
}

fn fix_row() -> Value {
    serde_json::json!({
        "kind": "fix",
        "entities": [31],
        "fixed": [0.0, 0.0, 10.0, 5.0]
    })
}

fn midpoint_row() -> Value {
    serde_json::json!({ "kind": "midpoint", "entities": [11, 12] })
}

fn symmetric_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [21, 22, 23] })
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
fn tangent_side_rows_are_minor_ninety_and_round_trip() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 127);
    let bytes = write_bytes(&snapshot(Some(vec![
        tangent_side_row(1.0),
        tangent_side_row(-1.0),
        serde_json::json!({ "kind": "horizontal", "entities": [1] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 90);

    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_tangent_side());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("constraint rows");
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(rows[0]["entities"], serde_json::json!([11, 12]));
    assert_eq!(rows[0]["value"], 1.0);
    assert_eq!(rows[1]["value"], -1.0);
    assert_eq!(rows[2]["kind"], "horizontal");

    // Writing the read-back snapshot again keeps the 90 tier.
    let rewritten = write_bytes(&loaded.snapshot);
    assert_eq!(manifest(&rewritten)["format"]["minor"], 90);
}

#[test]
fn a_legacy_tangent_row_without_a_side_still_takes_minor_eighty_six() {
    let bytes = write_bytes(&snapshot(Some(vec![
        legacy_tangent_row(),
        serde_json::json!({ "kind": "horizontal", "entities": [1] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 86);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_tangent_constraint());
    assert!(!loaded.snapshot.has_tangent_side());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("constraint rows");
    assert!(rows[0].get("value").is_none());
}

#[test]
fn a_pierce_row_stays_minor_eighty_nine() {
    let bytes = write_bytes(&snapshot(Some(vec![
        pierce_row(),
        serde_json::json!({ "kind": "horizontal", "entities": [1] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 89);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_pierce_constraint());
    assert!(!loaded.snapshot.has_tangent_side());
}

#[test]
fn a_fix_row_still_takes_minor_eighty_eight() {
    let bytes = write_bytes(&snapshot(Some(vec![
        fix_row(),
        serde_json::json!({ "kind": "horizontal", "entities": [1] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 88);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_fix_constraint());
    assert!(!loaded.snapshot.has_tangent_side());
}

#[test]
fn a_midpoint_or_symmetric_row_still_takes_minor_eighty_seven() {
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
    assert!(!loaded.snapshot.has_tangent_side());
}

#[test]
fn an_ordinary_constraint_table_keeps_minor_thirty_three() {
    let bytes = write_bytes(&snapshot(Some(ordinary_rows())));
    assert_eq!(manifest(&bytes)["format"]["minor"], 33);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_tangent_side());
}

#[test]
fn an_ordinary_document_keeps_minor_four() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_tangent_side());
}

#[test]
fn a_minor_eighty_nine_archive_with_a_tangent_side_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(Some(vec![tangent_side_row(1.0)]))),
        89,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-89 archive carrying a tangent side is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_eighty_nine_archive_without_a_tangent_side_still_opens() {
    let bytes = with_minor(
        &write_bytes(&snapshot(Some(vec![legacy_tangent_row(), pierce_row()]))),
        89,
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_tangent_constraint());
    assert!(!loaded.snapshot.has_tangent_side());
    assert!(loaded.snapshot.has_pierce_constraint());
}
