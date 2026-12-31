//! The persisted per-INSERT read-only dynamic-block parameter tier (`.ymodel`
//! minor 122): an element row carrying `dynamic_parameters` is stamped 122, an
//! ordinary document stays at 4, the row round-trips unchanged, a minor-121
//! archive carrying the list is refused instead of silently dropping the
//! instance values, and a minor-121 archive without it still opens.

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

fn element(parameters: Option<Vec<Value>>) -> Value {
    let mut payload = json!({
        "class": "cad:Element",
        "id": EntityId(1).persistent().raw(),
        "type_key": "AcDbLine",
        "space": {"kind": "model"},
        "layer": 1,
        "source_handle": null,
        "invisible": false,
        "render_attributes": null,
        "geometry": {"class": "cad:Line", "start": [0.0, 0.0, 0.0], "end": [1.0, 0.0, 0.0]},
    });
    if let Some(parameters) = parameters {
        payload["dynamic_parameters"] = Value::Array(parameters);
    }
    payload
}

fn snapshot(parameters: Option<Vec<Value>>) -> DocumentSnapshot {
    DocumentSnapshot {
        header: header(),
        revision: Revision(1),
        models: vec![ModelRecord {
            key: ModelKey::ModelSpace,
            kind: ModelKind::ModelSpace,
            name: None,
            owner: None,
        }],
        shards: vec![ShardSnapshot {
            model: ModelKey::ModelSpace,
            shard: Shard(0),
            elements: vec![ElementSnapshot {
                id: EntityId(1),
                payload: element(parameters),
            }],
        }],
        tables: Default::default(),
        textures: Default::default(),
        resources: Default::default(),
        resource_names: Default::default(),
        resource_sources: Default::default(),
    }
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

fn dynamic_parameter() -> Value {
    json!({
        "name": "Radial",
        "description": "radius",
        "type_code": 1,
        "units": 2,
        "value": { "kind": "real", "value": 20.0 },
        "allowed_values": [ { "kind": "real", "value": 5.0 } ],
        "show": true,
        "visible": true,
        "read_only": true,
        "parameter_handle": 9001,
        "source_unresolved": false
    })
}

#[test]
fn a_document_with_insert_dynamic_parameters_is_minor_one_hundred_twenty_two() {
    assert_eq!(cad_domain::ymodel::FORMAT_MINOR, 124);
    let original = snapshot(Some(vec![dynamic_parameter()]));
    let bytes = write_bytes(&original);
    assert_eq!(manifest(&bytes)["format"]["minor"], 122);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(loaded.snapshot.has_insert_dynamic_parameters());
    let stored = &loaded.snapshot.shards[0].elements[0].payload;
    assert_eq!(stored, &original.shards[0].elements[0].payload);
    assert_eq!(
        stored["dynamic_parameters"][0]["value"],
        json!({ "kind": "real", "value": 20.0 })
    );
    assert_eq!(stored["dynamic_parameters"][0]["read_only"], json!(true));
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier() {
    let bytes = write_bytes(&snapshot(None));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_insert_dynamic_parameters());
}

#[test]
fn an_empty_insert_dynamic_parameter_array_does_not_raise_the_tier() {
    let bytes = write_bytes(&snapshot(Some(Vec::new())));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_insert_dynamic_parameters());
}

#[test]
fn a_minor_one_hundred_twenty_one_archive_with_insert_dynamic_parameters_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(Some(vec![dynamic_parameter()]))),
        121,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-121 archive carrying per-INSERT dynamic parameters is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
    let message = format!("{error}");
    assert!(
        message.contains("dynamic_parameters"),
        "the refusal names the key: {message}"
    );
    assert!(
        message.contains("122"),
        "the refusal names the minor-122 tier: {message}"
    );
}

#[test]
fn a_minor_one_hundred_twenty_one_archive_without_insert_dynamic_parameters_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(None)), 121);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_insert_dynamic_parameters());
}
