//! The drawing revision-row tier (`.ymodel` minor 80): a document with
//! `tables/drawing-revisions.json` is stamped 80, an ordinary document keeps
//! its lower minor, the rows round-trip faithfully and a minor-79 archive
//! carrying the table is refused instead of silently losing the rows.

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

fn snapshot(with_revisions: bool) -> DocumentSnapshot {
    let mut document = DocumentSnapshot {
        header: header(),
        revision: Revision(1),
        models: Vec::new(),
        shards: Vec::new(),
        tables: Default::default(),
        textures: Default::default(),
        resources: Default::default(),
        resource_names: Default::default(),
        resource_sources: Default::default(),
    };
    if with_revisions {
        document.tables.set(
            TableKind::DrawingRevisions,
            vec![
                serde_json::json!({ "label": "A", "description": "Initial release" }),
                serde_json::json!({ "label": "B", "description": "Tightened tolerance" }),
            ],
        );
    }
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
fn a_document_with_drawing_revisions_is_minor_eighty() {
    let bytes = write_bytes(&snapshot(true));
    assert_eq!(manifest(&bytes)["format"]["minor"], 80);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_drawing_revisions());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::DrawingRevisions)
        .expect("revision rows");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["label"], "A");
    assert_eq!(rows[0]["description"], "Initial release");
    assert_eq!(rows[1]["label"], "B");
    assert_eq!(rows[1]["description"], "Tightened tolerance");
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&snapshot(false));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
}

#[test]
fn a_minor_seventy_nine_archive_with_drawing_revisions_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(true)), 79);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-79 archive carrying drawing revisions is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_seventy_nine_archive_without_drawing_revisions_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(false)), 79);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_drawing_revisions());
}
