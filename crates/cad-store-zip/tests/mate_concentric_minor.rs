//! The concentric mate tier (`.ymodel` minor 78).
//!
//! A `tables/mates.json` row using the `concentric` kind is stamped 78 and reads
//! back with its cylindrical face keys; an ordinary mates row keeps the
//! minor-37 tier and a flipped/lock-rotation row keeps 77; a minor-77 archive
//! carrying a concentric row is refused rather than silently losing the axis
//! relation.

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

fn concentric_row() -> Value {
    serde_json::json!({
        "kind": "concentric",
        "components": [30, 31],
        "sub_elements": ["brep:face:0/0", "brep:face:0/1"],
    })
}

#[test]
fn a_concentric_mate_row_round_trips_at_minor_seventy_eight() {
    let bytes = write_bytes(&snapshot_with_mate(Some(concentric_row())));
    assert_eq!(minor_of(&bytes), 78);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_mate_concentric());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "concentric");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/1"])
    );
    assert!(rows[0].get("value").is_none());
}

#[test]
fn a_flipped_concentric_row_still_uses_minor_seventy_eight() {
    let mut row = concentric_row();
    row["flipped"] = Value::Bool(true);
    let bytes = write_bytes(&snapshot_with_mate(Some(row)));
    assert_eq!(minor_of(&bytes), 78);
    let loaded = read_bytes(&bytes);
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["flipped"], Value::Bool(true));
}

#[test]
fn ordinary_and_flipped_rows_keep_their_lower_minors() {
    let ordinary = write_bytes(&snapshot_with_mate(Some(serde_json::json!({
        "kind": "parallel",
        "components": [30, 31],
    }))));
    assert_eq!(minor_of(&ordinary), 37);
    assert!(!read_bytes(&ordinary).snapshot.has_mate_concentric());

    let flipped = write_bytes(&snapshot_with_mate(Some(serde_json::json!({
        "kind": "parallel",
        "components": [30, 31],
        "flipped": true,
    }))));
    assert_eq!(minor_of(&flipped), 77);
    assert!(!read_bytes(&flipped).snapshot.has_mate_concentric());
}

#[test]
fn a_minor_seventy_seven_archive_with_a_concentric_row_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot_with_mate(Some(concentric_row()))),
        77,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-77 archive carrying a concentric mate is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_seventy_seven_archive_without_concentric_still_opens() {
    let flipped = write_bytes(&snapshot_with_mate(Some(serde_json::json!({
        "kind": "lock_rotation",
        "components": [30, 31],
        "value": 45.0,
    }))));
    let loaded = read_bytes(&with_minor(&flipped, 77));
    assert!(!loaded.snapshot.has_mate_concentric());
    assert!(loaded.snapshot.has_mate_alignment());
}
