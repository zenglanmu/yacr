//! The tangent mate tier (`.ymodel` minor 79).
//!
//! A `tables/mates.json` row using the `tangent` kind is stamped 79 and reads
//! back with its cylindrical/planar face keys; an ordinary mates row keeps the
//! minor-37 tier, a flipped/lock-rotation row keeps 77 and a concentric row
//! keeps 78; a minor-78 archive carrying a tangent row is refused rather than
//! silently losing the tangent relation.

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

fn tangent_row() -> Value {
    serde_json::json!({
        "kind": "tangent",
        "components": [30, 31],
        "sub_elements": ["brep:face:0/0", "brep:face:0/1"],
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
fn a_tangent_mate_row_round_trips_at_minor_seventy_nine() {
    let bytes = write_bytes(&snapshot_with_mate(Some(tangent_row())));
    assert_eq!(minor_of(&bytes), 79);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_mate_tangent());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "tangent");
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/1"])
    );
    assert!(rows[0].get("value").is_none());
}

#[test]
fn a_minor_seventy_eight_archive_with_a_tangent_row_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot_with_mate(Some(tangent_row()))), 78);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-78 archive carrying a tangent mate is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn ordinary_concentric_and_flipped_rows_keep_their_lower_minors() {
    let ordinary = write_bytes(&snapshot_with_mate(Some(serde_json::json!({
        "kind": "parallel",
        "components": [30, 31],
    }))));
    assert_eq!(minor_of(&ordinary), 37);
    let ordinary_loaded = read_bytes(&ordinary);
    assert!(!ordinary_loaded.snapshot.has_mate_tangent());
    assert!(!ordinary_loaded.snapshot.has_mate_concentric());

    let flipped = write_bytes(&snapshot_with_mate(Some(serde_json::json!({
        "kind": "parallel",
        "components": [30, 31],
        "flipped": true,
    }))));
    assert_eq!(minor_of(&flipped), 77);
    assert!(!read_bytes(&flipped).snapshot.has_mate_tangent());

    let concentric = write_bytes(&snapshot_with_mate(Some(concentric_row())));
    assert_eq!(minor_of(&concentric), 78);
    let concentric_loaded = read_bytes(&concentric);
    assert!(concentric_loaded.snapshot.has_mate_concentric());
    assert!(!concentric_loaded.snapshot.has_mate_tangent());
}

#[test]
fn a_minor_seventy_eight_archive_without_tangent_still_opens() {
    let concentric = write_bytes(&snapshot_with_mate(Some(concentric_row())));
    let loaded = read_bytes(&with_minor(&concentric, 78));
    assert!(loaded.snapshot.has_mate_concentric());
    assert!(!loaded.snapshot.has_mate_tangent());
}
