//! The persisted view-filters table tiers (`.ymodel` minor 108 for
//! category-only rows, minor 110 for parameter conditions): a snapshot with
//! category-only view filters is stamped 108, a snapshot with a parameter row
//! is stamped 110, an ordinary document stays at 4, the rows round-trip
//! unchanged, a minor-107 archive carrying the table is refused instead of
//! silently dropping the filters, a minor-109 archive carrying a parameter row
//! is refused, and a minor-108/109 archive with only category-only rows still
//! opens.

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
    document.tables.set(TableKind::ViewFilters, rows);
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

fn filter_rows() -> Vec<Value> {
    vec![
        json!({ "name": "Everything", "category": "*" }),
        json!({ "name": "Walls only", "category": "IfcWall" }),
    ]
}

fn parameter_filter_rows() -> Vec<Value> {
    vec![
        json!({ "name": "Everything", "category": "*" }),
        json!({
            "name": "Fire walls",
            "category": "IfcWall",
            "parameter": "FireRating",
            "value": "2h"
        }),
    ]
}

fn design_options_rows() -> Vec<Value> {
    vec![json!({
        "active": "Option A",
        "options": ["Main Model", "Option A"],
        "assignments": { "42": "Option A" }
    })]
}

#[test]
fn a_document_with_view_filters_is_minor_one_hundred_eight() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 124);
    let rows = filter_rows();
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 108);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_view_filters());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::ViewFilters)
        .expect("view filter rows");
    assert_eq!(stored, rows.as_slice());
    assert_eq!(stored[1]["category"], json!("IfcWall"));
    assert!(!loaded.snapshot.has_view_filter_params());
}

#[test]
fn a_document_with_parameter_view_filters_is_minor_one_hundred_ten() {
    let rows = parameter_filter_rows();
    let bytes = write_bytes(&snapshot(rows.clone()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 110);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_view_filters());
    assert!(loaded.snapshot.has_view_filter_params());
    let stored = loaded
        .snapshot
        .tables
        .get(TableKind::ViewFilters)
        .expect("view filter rows");
    assert_eq!(stored, rows.as_slice());
    assert_eq!(stored[1]["parameter"], json!("FireRating"));
    assert_eq!(stored[1]["value"], json!("2h"));
}

#[test]
fn a_document_with_older_tables_and_parameter_view_filters_is_minor_one_hundred_ten() {
    let mut document = empty_snapshot();
    document
        .tables
        .set(TableKind::DesignOptions, design_options_rows());
    document
        .tables
        .set(TableKind::ViewFilters, parameter_filter_rows());
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 110);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_design_options());
    assert!(loaded.snapshot.has_view_filter_params());
}

#[test]
fn global_parameters_and_parameter_view_filters_are_minor_one_hundred_ten() {
    let mut document = empty_snapshot();
    document.tables.set(
        TableKind::GlobalParameters,
        vec![json!({ "name": "Width", "formula": "2 + 3", "value": 5.0 })],
    );
    document
        .tables
        .set(TableKind::ViewFilters, parameter_filter_rows());
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 110);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_global_parameters());
    assert!(loaded.snapshot.has_view_filter_params());
}

#[test]
fn a_document_with_older_tables_and_view_filters_is_minor_one_hundred_eight() {
    let mut document = empty_snapshot();
    document
        .tables
        .set(TableKind::DesignOptions, design_options_rows());
    document.tables.set(TableKind::ViewFilters, filter_rows());
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 108);
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_view_filters());
    assert!(loaded.snapshot.tables.get(TableKind::ViewFilters).is_none());
}

#[test]
fn an_empty_view_filters_table_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(Vec::new()));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_view_filters());
}

#[test]
fn a_minor_one_hundred_seven_archive_with_view_filters_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(filter_rows())), 107);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-107 archive carrying view filters is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("view-filters.json"),
        "the refusal names the table: {message}"
    );
    assert!(
        message.contains("108"),
        "the refusal names the minor-108 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_seven_archive_without_view_filters_still_opens() {
    let mut document = empty_snapshot();
    document
        .tables
        .set(TableKind::DesignOptions, design_options_rows());
    let bytes = with_minor(&write_bytes(&document), 107);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_view_filters());
    assert!(loaded.snapshot.has_design_options());
}

#[test]
fn a_minor_one_hundred_nine_archive_with_parameter_view_filters_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(parameter_filter_rows())), 109);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-109 archive carrying parameter view filters is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("view-filters.json"),
        "the refusal names the table: {message}"
    );
    assert!(
        message.contains("110"),
        "the refusal names the minor-110 tier: {message}"
    );
}

#[test]
fn minor_one_hundred_eight_and_nine_category_only_view_filters_still_open() {
    for minor in [108, 109] {
        let bytes = with_minor(&write_bytes(&snapshot(filter_rows())), minor);
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new()
            .read(&mut source)
            .unwrap_or_else(|error| {
                panic!("minor-{minor} category-only view filters open: {error}")
            });
        assert!(loaded.snapshot.has_view_filters());
        assert!(!loaded.snapshot.has_view_filter_params());
    }
}
