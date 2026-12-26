//! The symmetric mate tier (`.ymodel` minor 83).
//!
//! A `tables/mates.json` row using the `symmetric` kind is stamped 83 and
//! reads back with its three planar face keys and owner bodies; an ordinary
//! mates row keeps the minor-37 tier, a tangent row keeps 79; a minor-82
//! archive carrying a symmetric row is refused rather than silently losing the
//! mirrored-face relation, and one without it still opens at 82.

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

fn symmetric_row() -> Value {
    serde_json::json!({
        "kind": "symmetric",
        "components": [30, 31, 32],
        "sub_elements": ["brep:face:0/0", "brep:face:0/1", "brep:face:0/2"],
    })
}

fn tangent_row() -> Value {
    serde_json::json!({
        "kind": "tangent",
        "components": [30, 31],
        "sub_elements": ["brep:face:0/0", "brep:face:0/1"],
    })
}

#[test]
fn a_symmetric_mate_row_round_trips_at_minor_eighty_three() {
    let bytes = write_bytes(&snapshot_with_mate(Some(symmetric_row())));
    assert_eq!(minor_of(&bytes), 83);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_mate_symmetric());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Mates)
        .expect("mates table");
    assert_eq!(rows[0]["kind"], "symmetric");
    assert_eq!(rows[0]["components"], serde_json::json!([30, 31, 32]));
    assert_eq!(
        rows[0]["sub_elements"],
        serde_json::json!(["brep:face:0/0", "brep:face:0/1", "brep:face:0/2"])
    );
    assert!(rows[0].get("value").is_none());
    assert!(rows[0].get("flipped").is_none());
}

#[test]
fn a_minor_eighty_two_archive_with_a_symmetric_row_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot_with_mate(Some(symmetric_row()))), 82);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-82 archive carrying a symmetric mate is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn ordinary_and_tangent_rows_keep_their_lower_minors() {
    let ordinary = write_bytes(&snapshot_with_mate(Some(serde_json::json!({
        "kind": "parallel",
        "components": [30, 31],
    }))));
    assert_eq!(minor_of(&ordinary), 37);
    let ordinary_loaded = read_bytes(&ordinary);
    assert!(!ordinary_loaded.snapshot.has_mate_symmetric());
    assert!(!ordinary_loaded.snapshot.has_mate_tangent());

    let tangent = write_bytes(&snapshot_with_mate(Some(tangent_row())));
    assert_eq!(minor_of(&tangent), 79);
    let tangent_loaded = read_bytes(&tangent);
    assert!(tangent_loaded.snapshot.has_mate_tangent());
    assert!(!tangent_loaded.snapshot.has_mate_symmetric());
}

#[test]
fn a_minor_eighty_two_archive_without_symmetric_still_opens() {
    let tangent = write_bytes(&snapshot_with_mate(Some(tangent_row())));
    let loaded = read_bytes(&with_minor(&tangent, 82));
    assert!(loaded.snapshot.has_mate_tangent());
    assert!(!loaded.snapshot.has_mate_symmetric());
}
