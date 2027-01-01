//! The 2D fix-constraint tier (`.ymodel` minor 88): a `fix` row in
//! `tables/constraints.json` with its additive `fixed` target array is stamped
//! 88 and round-trips, a `midpoint`/`symmetric` row stays 87, a `tangent` row
//! stays 86, an ordinary constraint row keeps minor 33, an ordinary document
//! keeps minor 4, and a minor-87 archive carrying a `fix` row is refused with
//! `unsupported_minor` instead of silently accepting or dropping the locked
//! geometry.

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

fn fix_line_row() -> Value {
    serde_json::json!({
        "kind": "fix",
        "entities": [31],
        "fixed": [0.0, 0.0, 10.0, 5.0]
    })
}

fn fix_point_row() -> Value {
    serde_json::json!({
        "kind": "fix",
        "entities": [32],
        "fixed": [2.5, -4.0]
    })
}

fn fix_circle_row() -> Value {
    serde_json::json!({
        "kind": "fix",
        "entities": [33],
        "fixed": [1.0, 2.0, 3.0]
    })
}

fn midpoint_row() -> Value {
    serde_json::json!({ "kind": "midpoint", "entities": [11, 12] })
}

fn symmetric_row() -> Value {
    serde_json::json!({ "kind": "symmetric", "entities": [21, 22, 23] })
}

fn tangent_row() -> Value {
    serde_json::json!({ "kind": "tangent", "entities": [41, 42] })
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
fn fix_rows_are_minor_eighty_eight_and_round_trip() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 132);
    let bytes = write_bytes(&snapshot(Some(vec![
        fix_line_row(),
        fix_point_row(),
        fix_circle_row(),
        serde_json::json!({ "kind": "horizontal", "entities": [1] }),
    ])));
    assert_eq!(manifest(&bytes)["format"]["minor"], 88);

    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_fix_constraint());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("constraint rows");
    assert_eq!(rows.len(), 4);
    assert_eq!(rows[0]["kind"], "fix");
    assert_eq!(rows[0]["entities"], serde_json::json!([31]));
    assert_eq!(rows[0]["fixed"], serde_json::json!([0.0, 0.0, 10.0, 5.0]));
    assert!(rows[0].get("value").is_none());
    assert_eq!(rows[1]["fixed"], serde_json::json!([2.5, -4.0]));
    assert_eq!(rows[2]["fixed"], serde_json::json!([1.0, 2.0, 3.0]));
    assert_eq!(rows[3]["kind"], "horizontal");
    assert!(
        rows[3].get("fixed").is_none(),
        "a non-fix row keeps omitting the fixed array"
    );

    // Writing the read-back snapshot again keeps the 88 tier.
    let rewritten = write_bytes(&loaded.snapshot);
    assert_eq!(manifest(&rewritten)["format"]["minor"], 88);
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
    assert!(!loaded.snapshot.has_fix_constraint());
    assert!(loaded.snapshot.has_midpoint_constraint());
    assert!(loaded.snapshot.has_symmetric_constraint());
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
    assert!(!loaded.snapshot.has_fix_constraint());
}

#[test]
fn an_ordinary_constraint_table_keeps_minor_thirty_three() {
    let bytes = write_bytes(&snapshot(Some(ordinary_rows())));
    assert_eq!(manifest(&bytes)["format"]["minor"], 33);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_fix_constraint());
}

#[test]
fn an_ordinary_document_keeps_minor_four() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_fix_constraint());
}

#[test]
fn a_minor_eighty_seven_archive_with_a_fix_row_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(vec![fix_line_row()]))), 87);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-87 archive carrying a fix row is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_eighty_seven_archive_without_fix_rows_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(vec![midpoint_row()]))), 87);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_midpoint_constraint());
    assert!(!loaded.snapshot.has_fix_constraint());
}
