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

fn detail_template_rows() -> Vec<Value> {
    let mut rows = template_rows();
    rows[0]["detail_level"] = json!("fine");
    rows[1]["detail_level"] = json!("coarse");
    rows
}

fn filter_template_rows() -> Vec<Value> {
    let mut rows = template_rows();
    rows[0]["filters"] = json!(["Alpha", "Zeta"]);
    rows[1]["filters"] = json!([]);
    rows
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
    vec![json!({ "key": "A1", "text": "Wall" })]
}

#[test]
fn a_document_with_view_templates_is_minor_one_hundred_six() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 128);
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

#[test]
fn a_document_with_view_template_detail_is_minor_one_hundred_twelve() {
    let rows = detail_template_rows();
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 112);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_view_templates());
    assert!(loaded.snapshot.has_view_template_detail_level());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows");
    assert_eq!(stored, rows.as_slice());
    assert_eq!(stored[0]["detail_level"], json!("fine"));
    assert_eq!(stored[1]["detail_level"], json!("coarse"));
}

#[test]
fn a_document_with_older_tables_and_view_template_detail_is_minor_one_hundred_twelve() {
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
        .set(TableKind::ViewTemplates, detail_template_rows());
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 112);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_global_parameters());
    assert!(loaded.snapshot.has_view_filter_params());
    assert!(loaded.snapshot.has_keynote_library());
    assert!(loaded.snapshot.has_view_template_detail_level());
}

#[test]
fn a_document_with_only_old_view_template_rows_keeps_minor_one_hundred_six() {
    let bytes = write_bytes(&snapshot(template_rows()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 106);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_view_templates());
    assert!(!loaded.snapshot.has_view_template_detail_level());
    assert!(!loaded.snapshot.has_view_template_filters());
}

#[test]
fn a_document_with_view_template_filters_is_minor_one_hundred_thirteen() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 128);
    let rows = filter_template_rows();
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 113);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_view_templates());
    assert!(loaded.snapshot.has_view_template_filters());
    assert!(!loaded.snapshot.has_view_template_detail_level());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::ViewTemplates)
        .expect("view template rows");
    assert_eq!(stored, rows.as_slice());
    assert_eq!(stored[0]["filters"], json!(["Alpha", "Zeta"]));
    assert_eq!(stored[1]["filters"], json!([]));
}

#[test]
fn detail_rows_without_filters_still_keep_minor_one_hundred_twelve() {
    let bytes = write_bytes(&snapshot(detail_template_rows()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 112);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_view_template_detail_level());
    assert!(!loaded.snapshot.has_view_template_filters());
}

#[test]
fn a_document_with_older_tables_and_view_template_filters_is_minor_one_hundred_thirteen() {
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
    let mut rows = filter_template_rows();
    rows[0]["detail_level"] = json!("fine");
    document.tables.set(TableKind::ViewTemplates, rows);
    let bytes = write_bytes(&document);
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        113,
        "filters sit on the top tier above detail(112)/keynote(111)/view-filter params(110)/\
         global params(109)"
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_global_parameters());
    assert!(loaded.snapshot.has_view_filter_params());
    assert!(loaded.snapshot.has_keynote_library());
    assert!(loaded.snapshot.has_view_template_detail_level());
    assert!(loaded.snapshot.has_view_template_filters());
}

#[test]
fn a_minor_one_hundred_twelve_archive_with_view_template_filters_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(filter_template_rows())), 112);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-112 archive carrying filters is refused");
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
        message.contains("113"),
        "the refusal names the minor-113 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_eleven_archive_with_view_template_filters_reports_one_hundred_thirteen() {
    let mut rows = filter_template_rows();
    rows[0]["detail_level"] = json!("fine");
    let bytes = with_minor(&write_bytes(&snapshot(rows)), 111);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a pre-113 archive carrying filters is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("view-templates.json") && message.contains("113"),
        "the filters gate runs first and names the minor-113 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_twelve_archive_with_old_or_detail_view_template_rows_still_opens() {
    let old = with_minor(&write_bytes(&snapshot(template_rows())), 112);
    let mut source = MemorySource::new(old);
    let loaded = ZipDocumentStore::new()
        .read(&mut source)
        .expect("old rows at 112 open");
    assert!(loaded.snapshot.has_view_templates());
    assert!(!loaded.snapshot.has_view_template_detail_level());
    assert!(!loaded.snapshot.has_view_template_filters());

    let detail = with_minor(&write_bytes(&snapshot(detail_template_rows())), 112);
    let mut source = MemorySource::new(detail);
    let loaded = ZipDocumentStore::new()
        .read(&mut source)
        .expect("detail rows without filters at 112 open");
    assert!(loaded.snapshot.has_view_template_detail_level());
    assert!(!loaded.snapshot.has_view_template_filters());
}

#[test]
fn a_minor_one_hundred_eleven_archive_with_view_template_detail_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(detail_template_rows())), 111);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-111 archive carrying detail_level is refused");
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
        message.contains("112"),
        "the refusal names the minor-112 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_six_archive_with_view_template_detail_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(detail_template_rows())), 106);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-106 archive carrying detail_level is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("view-templates.json") && message.contains("112"),
        "the refusal names the table and the minor-112 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_eleven_archive_with_old_view_template_rows_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(template_rows())), 111);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_view_templates());
    assert!(!loaded.snapshot.has_view_template_detail_level());
}

#[test]
fn a_minor_one_hundred_six_archive_with_old_view_template_rows_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(template_rows())), 106);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_view_templates());
    assert!(!loaded.snapshot.has_view_template_detail_level());
}
