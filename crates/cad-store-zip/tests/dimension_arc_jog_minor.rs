//! The arc-length / jogged large-radius dimension-kind tier (`.ymodel` minor
//! 121; minor 120 is reserved by the parallel fields lane): a snapshot carrying
//! `cad:Dimension` with definition kind `arc_length` or `large_radial` is
//! stamped 121, an ordinary document stays at the lower tier, a minor-119/120
//! archive carrying either kind is refused as `unsupported_minor` (not decoded
//! as an invalid document), and a lower-minor archive without the new kinds
//! still opens.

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

/// One element payload carrying a `cad:Dimension` with `kind` as its
/// definition kind token (`linear`, `arc_length`, `large_radial`).
fn element(kind: &str) -> Value {
    json!({
        "class": "cad:Element",
        "id": EntityId(1).persistent().raw(),
        "type_key": "AcDbDimension",
        "space": {"kind": "model"},
        "layer": 1,
        "source_handle": null,
        "invisible": false,
        "render_attributes": null,
        "geometry": {
            "class": "cad:Dimension",
            "definition": {
                "kind": { "kind": kind },
                "points": { "kind": kind },
                "text_middle": [0.0, 0.0, 0.0],
                "text_rotation": 0.0,
                "normal": [0.0, 0.0, 1.0]
            }
        }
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
fn a_document_with_arc_or_jogged_dimension_is_minor_one_hundred_twenty_one() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 129);
    for kind in ["arc_length", "large_radial"] {
        let bytes = write_bytes(&dimension_snapshot(kind));
        assert_eq!(
            manifest(&bytes)["format"]["minor"],
            121,
            "{kind} dimension kind must be stamped 121"
        );
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(loaded.snapshot.has_arc_jogged_dimension(), "{kind}");
        let stored = loaded
            .snapshot
            .shards
            .iter()
            .flat_map(|shard| &shard.elements)
            .next()
            .expect("one element");
        assert_eq!(
            stored.payload["geometry"]["definition"]["kind"]["kind"],
            json!(kind)
        );
    }
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&empty_snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_arc_jogged_dimension());
}

#[test]
fn a_minor_119_or_120_archive_with_a_new_dimension_kind_is_refused() {
    for kind in ["arc_length", "large_radial"] {
        for minor in [119_u64, 120_u64] {
            let bytes = with_minor(&write_bytes(&dimension_snapshot(kind)), minor);
            let mut source = MemorySource::new(bytes);
            let error = ZipDocumentStore::new()
                .read(&mut source)
                .expect_err("a pre-121 archive carrying a new dimension kind is refused");
            assert_eq!(
                error.marker,
                cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
                "{kind} at minor {minor}: {error}"
            );
            let message = format!("{error}");
            assert!(
                message.contains("121"),
                "the refusal names the minor-121 tier: {message}"
            );
            assert!(
                message.contains("dimension kind"),
                "the refusal names the dimension kind: {message}"
            );
            assert!(
                message.contains(kind),
                "the refusal names the offending kind token: {message}"
            );
        }
    }
}

#[test]
fn a_lower_minor_archive_without_the_new_dimension_kinds_still_opens() {
    let bytes = write_bytes(&dimension_snapshot("linear"));
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        4,
        "a regular dimension keeps its lower tier"
    );
    for minor in [119_u64, 120_u64] {
        let mut source = MemorySource::new(with_minor(&bytes, minor));
        let loaded = ZipDocumentStore::new()
            .read(&mut source)
            .expect("a lower-minor archive with only regular dimensions opens");
        assert!(!loaded.snapshot.has_arc_jogged_dimension());
    }
}
