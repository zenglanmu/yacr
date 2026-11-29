//! The applied feature-history tier (`.ymodel` minor 38): a document with
//! `tables/feature-history.json` is stamped 38, an ordinary document keeps its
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

fn snapshot(with_history: bool) -> DocumentSnapshot {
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
    if with_history {
        document.tables.set(
            TableKind::FeatureHistory,
            vec![serde_json::json!({
                "order": 0,
                "operation": "extrude",
                "target": 12,
                "inputs": [3, 4],
                "value": 5.0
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
fn a_document_with_feature_history_is_minor_thirty_eight() {
    let bytes = write_bytes(&snapshot(true));
    assert_eq!(manifest(&bytes)["format"]["minor"], 38);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert_eq!(
        loaded
            .snapshot
            .tables
            .get(TableKind::FeatureHistory)
            .unwrap()[0]["target"],
        12
    );
    assert_eq!(
        loaded
            .snapshot
            .tables
            .get(TableKind::FeatureHistory)
            .unwrap()[0]["operation"],
        "extrude"
    );
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&snapshot(false));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
}
