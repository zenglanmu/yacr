//! The multi-line attribute tier (`.ymodel` minor 74): an `ATTDEF`/`ATTRIB`
//! whose `flags` carry `multiple_lines` stamps 74 and reads back verbatim; a
//! single-line attribute keeps its pre-74 payload and lower minor; a pre-74
//! archive carrying the flag is refused.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DocumentSnapshot, DocumentStore, ElementSnapshot, MemorySink, MemorySource,
    ModelKind, ModelRecord, ShardSnapshot,
};
use cad_domain::ymodel::{DocumentHeader, IdCounters, ModelKey, PersistentIdOf, Shard};
use cad_domain::{
    BlockId, DatabaseId, DocumentIdentity, EntityId, LayerId, Revision, StyleId, Unit, UnitContext,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn header() -> DocumentHeader {
    DocumentHeader {
        database: DatabaseId(6),
        units: UnitContext {
            source: Unit::Millimeter,
            display: Unit::Millimeter,
            display_per_source: Some(1.0),
            decimal_places: 2,
        },
        identity: DocumentIdentity::Temporary(3),
        resource_keys: Vec::new(),
        embed_resources: false,
        application_domain: None,
        variables: serde_json::json!({}),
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

fn element(seq: u128, geometry: Value) -> ElementSnapshot {
    ElementSnapshot {
        id: EntityId(seq),
        payload: serde_json::json!({
            "class": "cad:Element",
            "id": EntityId(seq).persistent().raw(),
            "type_key": match geometry["class"].as_str() {
                Some("cad:AttributeDefinition") => "AcDbAttributeDefinition",
                _ => "AcDbBlockReference",
            },
            "space": {"kind": "model"},
            "layer": 1,
            "source_handle": null,
            "invisible": false,
            "render_attributes": null,
            "geometry": geometry,
        }),
    }
}

fn snapshot(geometry: Option<Value>) -> DocumentSnapshot {
    DocumentSnapshot {
        header: header(),
        revision: Revision(1),
        models: vec![ModelRecord {
            key: ModelKey::ModelSpace,
            kind: ModelKind::ModelSpace,
            name: None,
            owner: None,
        }],
        shards: geometry
            .map(|geometry| {
                vec![ShardSnapshot {
                    model: ModelKey::ModelSpace,
                    shard: Shard(0),
                    elements: vec![element(1, geometry)],
                }]
            })
            .unwrap_or_default(),
        tables: Default::default(),
        textures: Default::default(),
        resources: Default::default(),
        resource_names: Default::default(),
        resource_sources: Default::default(),
    }
}

fn text_value() -> Value {
    serde_json::json!({
        "position": {"x": 1.0, "y": 2.0, "z": 0.0},
        "height": 2.5,
        "rotation": 0.0,
        "style": StyleId(1).persistent().raw(),
        "width_factor": 1.0,
        "h_align": "left",
        "v_align": "baseline",
        "wrap_width": 12.0,
        "line_spacing": {"factor": 1.25, "style": "exactly"},
        "font": null,
        "oblique": 0.0
    })
}

fn flags(multiple_lines: bool) -> Value {
    let mut flags = serde_json::json!({
        "invisible": false,
        "constant": false,
        "verify": false,
        "preset": false,
        "locked_position": false,
        "annotative": false
    });
    if multiple_lines {
        flags["multiple_lines"] = Value::Bool(true);
    }
    flags
}

fn definition_geometry(multiple_lines: bool) -> Value {
    serde_json::json!({
        "class": "cad:AttributeDefinition",
        "tag": "NOTES",
        "prompt": "Notes?",
        "default_value": "line one\\Pline two",
        "flags": flags(multiple_lines),
        "order": 0,
        "text": text_value(),
        "source_handle": null,
    })
}

fn insert_geometry(multiple_lines: bool) -> Value {
    serde_json::json!({
        "class": "cad:Insert",
        "block": BlockId(1).persistent().raw(),
        "transform": {"matrix": [
            [1.0, 0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0, 0.0],
            [0.0, 0.0, 0.0, 1.0]
        ]},
        "attributes": [{
            "tag": "NOTES",
            "value": "line one\\Pline two",
            "flags": flags(multiple_lines),
            "text": text_value(),
            "layer": LayerId(1).persistent().raw(),
            "appearance": {
                "transparency": {"kind": "bylayer"},
                "color": {"kind": "bylayer"},
                "lineweight": {"kind": "bylayer"},
                "linetype": {"kind": "bylayer"},
                "linetype_scale": 1.0
            },
            "source_handle": null
        }]
    })
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write");
    sink.committed_bytes().expect("committed").to_vec()
}

fn read_bytes(bytes: &[u8]) -> cad_db::LoadedDocument {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new().read(&mut source).expect("read")
}

fn minor_of(bytes: &[u8]) -> u64 {
    let mut archive = ZipArchive::new(Cursor::new(bytes.to_vec())).expect("zip");
    let mut file = archive.by_name(MANIFEST_ENTRY).expect("manifest");
    let mut body = Vec::new();
    file.read_to_end(&mut body).expect("manifest body");
    let manifest: Value = serde_json::from_slice(&body).expect("manifest json");
    manifest["format"]["minor"].as_u64().expect("minor")
}

fn with_minor(bytes: &[u8], minor: u64) -> Vec<u8> {
    with_manifest(bytes, |manifest| {
        manifest["format"]["read"] = Value::from(2);
        manifest["format"]["minor"] = Value::from(minor);
    })
}

fn refused_as_lower_minor(bytes: &[u8]) -> cad_db::StoreError {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a lower minor carrying the minor-74 flag is refused")
}

#[test]
fn a_multiline_attribute_is_written_at_minor_seventy_four_and_reads_back() {
    for geometry in [
        definition_geometry(true),
        insert_geometry(true),
    ] {
        let bytes = write_bytes(&snapshot(Some(geometry)));
        assert_eq!(minor_of(&bytes), 74, "the multi-line attribute tier");
        let loaded = read_bytes(&bytes);
        assert!(loaded.snapshot.has_attdef_multiline());
        let payload = &loaded.snapshot.shards[0].elements[0].payload["geometry"];
        let flags = if payload["class"].as_str() == Some("cad:AttributeDefinition") {
            &payload["flags"]
        } else {
            &payload["attributes"][0]["flags"]
        };
        assert_eq!(
            flags.get("multiple_lines").and_then(Value::as_bool),
            Some(true),
            "{flags:?}"
        );
    }
}

#[test]
fn ordinary_attribute_keeps_its_lower_tier_and_omits_the_flag() {
    for geometry in [
        definition_geometry(false),
        insert_geometry(false),
    ] {
        let bytes = write_bytes(&snapshot(Some(geometry)));
        assert_eq!(minor_of(&bytes), 14, "no multi-line flag is the block-attribute tier");
        let loaded = read_bytes(&bytes);
        assert!(!loaded.snapshot.has_attdef_multiline());
        let payload = &loaded.snapshot.shards[0].elements[0].payload["geometry"];
        let flags = if payload["class"].as_str() == Some("cad:AttributeDefinition") {
            &payload["flags"]
        } else {
            &payload["attributes"][0]["flags"]
        };
        assert!(flags.get("multiple_lines").is_none(), "{flags:?}");
    }
}

#[test]
fn a_minor_seventy_three_archive_without_the_flag_still_opens() {
    let bytes = with_minor(
        &write_bytes(&snapshot(Some(definition_geometry(false)))),
        73,
    );
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_attdef_multiline());
}

#[test]
fn a_pre_seventy_four_archive_with_the_flag_is_refused() {
    for geometry in [
        definition_geometry(true),
        insert_geometry(true),
    ] {
        let bytes = with_minor(&write_bytes(&snapshot(Some(geometry))), 73);
        let error = refused_as_lower_minor(&bytes);
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}

#[test]
fn an_explicit_false_does_not_raise_the_tier() {
    // The store carries a snapshot payload verbatim (the sparse `multiple_lines`
    // omission lives in the payload codec, covered by
    // `cad_domain::ymodel::payload::tests::attribute_multiline`). An explicit
    // `false` is still the default: it must not stamp the minor-74 tier or
    // trigger the read gate.
    let mut geometry = definition_geometry(false);
    geometry["flags"]["multiple_lines"] = Value::Bool(false);
    let bytes = write_bytes(&snapshot(Some(geometry)));
    assert_eq!(minor_of(&bytes), 14);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_attdef_multiline());
}

#[test]
fn a_minor_above_the_ceiling_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(Some(definition_geometry(false)))),
        u64::from(cad_domain::ymodel::FORMAT_MINOR) + 1,
    );
    let error = refused_as_lower_minor(&bytes);
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}
