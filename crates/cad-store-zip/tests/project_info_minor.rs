//! The persisted project-information table tier (`.ymodel` minor 114): a
//! snapshot with project information is stamped 114, an ordinary document
//! stays at 4, the object row round-trips unchanged, a minor-113 archive
//! carrying the table is refused instead of silently dropping the project
//! information, and a minor-113 archive without it still opens.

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
    document.tables.set(TableKind::ProjectInfo, rows);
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

fn project_info_rows() -> Vec<Value> {
    vec![json!({
        "name": "Tower",
        "number": "A-100",
        "client": "Acme",
        "address": "1 Main St",
        "status": "Construction",
        "issue_date": "2026-12-30",
        "author": "Jane Doe"
    })]
}

fn global_parameter_rows() -> Vec<Value> {
    vec![json!({ "name": "Width", "formula": "2 + 3", "value": 5.0 })]
}

fn parameter_view_filter_rows() -> Vec<Value> {
    vec![json!({
        "name": "Fire walls",
        "category": "IfcWall",
        "parameter": "FireRating",
        "value": "2h"
    })]
}

fn library_rows() -> Vec<Value> {
    vec![
        json!({ "key": "A1", "text": "Wall" }),
        json!({ "key": "A2", "text": "Load Bearing Wall" }),
    ]
}

fn template_rows() -> Vec<Value> {
    vec![json!({
        "name": "Plan 1:100",
        "visual_style": "SHADED",
        "shadows_enabled": true,
        "shadows_cast": false,
        "scale": "1:100",
        "detail_level": "fine",
        "filters": ["Alpha", "Zeta"],
        "view_range": {
            "top": 2400.0,
            "cut": 1200.0,
            "bottom": 0.0,
            "depth": -1200.0,
            "crop": { "min_x": -500.0, "min_y": -500.0, "max_x": 500.0, "max_y": 500.0 }
        }
    })]
}

#[test]
fn a_document_with_project_info_is_minor_one_hundred_fourteen() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 123);
    let rows = project_info_rows();
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 114);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_project_info());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::ProjectInfo)
        .expect("project information rows");
    assert_eq!(stored, rows.as_slice());
    assert_eq!(stored[0]["name"], json!("Tower"));
    assert_eq!(stored[0]["issue_date"], json!("2026-12-30"));
}

#[test]
fn a_document_with_older_tables_and_project_info_is_minor_one_hundred_fourteen() {
    let mut document = empty_snapshot();
    document
        .tables
        .set(TableKind::GlobalParameters, global_parameter_rows());
    document
        .tables
        .set(TableKind::ViewFilters, parameter_view_filter_rows());
    document
        .tables
        .set(TableKind::KeynoteLibrary, library_rows());
    document
        .tables
        .set(TableKind::ViewTemplates, template_rows());
    document
        .tables
        .set(TableKind::ProjectInfo, project_info_rows());
    let bytes = write_bytes(&document);
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        114,
        "project information (114) sits above view-template filters (113), detail (112), \
         keynote (111), view-filter params (110) and global params (109)"
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_global_parameters());
    assert!(loaded.snapshot.has_view_filter_params());
    assert!(loaded.snapshot.has_keynote_library());
    assert!(loaded.snapshot.has_view_template_filters());
    assert!(loaded.snapshot.has_project_info());
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_project_info());
    assert!(loaded.snapshot.tables.get(TableKind::ProjectInfo).is_none());
}

#[test]
fn an_empty_project_info_table_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(Vec::new()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_project_info());

    let bytes = write_bytes(&snapshot(vec![json!({})]));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_project_info());
}

#[test]
fn a_minor_one_hundred_thirteen_archive_with_project_info_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(project_info_rows())), 113);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-113 archive carrying project information is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("project-info.json"),
        "the refusal names the table: {message}"
    );
    assert!(
        message.contains("114"),
        "the refusal names the minor-114 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_thirteen_archive_without_project_info_still_opens() {
    let mut document = empty_snapshot();
    document
        .tables
        .set(TableKind::GlobalParameters, global_parameter_rows());
    document
        .tables
        .set(TableKind::ViewTemplates, template_rows());
    let bytes = with_minor(&write_bytes(&document), 113);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_project_info());
    assert!(loaded.snapshot.has_global_parameters());
    assert!(loaded.snapshot.has_view_template_filters());
}

#[test]
fn project_info_gate_reports_minor_one_hundred_fourteen_before_older_keys() {
    let mut document = empty_snapshot();
    document
        .tables
        .set(TableKind::ViewTemplates, template_rows());
    document
        .tables
        .set(TableKind::ProjectInfo, project_info_rows());
    let bytes = with_minor(&write_bytes(&document), 112);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a pre-114 archive carrying project information is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("project-info.json") && message.contains("114"),
        "the project-info gate runs first and names the minor-114 tier: {message}"
    );
}
