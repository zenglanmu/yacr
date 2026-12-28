//! The applied-feature sweep twist tier (`.ymodel` minor 101): a
//! feature-history sweep row with `sweep_twist` and/or `sweep_twist_law`
//! numbers is stamped 101, a legacy sweep row without the keys keeps minor 38,
//! an ordinary document keeps minor 4, the keys round-trip, and a minor-100
//! archive carrying either key is refused instead of silently dropping the
//! sweep settings (or guessing the geometry).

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

/// One applied SWEEP row; the twist settings are the optional `sweep_twist` /
/// `sweep_twist_law` numbers.
fn snapshot(twist: Option<f64>, law: Option<f64>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    let mut row = serde_json::Map::new();
    row.insert("order".into(), Value::from(0));
    row.insert("operation".into(), Value::from("sweep"));
    row.insert("target".into(), Value::from(2));
    row.insert("inputs".into(), serde_json::json!([1, 2]));
    if let Some(twist) = twist {
        row.insert("sweep_twist".into(), Value::from(twist));
    }
    if let Some(law) = law {
        row.insert("sweep_twist_law".into(), Value::from(law));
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
fn a_sweep_row_with_twist_settings_is_minor_one_hundred_and_one() {
    let bytes = write_bytes(&snapshot(Some(90.0), Some(2.0)));
    assert_eq!(manifest(&bytes)["format"]["minor"], 101);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_feature_history_sweep_settings());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::FeatureHistory)
        .expect("feature-history rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["operation"], "sweep");
    assert_eq!(rows[0]["inputs"], serde_json::json!([1, 2]));
    assert_eq!(rows[0]["sweep_twist"], serde_json::json!(90.0));
    assert_eq!(rows[0]["sweep_twist_law"], serde_json::json!(2.0));
}

#[test]
fn either_sweep_setting_key_alone_takes_the_tier() {
    for (twist, law) in [(Some(45.0), None), (None, Some(1.0))] {
        let bytes = write_bytes(&snapshot(twist, law));
        assert_eq!(
            manifest(&bytes)["format"]["minor"],
            101,
            "{twist:?} {law:?}"
        );
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(loaded.snapshot.has_feature_history_sweep_settings());
        let rows = loaded
            .snapshot
            .tables
            .get(TableKind::FeatureHistory)
            .expect("feature-history rows");
        assert_eq!(rows[0]["operation"], "sweep");
        assert_eq!(rows[0].get("sweep_twist").is_some(), twist.is_some());
        assert_eq!(rows[0].get("sweep_twist_law").is_some(), law.is_some());
    }
}

#[test]
fn a_sweep_row_without_twist_settings_keeps_minor_thirty_eight() {
    let bytes = write_bytes(&snapshot(None, None));
    assert_eq!(manifest(&bytes)["format"]["minor"], 38);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_history_sweep_settings());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::FeatureHistory)
        .expect("feature-history rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["operation"], "sweep");
    assert!(rows[0].get("sweep_twist").is_none());
    assert!(rows[0].get("sweep_twist_law").is_none());
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_history_sweep_settings());
}

#[test]
fn a_minor_one_hundred_archive_with_sweep_settings_is_refused() {
    for (twist, law) in [
        (Some(90.0), Some(2.0)),
        (Some(45.0), None),
        (None, Some(1.0)),
    ] {
        let bytes = with_minor(&write_bytes(&snapshot(twist, law)), 100);
        let mut source = MemorySource::new(bytes);
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a minor-100 archive carrying sweep settings is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
        let message = format!("{error}");
        assert!(
            message.contains("sweep_twist"),
            "the refusal names sweep_twist: {message}"
        );
        assert!(
            message.contains("sweep_twist_law"),
            "the refusal names sweep_twist_law: {message}"
        );
        assert!(
            message.contains("101"),
            "the refusal names the minor-101 tier: {message}"
        );
    }
}

#[test]
fn a_minor_one_hundred_archive_without_sweep_settings_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(None, None)), 100);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_history_sweep_settings());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::FeatureHistory)
        .expect("feature-history rows");
    assert_eq!(rows[0]["operation"], "sweep");
    assert_eq!(rows[0]["inputs"], serde_json::json!([1, 2]));
    assert!(rows[0].get("sweep_twist").is_none());
    assert!(rows[0].get("sweep_twist_law").is_none());
}
