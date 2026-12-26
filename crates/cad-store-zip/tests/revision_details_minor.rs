//! The drawing revision-detail tier (`.ymodel` minor 84): a revision row with
//! a non-empty `date` or `approved` is stamped 84, a plain revision row keeps
//! minor 80, an ordinary document keeps minor 4, the details round-trip, and a
//! minor-83 archive carrying them is refused instead of silently losing them.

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

/// A one-row revision table; empty `date`/`approved` means the key is omitted.
fn snapshot(date: &str, approved: &str) -> DocumentSnapshot {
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
    let mut row = serde_json::Map::new();
    row.insert("label".into(), Value::from("A"));
    row.insert("description".into(), Value::from("Initial release"));
    if !date.is_empty() {
        row.insert("date".into(), Value::from(date));
    }
    if !approved.is_empty() {
        row.insert("approved".into(), Value::from(approved));
    }
    document
        .tables
        .set(TableKind::DrawingRevisions, vec![Value::Object(row)]);
    document
}

fn empty_snapshot() -> DocumentSnapshot {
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
fn a_revision_row_with_a_date_or_approver_is_minor_eighty_four() {
    for (date, approved) in [
        ("2026-01-15", ""),
        ("", "A. Reviewer"),
        ("2026-01-15", "A. Reviewer"),
    ] {
        let bytes = write_bytes(&snapshot(date, approved));
        assert_eq!(
            manifest(&bytes)["format"]["minor"],
            84,
            "date {date:?}, approved {approved:?}"
        );
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(loaded.snapshot.has_revision_details());
        let rows = loaded
            .snapshot
            .tables
            .get(TableKind::DrawingRevisions)
            .expect("revision rows");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["label"], "A");
        if date.is_empty() {
            assert!(rows[0].get("date").is_none());
        } else {
            assert_eq!(rows[0]["date"], date);
        }
        if approved.is_empty() {
            assert!(rows[0].get("approved").is_none());
        } else {
            assert_eq!(rows[0]["approved"], approved);
        }
    }
}

#[test]
fn revision_rows_without_details_keep_minor_eighty() {
    let bytes = write_bytes(&snapshot("", ""));
    assert_eq!(manifest(&bytes)["format"]["minor"], 80);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_drawing_revisions());
    assert!(!loaded.snapshot.has_revision_details());
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_revision_details());
}

#[test]
fn a_minor_eighty_three_archive_with_revision_details_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot("2026-01-15", "A. Reviewer")), 83);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-83 archive carrying revision details is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_eighty_three_archive_without_details_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot("", "")), 83);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_revision_details());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::DrawingRevisions)
        .expect("revision rows");
    assert_eq!(rows[0]["label"], "A");
    assert_eq!(rows[0]["description"], "Initial release");
}
