//! The applied-feature loft open/closed tier (`.ymodel` minor 100): a
//! feature-history loft row with a `loft_closed` boolean (either `false` or
//! `true`) is stamped 100, a legacy loft row without the key keeps minor 38, an
//! ordinary document keeps minor 4, the key round-trips, and a minor-99 archive
//! carrying it is refused instead of silently dropping the loft mode (or
//! guessing open versus closed).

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

/// One applied LOFT row; `loft_closed` is the optional open/closed flag.
fn snapshot(loft_closed: Option<bool>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    let mut row = serde_json::Map::new();
    row.insert("order".into(), Value::from(0));
    row.insert("operation".into(), Value::from("loft"));
    row.insert("target".into(), Value::from(2));
    row.insert("inputs".into(), serde_json::json!([1, 2]));
    if let Some(closed) = loft_closed {
        row.insert("loft_closed".into(), Value::Bool(closed));
    }
    document
        .tables
        .set(TableKind::FeatureHistory, vec![Value::Object(row)]);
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
fn a_loft_row_with_a_closed_flag_is_minor_one_hundred() {
    for closed in [false, true] {
        let bytes = write_bytes(&snapshot(Some(closed)));
        assert_eq!(manifest(&bytes)["format"]["minor"], 100, "{closed}");
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(
            loaded.snapshot.has_feature_history_loft_closed(),
            "{closed}"
        );
        let rows = loaded
            .snapshot
            .tables
            .get(TableKind::FeatureHistory)
            .expect("feature-history rows");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["operation"], "loft");
        assert_eq!(rows[0]["inputs"], serde_json::json!([1, 2]));
        assert_eq!(rows[0]["loft_closed"], Value::Bool(closed), "{closed}");
    }
}

#[test]
fn a_loft_row_without_a_closed_flag_keeps_minor_thirty_eight() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(manifest(&bytes)["format"]["minor"], 38);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_history_loft_closed());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::FeatureHistory)
        .expect("feature-history rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["operation"], "loft");
    assert!(rows[0].get("loft_closed").is_none());
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_history_loft_closed());
}

#[test]
fn a_minor_ninety_nine_archive_with_a_loft_closed_flag_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(false))), 99);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-99 archive carrying loft_closed is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("loft_closed"),
        "the refusal names the loft_closed key: {message}"
    );
    assert!(
        message.contains("100"),
        "the refusal names the minor-100 tier: {message}"
    );
    assert!(
        message.contains("open or closed"),
        "the refusal names the open/closed mode it would otherwise guess: {message}"
    );
}

#[test]
fn a_minor_ninety_nine_archive_without_the_flag_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(None)), 99);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_history_loft_closed());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::FeatureHistory)
        .expect("feature-history rows");
    assert_eq!(rows[0]["operation"], "loft");
    assert_eq!(rows[0]["inputs"], serde_json::json!([1, 2]));
    assert!(rows[0].get("loft_closed").is_none());
}
