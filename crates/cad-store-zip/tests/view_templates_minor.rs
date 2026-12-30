//! The persisted view-templates table tier (`.ymodel` minor 106): a snapshot
//! with view templates is stamped 106, an ordinary document stays at 4, the
//! rows round-trip unchanged, a minor-105 archive carrying the table is refused
//! instead of silently dropping the templates, and a minor-105 archive without
//! it still opens.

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

fn snapshot(rows: Vec<Value>) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    document.tables.set(TableKind::ViewTemplates, rows);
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

fn template_rows() -> Vec<Value> {
    vec![
        json!({
            "name": "Plan 1:100",
            "visual_style": "SHADED",
            "shadows_enabled": true,
            "shadows_cast": false,
            "scale": "1:100",
            "view_range": {
                "top": 2400.0,
                "cut": 1200.0,
                "bottom": 0.0,
                "depth": -1200.0,
                "crop": { "min_x": -500.0, "min_y": -500.0, "max_x": 500.0, "max_y": 500.0 }
            }
        }),
        json!({
            "name": "Wire",
            "visual_style": "WIREFRAME",
            "shadows_enabled": false,
            "shadows_cast": true,
            "scale": null,
            "view_range": null
        }),
    ]
}

#[test]
fn a_document_with_view_templates_is_minor_one_hundred_six() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 108);
    let rows = template_rows();
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 106);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_view_templates());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows");
    assert_eq!(stored, rows.as_slice());
    assert_eq!(
        stored[0]["view_range"]["crop"],
        json!({ "min_x": -500.0, "min_y": -500.0, "max_x": 500.0, "max_y": 500.0 })
    );
}

#[test]
fn a_document_with_worksets_and_view_templates_is_minor_one_hundred_six() {
    let mut document = empty_snapshot();
    document.tables.set(
        TableKind::Worksets,
        vec![json!({
            "active": "Main Model",
            "worksets": ["Main Model"],
            "assignments": {},
            "synced_revision": 0
        })],
    );
    document
        .tables
        .set(TableKind::ViewTemplates, template_rows());
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 106);
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_view_templates());
    assert!(loaded
        .snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .is_none());
}

#[test]
fn an_empty_view_templates_table_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(Vec::new()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_view_templates());
}

#[test]
fn a_minor_one_hundred_five_archive_with_view_templates_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(template_rows())), 105);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-105 archive carrying view templates is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("view-templates.json"),
        "the refusal names the table: {message}"
    );
    assert!(
        message.contains("106"),
        "the refusal names the minor-106 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_five_archive_without_view_templates_still_opens() {
    let mut document = empty_snapshot();
    document.tables.set(
        TableKind::Worksets,
        vec![json!({
            "active": "Main Model",
            "worksets": ["Main Model"],
            "assignments": {},
            "synced_revision": 0
        })],
    );
    let bytes = with_minor(&write_bytes(&document), 105);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_view_templates());
    assert!(loaded.snapshot.has_worksets());
}
