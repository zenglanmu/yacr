//! The applied-feature mid-plane tier (`.ymodel` minor 85): a feature-history
//! row with `symmetric: true` is stamped 85, a one-sided row keeps minor 38, an
//! ordinary document keeps minor 4, the key round-trips, and a minor-84 archive
//! carrying it is refused instead of silently replaying the feature one-sided.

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

/// One applied EXTRUDE row; `symmetric` is `None`, `Some(false)` or `Some(true)`.
fn snapshot(symmetric: Option<bool>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    let mut row = serde_json::Map::new();
    row.insert("order".into(), Value::from(0));
    row.insert("operation".into(), Value::from("extrude"));
    row.insert("target".into(), Value::from(2));
    row.insert("inputs".into(), serde_json::json!([1]));
    row.insert("value".into(), Value::from(10.0));
    if let Some(symmetric) = symmetric {
        row.insert("symmetric".into(), Value::Bool(symmetric));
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
fn a_symmetric_feature_row_is_minor_eighty_five() {
    let bytes = write_bytes(&snapshot(Some(true)));
    assert_eq!(manifest(&bytes)["format"]["minor"], 85);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_feature_extrude_symmetric());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::FeatureHistory)
        .expect("feature-history rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["operation"], "extrude");
    assert_eq!(rows[0]["value"], 10.0);
    assert_eq!(rows[0]["symmetric"], Value::Bool(true));
}

#[test]
fn a_one_sided_feature_row_keeps_minor_thirty_eight() {
    for symmetric in [None, Some(false)] {
        let bytes = write_bytes(&snapshot(symmetric));
        assert_eq!(manifest(&bytes)["format"]["minor"], 38);
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(!loaded.snapshot.has_feature_extrude_symmetric());
        let rows = loaded
            .snapshot
            .tables
            .get(TableKind::FeatureHistory)
            .expect("feature-history rows");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["operation"], "extrude");
        if symmetric.is_none() {
            assert!(rows[0].get("symmetric").is_none());
        }
    }
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_extrude_symmetric());
}

#[test]
fn a_minor_eighty_four_archive_with_a_symmetric_row_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(true))), 84);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-84 archive carrying a symmetric feature row is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_eighty_four_archive_without_the_flag_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(None)), 84);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_extrude_symmetric());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::FeatureHistory)
        .expect("feature-history rows");
    assert_eq!(rows[0]["operation"], "extrude");
    assert_eq!(rows[0]["value"], 10.0);
}
