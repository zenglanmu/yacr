//! The persisted `DRAWVIEW` rotation table tier (`.ymodel` minor 99): a
//! snapshot with rotation rows is stamped 99, an ordinary document stays at 4,
//! the rows round-trip unchanged, a minor-98 archive carrying the table is
//! refused instead of silently dropping the rotations, a minor-98 archive
//! without it still opens, and an older fixture without the table still opens.

mod common;

use std::io::{Cursor, Read};

use serde_json::{json, Value};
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
        variables: json!({}),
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

fn rotation(layout: u64, layer: u64, degrees: f64, center: [f64; 2]) -> Value {
    json!({
        "layout": layout,
        "layer": layer,
        "degrees": degrees,
        "center": center,
    })
}

fn snapshot(rows: Vec<Value>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    document
        .tables
        .set(TableKind::DrawingViewRotations, rows);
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
fn a_document_with_view_rotations_is_minor_ninety_nine() {
    let rows = vec![
        rotation(1, 7, 30.0, [1.5, -2.5]),
        rotation(2, 1, 90.0, [5.0, 0.0]),
        rotation(2, 3, -45.0, [0.0, 10.0]),
    ];
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 99);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_drawing_view_rotations());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::DrawingViewRotations)
        .expect("rotation rows");
    assert_eq!(stored, rows.as_slice());
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_drawing_view_rotations());
    assert!(loaded
        .snapshot
        .tables
        .get(TableKind::DrawingViewRotations)
        .is_none());
}

#[test]
fn an_empty_rotation_table_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(Vec::new()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_drawing_view_rotations());
}

#[test]
fn a_minor_ninety_eight_archive_with_view_rotations_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(vec![rotation(1, 7, 90.0, [5.0, 0.0])])),
        98,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-98 archive carrying view rotations is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("drawing-view-rotations.json"),
        "the refusal names the table: {message}"
    );
    assert!(
        message.contains("99"),
        "the refusal names the minor-99 tier: {message}"
    );
    assert!(
        message.contains("DRAWVIEW"),
        "the refusal names the dropped rotations: {message}"
    );
}

#[test]
fn a_minor_ninety_eight_archive_without_view_rotations_still_opens() {
    let bytes = with_minor(&write_bytes(&empty_snapshot()), 98);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_drawing_view_rotations());
}

#[test]
fn an_older_drawing_fixture_without_the_table_still_opens() {
    let bytes = include_bytes!(
        "../../../docs/evidence/mechanical-ui-r96-2026-12-26/drawing-mechanical.ymodel"
    );
    let mut source = MemorySource::new(bytes.to_vec());
    let loaded = ZipDocumentStore::new()
        .read(&mut source)
        .expect("the older fixture opens");
    assert!(!loaded.snapshot.has_drawing_view_rotations());
    assert!(loaded
        .snapshot
        .tables
        .get(TableKind::DrawingViewRotations)
        .is_none());
}
