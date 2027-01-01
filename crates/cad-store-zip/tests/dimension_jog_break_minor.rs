//! The dimension line-decoration tier (`.ymodel` minor 127): a snapshot
//! carrying a `cad:Dimension` with a `jog` or `breaks` record is stamped 127, a
//! dimension without decorations stays at the lower tier, a minor-126-and-below
//! archive carrying either key is refused as `unsupported_minor` (not silently
//! dropped or decoded as an invalid document), and a lower-minor archive
//! without the records still opens.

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

/// One element payload carrying a `cad:Dimension`; `decoration` is `"none"`,
/// `"jog"` or `"breaks"`.
fn element(decoration: &str) -> Value {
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
    if decoration == "jog" {
        geometry["jog"] = json!({
            "position": [5.0, -5.0, 0.0],
            "height": 2.5
        });
    }
    if decoration == "breaks" {
        geometry["breaks"] = json!([
            {
                "target": "dimension_line",
                "start": [4.5, -5.0, 0.0],
                "end": [5.5, -5.0, 0.0]
            }
        ]);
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

fn dimension_snapshot(decoration: &str) -> DocumentSnapshot {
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
            payload: element(decoration),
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
fn a_dimension_with_jog_or_breaks_is_minor_one_hundred_twenty_seven() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 129);
    for decoration in ["jog", "breaks"] {
        let bytes = write_bytes(&dimension_snapshot(decoration));
        assert_eq!(
            manifest(&bytes)["format"]["minor"],
            127,
            "a dimension {decoration} record must be stamped 127"
        );
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(loaded.snapshot.has_dimension_line_decorations());
        let stored = loaded
            .snapshot
            .shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .next()
            .expect("one element");
        assert!(
            stored.payload["geometry"].get(decoration).is_some(),
            "the {decoration} record survives the write"
        );
    }
}

#[test]
fn a_dimension_without_decorations_keeps_the_lower_tier() {
    let bytes = write_bytes(&dimension_snapshot("none"));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_dimension_line_decorations());
}

#[test]
fn a_lower_minor_archive_with_a_decoration_record_is_refused() {
    for decoration in ["jog", "breaks"] {
        let bytes = write_bytes(&dimension_snapshot(decoration));
        for minor in [125_u64, 126_u64] {
            let mut source = MemorySource::new(with_minor(&bytes, minor));
            let error = ZipDocumentStore::new()
                .read(&mut source)
                .expect_err("a pre-127 archive carrying a decoration record is refused");
            assert_eq!(
                error.marker,
                cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
                "minor {minor} {decoration}: {error}"
            );
            let message = format!("{error}");
            assert!(
                message.contains("127"),
                "the refusal names the minor-127 tier: {message}"
            );
            assert!(
                message.contains("jog") || message.contains("breaks"),
                "the refusal names the record: {message}"
            );
        }
    }
}

#[test]
fn a_lower_minor_archive_without_decorations_still_opens() {
    let bytes = write_bytes(&dimension_snapshot("none"));
    for minor in [125_u64, 126_u64] {
        let mut source = MemorySource::new(with_minor(&bytes, minor));
        let loaded = ZipDocumentStore::new()
            .read(&mut source)
            .expect("a lower-minor archive with only plain dimensions opens");
        assert!(!loaded.snapshot.has_dimension_line_decorations());
    }
}
