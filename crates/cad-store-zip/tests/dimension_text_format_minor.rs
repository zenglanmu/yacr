//! The per-dimension text-format snapshot tier (`.ymodel` minor 123).
//!
//! A `cad:Dimension` whose `style` carries the sparse `text_format` object is
//! stamped 123 and reads back with the key; an ordinary dimension keeps its
//! lower minor; a lower-minor archive carrying the key is refused as
//! `unsupported_minor` instead of being decoded as an invalid document or
//! silently dropping the tolerance/alternate/angular values.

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

/// One element payload carrying a `cad:Dimension`; `text_format` adds the
/// minor-123 `style.text_format` snapshot key.
fn element(text_format: bool) -> Value {
    let style = if text_format {
        json!({"text_format": {}})
    } else {
        json!({})
    };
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
            "style": style
        }
    })
}

fn snapshot(text_format: bool) -> DocumentSnapshot {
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
            payload: element(text_format),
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
fn a_dimension_with_a_text_format_snapshot_is_minor_one_hundred_twenty_three() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 126);
    let bytes = write_bytes(&snapshot(true));
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        123,
        "a dimension text-format snapshot must be stamped 123"
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_dimension_text_format());
    let stored = loaded
        .snapshot
        .shards
        .iter()
        .flat_map(|shard| &shard.elements)
        .next()
        .expect("one element");
    assert!(stored.payload["geometry"]["style"]
        .as_object()
        .expect("style object")
        .contains_key("text_format"));
}

#[test]
fn an_ordinary_dimension_keeps_the_lower_tier() {
    let bytes = write_bytes(&snapshot(false));
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        4,
        "a dimension without a text-format snapshot keeps its lower tier"
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_dimension_text_format());
}

#[test]
fn a_lower_minor_archive_carrying_the_text_format_key_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(true)), 122);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a pre-123 archive carrying style.text_format is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("123"),
        "the refusal names minor 123: {message}"
    );
    assert!(
        message.contains("text-format"),
        "the refusal names the dimension text-format snapshot: {message}"
    );
}

#[test]
fn a_lower_minor_archive_without_the_key_still_opens() {
    let bytes = write_bytes(&snapshot(false));
    for minor in [4_u64, 121_u64, 122_u64] {
        let mut source = MemorySource::new(with_minor(&bytes, minor));
        let loaded = ZipDocumentStore::new()
            .read(&mut source)
            .expect("a lower-minor archive with an ordinary dimension opens");
        assert!(!loaded.snapshot.has_dimension_text_format());
    }
}

/// One element payload carrying a `cad:Dimension` whose `style.text_format`
/// object is the given JSON value (the minor-126 layout keys are sparse inside
/// it).
fn payload_with_text_format(text_format: Value) -> Value {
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
            "style": {"text_format": text_format}
        }
    })
}

fn snapshot_with_text_format(text_format: Value) -> DocumentSnapshot {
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
            payload: payload_with_text_format(text_format),
        }],
    }];
    document
}

#[test]
fn a_text_format_layout_key_is_minor_one_hundred_twenty_six() {
    for key in ["tolerance_vertical", "fraction_format"] {
        let bytes = write_bytes(&snapshot_with_text_format(json!({key: 0})));
        assert_eq!(
            manifest(&bytes)["format"]["minor"],
            126,
            "the {key} layout key inside style.text_format must be stamped 126"
        );
        let mut source = MemorySource::new(bytes);
        let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
        assert!(loaded.snapshot.has_dimension_text_format());
        assert!(loaded.snapshot.has_dimension_text_format_layout());
    }
}

#[test]
fn a_text_format_object_without_the_layout_keys_keeps_the_123_tier() {
    let bytes = write_bytes(&snapshot_with_text_format(
        json!({"tolerance_generate": true}),
    ));
    assert_eq!(
        manifest(&bytes)["format"]["minor"],
        123,
        "a pre-126 text-format object keeps its exact keys and the minor-123 tier"
    );
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_dimension_text_format());
    assert!(!loaded.snapshot.has_dimension_text_format_layout());
}

#[test]
fn a_lower_minor_archive_carrying_a_layout_key_is_refused() {
    let bytes = write_bytes(&snapshot_with_text_format(json!({"tolerance_vertical": 0})));
    for minor in [123_u64, 125_u64] {
        let mut source = MemorySource::new(with_minor(&bytes, minor));
        let error = ZipDocumentStore::new()
            .read(&mut source)
            .expect_err("a pre-126 archive carrying a layout key is refused");
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
        let message = format!("{error}");
        assert!(
            message.contains("126"),
            "the refusal names minor 126: {message}"
        );
        assert!(
            message.contains("tolerance_vertical") || message.contains("fraction_format"),
            "the refusal names the layout key: {message}"
        );
    }
}
