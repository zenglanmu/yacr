//! The applied-feature shell opening tier (`.ymodel` minor 98): a feature-history
//! shell row with a non-default `opening` is stamped 98, a shell row without one
//! keeps minor 38, an ordinary document keeps minor 4, the key round-trips, and
//! a minor-97 archive carrying it is refused instead of silently rebuilding the
//! shell with the default `+Z` opening.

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

/// One applied SHELL row; `opening` is the optional face label.
fn snapshot(opening: Option<&str>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    let mut row = serde_json::Map::new();
    row.insert("order".into(), Value::from(0));
    row.insert("operation".into(), Value::from("shell"));
    row.insert("target".into(), Value::from(2));
    row.insert("inputs".into(), serde_json::json!([]));
    row.insert("value".into(), Value::from(2.0));
    if let Some(opening) = opening {
        row.insert("opening".into(), Value::from(opening));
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
fn a_shell_row_with_a_non_default_opening_is_minor_ninety_eight() {
    for opening in ["+X", "-X", "+Y", "-Y", "-Z"] {
        let bytes = write_bytes(&snapshot(Some(opening)));
        assert_eq!(manifest(&bytes)["format"]["minor"], 98, "{opening}");
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(
            loaded.snapshot.has_feature_history_shell_opening(),
            "{opening}"
        );
        let rows = loaded
            .snapshot
            .tables
            .get(TableKind::FeatureHistory)
            .expect("feature-history rows");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["operation"], "shell");
        assert_eq!(rows[0]["value"], 2.0);
        assert_eq!(rows[0]["opening"], opening);
    }
}

#[test]
fn a_shell_row_without_an_opening_keeps_minor_thirty_eight() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(manifest(&bytes)["format"]["minor"], 38);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_history_shell_opening());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::FeatureHistory)
        .expect("feature-history rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["operation"], "shell");
    assert!(rows[0].get("opening").is_none());
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_history_shell_opening());
}

#[test]
fn a_minor_ninety_seven_archive_with_a_shell_opening_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some("+X"))), 97);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-97 archive carrying a shell opening is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("opening"),
        "the refusal names the opening key: {message}"
    );
    assert!(
        message.contains("98"),
        "the refusal names the minor-98 tier: {message}"
    );
    assert!(
        message.contains("+Z"),
        "the refusal names the default +Z opening it would otherwise replay: {message}"
    );
}

#[test]
fn a_minor_ninety_seven_archive_without_an_opening_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(None)), 97);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_feature_history_shell_opening());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::FeatureHistory)
        .expect("feature-history rows");
    assert_eq!(rows[0]["operation"], "shell");
    assert_eq!(rows[0]["value"], 2.0);
}
