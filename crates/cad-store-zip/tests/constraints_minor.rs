//! The 2D constraint tier (`.ymodel` minor 33): a document with
//! `tables/constraints.json` is stamped 33; an ordinary document keeps its lower
//! minor, and the opaque rows come back byte-faithfully.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{ChangeScope, DocumentSnapshot, DocumentStore, MemorySink, MemorySource, TableKind};
use cad_domain::constraint::ConstraintTable;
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

fn snapshot(with_constraints: bool) -> DocumentSnapshot {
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
    if with_constraints {
        document.tables.set(
            TableKind::Constraints,
            vec![
                serde_json::json!({ "kind": "horizontal", "entities": [1] }),
                serde_json::json!({
                    "kind": "length",
                    "entities": [2],
                    "value": 12.5
                }),
                serde_json::json!({
                    "kind": "angular",
                    "entities": [2, 3],
                    "value": 45.0
                }),
            ],
        );
    }
    document
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write");
    sink.committed_bytes().expect("committed").to_vec()
}

fn minor_of(bytes: &[u8]) -> u64 {
    let mut archive = ZipArchive::new(Cursor::new(bytes.to_vec())).expect("zip");
    let mut file = archive.by_name(MANIFEST_ENTRY).expect("manifest");
    let mut body = Vec::new();
    file.read_to_end(&mut body).expect("manifest body");
    let manifest: Value = serde_json::from_slice(&body).expect("manifest json");
    manifest["format"]["minor"].as_u64().expect("minor")
}

#[test]
fn a_constraint_table_is_written_at_minor_thirty_three_and_reads_back() {
    let bytes = write_bytes(&snapshot(true));
    assert_eq!(minor_of(&bytes), 33, "a relation row is the minor-33 tier");
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_constraints());
    let rows = loaded
        .snapshot
        .tables
        .get(TableKind::Constraints)
        .expect("the constraint table");
    let table = ConstraintTable::from_json(rows).expect("decode");
    assert_eq!(table.rows().len(), 3);
    assert_eq!(table.rows()[0].kind.token(), "horizontal");
    assert_eq!(table.rows()[1].kind.token(), "length");
    assert_eq!(table.rows()[1].entities, vec![2]);
    assert_eq!(table.rows()[1].value, Some(12.5));
    assert_eq!(table.rows()[2].kind.token(), "angular");
    assert_eq!(table.rows()[2].value, Some(45.0));
}

#[test]
fn a_document_without_constraints_keeps_its_lower_minor() {
    let bytes = write_bytes(&snapshot(false));
    assert_eq!(minor_of(&bytes), 4);
}

#[test]
fn an_axis_dimension_row_writes_minor_thirty_four() {
    let mut document = snapshot(false);
    document.tables.set(
        TableKind::Constraints,
        vec![serde_json::json!({
            "kind": "horizontal_distance",
            "entities": [1],
            "value": 9.0
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(minor_of(&bytes), 34, "an axis dimension is minor 34");
}

#[test]
fn an_end_point_coordinate_row_writes_minor_thirty_five() {
    let mut document = snapshot(false);
    document.tables.set(
        TableKind::Constraints,
        vec![serde_json::json!({
            "kind": "coordinate_x_end",
            "entities": [1],
            "value": 30.0
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(minor_of(&bytes), 35, "an end-point coordinate is minor 35");
}

#[test]
fn a_point_coordinate_row_writes_minor_thirty_six() {
    let mut document = snapshot(false);
    document.tables.set(
        TableKind::Constraints,
        vec![serde_json::json!({
            "kind": "coordinate_x_point",
            "entities": [1],
            "value": 7.0
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(minor_of(&bytes), 36, "a POINT coordinate is minor 36");
}

#[test]
fn a_mate_table_writes_minor_thirty_seven() {
    let mut document = snapshot(false);
    document.tables.set(
        TableKind::Mates,
        vec![serde_json::json!({
            "kind": "coincident",
            "components": [1, 2]
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(minor_of(&bytes), 37, "a mate row is minor 37");
}
