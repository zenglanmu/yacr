//! The bounded associative-dimension tier (`.ymodel` minor 124; `123` is the
//! parallel dimension-text lane): a snapshot carrying `cad:Dimension` with an
//! `assoc` record is stamped 124, an ordinary dimension stays at the lower
//! tier, a minor-122/123 archive carrying the record is refused as
//! `unsupported_minor` (not silently dropped or decoded as an invalid
//! document), and a lower-minor archive without the record still opens.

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

/// One element payload carrying a `cad:Dimension`; `assoc` adds the bounded
/// association record (source entity 2, `center_radius` anchor).
fn element(assoc: bool) -> Value {
    let mut geometry = json!({
        "class": "cad:Dimension",
        "definition": {
            "kind": { "kind": "radius" },
            "points": { "kind": "radial" },
            "text_middle": [0.0, 0.0, 0.0],
            "text_rotation": 0.0,
            "normal": [0.0, 0.0, 1.0]
        }
    });
    if assoc {
        geometry["assoc"] = json!({
            "source": EntityId(2).persistent().raw(),
            "anchor": "center_radius"
        });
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

fn dimension_snapshot(assoc: bool) -> DocumentSnapshot {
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
            payload: element(assoc),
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
fn an_associative_dimension_is_minor_one_hundred_twenty_four() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 128);
    let bytes = write_bytes(&dimension_snapshot(true));
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        124,
        "an associated dimension must be stamped 124"
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_associative_dimension());
    let stored = loaded
        .snapshot
        .shards
        .iter()
        .flat_map(|shard| &shard.elements)
        .next()
        .expect("one element");
    assert_eq!(
        stored.payload["geometry"]["assoc"]["anchor"],
        json!("center_radius"),
        "the assoc record survives the write"
    );
    assert_eq!(
        stored.payload["geometry"]["assoc"]["source"],
        json!(EntityId(2).persistent().raw())
    );
}

#[test]
fn a_non_associative_dimension_keeps_the_lower_tier() {
    let bytes = write_bytes(&dimension_snapshot(false));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_associative_dimension());
}

#[test]
fn a_minor_122_or_123_archive_with_an_assoc_record_is_refused() {
    let bytes = write_bytes(&dimension_snapshot(true));
    for minor in [122_u64, 123_u64] {
        let mut source = MemorySource::new(with_minor(&bytes, minor));
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a pre-124 archive carrying an assoc record is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "minor {minor}: {error}"
        );
        let message = format!("{error}");
        assert!(
            message.contains("124"),
            "the refusal names the minor-124 tier: {message}"
        );
        assert!(
            message.contains("assoc"),
            "the refusal names the record: {message}"
        );
    }
}

#[test]
fn a_lower_minor_archive_without_the_assoc_record_still_opens() {
    let bytes = write_bytes(&dimension_snapshot(false));
    for minor in [122_u64, 123_u64] {
        let mut source = MemorySource::new(with_minor(&bytes, minor));
        let loaded = ZipDocumentStore::new()
            .read(&mut source)
            .expect("a lower-minor archive with only non-associative dimensions opens");
        assert!(!loaded.snapshot.has_associative_dimension());
    }
}
