//! The associative `DIMBREAK` gap-source tier (`.ymodel` minor 131): a snapshot
//! carrying a `cad:Dimension` whose `breaks` row records crossing `sources` is
//! stamped 131, a dimension with only static gaps (no `sources`) keeps its
//! lower minor (127), a minor-130-and-below archive carrying a source list is
//! refused as `unsupported_minor` (not silently decoded as an invalid document
//! or with the source link dropped), and a lower-minor archive without the
//! source list still opens.

mod common;

use std::io::{Cursor, Read};

use serde_json::{json, Value};
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentSnapshot, DocumentStore, ElementSnapshot, MemorySink, MemorySource,
    ModelKind, ModelRecord, ShardSnapshot,
};
use cad_domain::ymodel::{DocumentHeader, IdCounters, ModelKey, PersistentIdOf, Shard};
use cad_domain::{DatabaseId, DocumentIdentity, EntityId, Revision, Unit, UnitContext};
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
            entity: 2,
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

/// One element payload carrying a `cad:Dimension`; `kind` is `"none"`,
/// `"static"` (a break row without `sources`) or `"sources"` (a break row with
/// a crossing source list).
fn element(kind: &str) -> Value {
    let mut geometry = json!({
        "class": "cad:Dimension",
        "definition": {
            "kind": { "kind": "linear", "rotation": 0.0 },
            "points": { "kind": "linear" },
            "text_middle": [0.0, 0.0, 0.0],
            "text_rotation": 0.0,
            "normal": [0.0, 0.0, 1.0]
        }
    });
    if kind != "none" {
        let mut row = json!({
            "target": "dimension_line",
            "start": [4.5, -5.0, 0.0],
            "end": [5.5, -5.0, 0.0]
        });
        if kind == "sources" {
            let source_entity = EntityId(7).persistent().raw();
            row["sources"] = json!([
                { "entity": source_entity, "kind": "line" }
            ]);
        }
        geometry["breaks"] = json!([row]);
    }
    json!({
        "class": "cad:Element",
        "id": EntityId(1).persistent().raw(),
        "type_key": "AcDbDimension",
        "space": {"kind": "model"},
        "layer": 1,
        "source_handle": null,
        "invisible": false,
        "render_attributes": null,
        "geometry": geometry
    })
}

fn dimension_snapshot(kind: &str) -> DocumentSnapshot {
    let mut document = empty_snapshot();
    document.models = vec![ModelRecord {
        key: ModelKey::ModelSpace,
        kind: ModelKind::ModelSpace,
        name: None,
        owner: None,
    }];
    document.shards = vec![ShardSnapshot {
        model: ModelKey::ModelSpace,
        shard: Shard(0),
        elements: vec![ElementSnapshot {
            id: EntityId(1),
            payload: element(kind),
        }],
    }];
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
fn a_dimension_break_with_sources_is_minor_one_hundred_thirty_one() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 132);
    let bytes = write_bytes(&dimension_snapshot("sources"));
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        131,
        "a break row recording crossing sources must be stamped 131"
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_dimension_break_sources());
    assert!(loaded.snapshot.has_dimension_line_decorations());
    let stored = loaded
        .snapshot
        .shards
        .iter()
        .flat_map(|shard| &shard.elements)
        .next()
        .expect("one element");
    let sources = &stored.payload["geometry"]["breaks"][0]["sources"];
    assert!(
        sources.is_array(),
        "the source list survives the write: {sources}"
    );
    assert_eq!(sources[0]["kind"], serde_json::json!("line"));
}

#[test]
fn a_dimension_with_only_static_breaks_keeps_the_minor_127_tier() {
    let bytes = write_bytes(&dimension_snapshot("static"));
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        127,
        "a gap row without sources is the minor-127 shape"
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_dimension_break_sources());
    assert!(loaded.snapshot.has_dimension_line_decorations());

    let plain = write_bytes(&dimension_snapshot("none"));
    assert_eq!(manifest(&plain)["format"]["minor"], 4);
}

#[test]
fn a_lower_minor_archive_carrying_break_sources_is_refused() {
    let bytes = write_bytes(&dimension_snapshot("sources"));
    for minor in [127_u64, 130_u64] {
        let mut source = MemorySource::new(with_minor(&bytes, minor));
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a pre-131 archive carrying break sources is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "minor {minor}: {error}"
        );
        let message = format!("{error}");
        assert!(
            message.contains("131"),
            "the refusal names the minor-131 tier: {message}"
        );
        assert!(
            message.contains("sources"),
            "the refusal names the source list: {message}"
        );
    }
}

#[test]
fn a_lower_minor_archive_without_break_sources_still_opens() {
    let static_bytes = write_bytes(&dimension_snapshot("static"));
    let plain_bytes = write_bytes(&dimension_snapshot("none"));
    for (bytes, expect_static) in [(static_bytes, true), (plain_bytes, false)] {
        for minor in [127_u64, 130_u64] {
            let mut source = MemorySource::new(with_minor(&bytes, minor));
            let loaded = ZipDocumentStore::new()
                .read(&mut source)
                .expect("a lower-minor archive without break sources opens");
            assert!(!loaded.snapshot.has_dimension_break_sources());
            assert_eq!(
                loaded.snapshot.has_dimension_line_decorations(),
                expect_static,
                "minor {minor}"
            );
        }
    }
}
