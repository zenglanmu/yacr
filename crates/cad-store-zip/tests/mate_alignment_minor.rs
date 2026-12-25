//! The mate alignment / lock-rotation tier (`.ymodel` minor 77).
//!
//! A `tables/mates.json` row carrying `flipped: true` or the `lock_rotation`
//! kind is stamped 77 and reads back with every field; an ordinary mates row
//! keeps the minor-37 tier; a minor-76 archive carrying either is refused
//! rather than silently losing the stored alignment.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentSnapshot, DocumentStore, DrawingDatabaseBuilder, Layer, MemorySink,
    MemorySource, TableKind,
};
use cad_domain::{DatabaseId, DocumentIdentity, LayerId, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn snapshot_with_mate(row: Option<Value>) -> DocumentSnapshot {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let db = builder.finish().unwrap();
    let mut snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            db.revision(),
        )
        .unwrap();
    if let Some(row) = row {
        snapshot.tables.set(TableKind::Mates, vec![row]);
    }
    snapshot
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write");
    sink.committed_bytes().expect("committed").to_vec()
}

fn read_bytes(bytes: &[u8]) -> cad_db::LoadedDocument {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new().read(&mut source).expect("read")
}

fn minor_of(bytes: &[u8]) -> u64 {
    let mut archive = ZipArchive::new(Cursor::new(bytes.to_vec())).expect("zip");
    let mut file = archive.by_name(MANIFEST_ENTRY).expect("manifest");
    let mut body = Vec::new();
    file.read_to_end(&mut body).expect("manifest body");
    let manifest: Value = serde_json::from_slice(&body).expect("manifest json");
    manifest["format"]["minor"].as_u64().expect("minor")
}

fn with_minor(bytes: &[u8], minor: u64) -> Vec<u8> {
    with_manifest(bytes, |manifest| {
        manifest["format"]["read"] = Value::from(2);
        manifest["format"]["minor"] = Value::from(minor);
    })
}

fn flipped_row() -> Value {
    serde_json::json!({
        "kind": "parallel",
        "components": [30, 31],
        "flipped": true,
    })
}

fn lock_rotation_row() -> Value {
    serde_json::json!({
        "kind": "lock_rotation",
        "components": [30, 31],
        "value": 30.0,
    })
}

#[test]
fn a_flipped_mate_row_round_trips_at_minor_seventy_seven() {
    let bytes = write_bytes(&snapshot_with_mate(Some(flipped_row())));
    assert_eq!(minor_of(&bytes), 77);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_mate_alignment());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["flipped"], Value::Bool(true));
}

#[test]
fn a_lock_rotation_mate_row_round_trips_at_minor_seventy_seven() {
    let bytes = write_bytes(&snapshot_with_mate(Some(lock_rotation_row())));
    assert_eq!(minor_of(&bytes), 77);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_mate_alignment());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "lock_rotation");
    assert_eq!(rows[0]["value"], Value::from(30.0));
}

#[test]
fn an_ordinary_mate_row_keeps_the_mates_tier() {
    let row = serde_json::json!({
        "kind": "parallel",
        "components": [30, 31],
    });
    let bytes = write_bytes(&snapshot_with_mate(Some(row)));
    assert_eq!(minor_of(&bytes), 37);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_mate_alignment());
    assert!(loaded
        .snapshot
        .tables
        .get(TableKind::Mates)
        .is_some_and(|rows| rows.len() == 1));
}

#[test]
fn a_lower_minor_archive_with_a_flipped_or_lock_rotation_row_is_refused() {
    for row in [flipped_row(), lock_rotation_row()] {
        let bytes = with_minor(&write_bytes(&snapshot_with_mate(Some(row))), 76);
        let mut source = MemorySource::new(bytes);
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a minor-76 archive carrying mate alignment is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}

#[test]
fn a_minor_seventy_six_archive_without_alignment_still_opens_and_a_newer_minor_is_refused() {
    let plain = write_bytes(&snapshot_with_mate(None));
    let loaded = read_bytes(&with_minor(&plain, 76));
    assert!(!loaded.snapshot.has_mate_alignment());

    let newer = with_minor(&plain, u64::from(cad_domain::ymodel::FORMAT_MINOR) + 1);
    let mut source = MemorySource::new(newer);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a newer minor is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}
