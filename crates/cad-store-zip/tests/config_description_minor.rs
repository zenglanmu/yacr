//! The configuration-description tier (`.ymodel` minor 82): a configuration row
//! with a non-empty `description` is stamped 82, a configuration without one
//! keeps the lower minor-9 tier, an ordinary document keeps minor 4, the
//! description round-trips, and a minor-81 archive carrying the key is refused
//! instead of silently losing it.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentSnapshot, DocumentStore, DrawingDatabase, DrawingDatabaseBuilder, Layer,
    MemorySink, MemorySource,
};
use cad_domain::param::{ParamConfig, ParamConfigTable};
use cad_domain::{DatabaseId, DocumentIdentity, LayerId, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

/// `None` is a document with no configuration table; `Some("")` is one stored
/// configuration without a description; `Some(text)` carries `text`.
fn database(description: Option<&str>) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    if let Some(description) = description {
        let mut config = ParamConfig::new("thin").expect("configuration name");
        config.set_description(description).expect("description");
        let mut table = ParamConfigTable::new();
        table.insert(config).expect("configuration row");
        builder.set_param_configs(table).expect("configs");
    }
    builder.finish().unwrap()
}

fn snapshot(description: Option<&str>) -> DocumentSnapshot {
    let db = database(description);
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .unwrap()
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write archive");
    sink.committed_bytes().expect("bytes").to_vec()
}

fn read_bytes(bytes: &[u8]) -> cad_db::LoadedDocument {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new().read(&mut source).expect("read")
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
fn a_configuration_description_is_written_at_minor_eighty_two_and_round_trips() {
    let bytes = write_bytes(&snapshot(Some("Wall thickness variant")));
    assert_eq!(manifest(&bytes)["format"]["minor"], 82);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_config_descriptions());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(
        reopened
            .param_configs()
            .get("thin")
            .expect("thin")
            .description,
        "Wall thickness variant"
    );

    // Re-snapshotting the reopened document keeps the description and the tier.
    let resaved = reopened
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            reopened.revision(),
        )
        .expect("snapshot");
    let bytes = write_bytes(&resaved);
    assert_eq!(manifest(&bytes)["format"]["minor"], 82);
    let loaded = read_bytes(&bytes);
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen again");
    assert_eq!(
        reopened
            .param_configs()
            .get("thin")
            .expect("thin")
            .description,
        "Wall thickness variant"
    );
}

#[test]
fn a_configuration_without_a_description_keeps_the_lower_tier() {
    let bytes = write_bytes(&snapshot(Some("")));
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        9,
        "a configuration table alone is the minor-9 P1 tier"
    );
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_config_descriptions());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(
        reopened
            .param_configs()
            .get("thin")
            .expect("thin")
            .description,
        ""
    );

    // A document with no configuration table stays a plain minor-4 archive.
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    assert!(!read_bytes(&bytes).snapshot.has_config_descriptions());
}

#[test]
fn a_minor_eighty_one_archive_with_a_description_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(Some("Wall thickness variant"))), 81);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-81 archive carrying a configuration description is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_eighty_one_archive_without_a_description_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(Some(""))), 81);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_config_descriptions());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert_eq!(
        reopened
            .param_configs()
            .get("thin")
            .expect("thin")
            .description,
        ""
    );
}
