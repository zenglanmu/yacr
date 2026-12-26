//! The editable drawing BOM tier (`.ymodel` minor 39): a document with
//! `tables/drawing-bom.json` is stamped 39, an ordinary document keeps its
//! lower minor, and the opaque rows round-trip byte-faithfully.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{ChangeScope, DocumentSnapshot, DocumentStore, MemorySink, MemorySource, TableKind};
use cad_domain::ymodel::{DocumentHeader, IdCounters};
use cad_domain::{DatabaseId, DocumentIdentity, Revision, Unit, UnitContext};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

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

fn snapshot(with_bom: bool) -> DocumentSnapshot {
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
    if with_bom {
        document.tables.set(
            TableKind::DrawingBom,
            vec![serde_json::json!({
                "sheet": 1,
                "item": 1,
                "part": "PART_A",
                "quantity": 5
            })],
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

#[test]
fn a_document_with_drawing_bom_is_minor_thirty_nine() {
    let bytes = write_bytes(&snapshot(true));
    assert_eq!(manifest(&bytes)["format"]["minor"], 39);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert_eq!(
        loaded.snapshot.tables.get(TableKind::DrawingBom).unwrap()[0]["part"],
        "PART_A"
    );
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&snapshot(false));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
}

fn snapshot_with_template() -> DocumentSnapshot {
    let mut document = snapshot(true);
    document.tables.set(
        TableKind::DrawingBomTemplate,
        vec![serde_json::json!({
            "sheet": 1,
            "headers": ["ITEM", "PART NAME", "QTY"],
            "widths": [20.0, 95.0, 30.0],
            "text_height": 4.5
        })],
    );
    document
}

#[test]
fn a_document_with_a_bom_template_is_minor_forty() {
    let bytes = write_bytes(&snapshot_with_template());
    assert_eq!(manifest(&bytes)["format"]["minor"], 40);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::DrawingBomTemplate)
        .expect("template row")[0];
    assert_eq!(row["headers"][1], "PART NAME");
    assert_eq!(row["text_height"], 4.5);
}

#[test]
fn a_document_with_extra_bom_columns_is_minor_forty_one() {
    let mut document = snapshot_with_template();
    document.tables.set(
        TableKind::DrawingBomColumns,
        vec![serde_json::json!({ "key": "MATERIAL", "header": "MATERIAL" })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 41);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::DrawingBomColumns)
        .expect("column row")[0];
    assert_eq!(row["key"], "MATERIAL");
}

#[test]
fn a_document_with_a_bom_rollup_is_minor_forty_three() {
    let mut document = snapshot_with_template();
    document.tables.set(
        TableKind::BomRollup,
        vec![serde_json::json!({
            "sheet": 2,
            "sources": [1],
            "rows": [{
                "item": 1,
                "part": "PART_A",
                "quantity": 3,
                "values": { "WEIGHT": "2.5" }
            }]
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 43);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::BomRollup)
        .expect("roll-up row")[0];
    assert_eq!(row["rows"][0]["quantity"], 3);
    // The optional row `values` map travels through the archive unchanged; it
    // is a table-row field (no format-minor bump beyond 43).
    assert_eq!(row["rows"][0]["values"]["WEIGHT"], "2.5");
}

#[test]
fn a_document_with_derived_bom_columns_is_minor_fifty() {
    let mut document = snapshot_with_template();
    document.tables.set(
        TableKind::DrawingBomDerived,
        vec![serde_json::json!({ "key": "TOTAL", "header": "TOTAL", "source": "MATERIAL" })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 50);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::DrawingBomDerived)
        .expect("derived row")[0];
    assert_eq!(row["source"], "MATERIAL");
}

#[test]
fn a_document_with_named_bom_templates_is_minor_fifty_four() {
    let mut document = snapshot_with_template();
    document.tables.set(
        TableKind::BomTemplates,
        vec![serde_json::json!({
            "name": "WELD-STD",
            "headers": ["ITEM", "PART NAME", "QTY"],
            "widths": [24.0, 103.0, 25.0],
            "extra_widths": {},
            "text_height": 4.0
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 54);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::BomTemplates)
        .expect("template row")[0];
    assert_eq!(row["name"], "WELD-STD");
}
