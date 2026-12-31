//! The attribute text generation tier (`.ymodel` minor 68): an attribute
//! `ATTDEF`/`ATTRIB` text with `backwards` or `upside_down` set stamps 68 and
//! reads back verbatim; an ordinary attribute keeps the minor-14 payload and
//! omits both keys; a pre-68 archive carrying either key is refused.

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

/// One attribute text object, without the optional minor-68 keys.
fn text_value() -> Value {
    serde_json::json!({
        "position": {"x": 1.0, "y": 2.0, "z": 0.0},
        "height": 2.5,
        "rotation": 0.0,
        "style": StyleId(1).persistent().raw(),
        "width_factor": 1.0,
        "h_align": "left",
        "v_align": "baseline",
        "wrap_width": null,
        "line_spacing": {"factor": 1.0, "style": "at_least"},
        "font": null,
        "oblique": 0.0
    })
}

fn definition_geometry(backwards: bool, upside_down: bool) -> Value {
    let mut text = text_value();
    if backwards {
        text["backwards"] = Value::Bool(true);
    }
    if upside_down {
        text["upside_down"] = Value::Bool(true);
    }
    serde_json::json!({
        "class": "cad:AttributeDefinition",
        "tag": "PART",
        "prompt": "Part?",
        "default_value": "N/A",
        "flags": {
            "invisible": false,
            "constant": false,
            "verify": false,
            "preset": false,
            "locked_position": false,
            "annotative": false
        },
        "order": 0,
        "text": text,
        "source_handle": null,
    })
}

fn insert_geometry(backwards: bool, upside_down: bool) -> Value {
    let mut text = text_value();
    if backwards {
        text["backwards"] = Value::Bool(true);
    }
    if upside_down {
        text["upside_down"] = Value::Bool(true);
    }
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
            "tag": "PART",
            "value": "A-100",
            "flags": {
                "invisible": false,
                "constant": false,
                "verify": false,
                "preset": false,
                "locked_position": false,
                "annotative": false
            },
            "text": text,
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
        .expect_err("a lower minor carrying a minor-68 field is refused")
}

#[test]
fn a_backwards_or_upside_down_attribute_is_written_at_minor_sixty_eight_and_reads_back() {
    for (geometry, backwards, upside_down) in [
        (definition_geometry(true, false), true, false),
        (definition_geometry(false, true), false, true),
        (insert_geometry(true, true), true, true),
    ] {
        let bytes = write_bytes(&snapshot(Some(geometry)));
        assert_eq!(minor_of(&bytes), 68, "the attribute text generation tier");
        assert_eq!(
            minor_of(&bytes),
            68,
            "an attribute-only document stays at its own minor-68 feature tier, below the global \
             ceiling"
        );
        let loaded = read_bytes(&bytes);
        assert!(loaded.snapshot.has_attribute_text_generation());
        let payload = &loaded.snapshot.shards[0].elements[0].payload["geometry"];
        let text = if payload["class"].as_str() == Some("cad:AttributeDefinition") {
            &payload["text"]
        } else {
            &payload["attributes"][0]["text"]
        };
        assert_eq!(
            text.get("backwards").and_then(Value::as_bool),
            backwards.then_some(true),
            "{text:?}"
        );
        assert_eq!(
            text.get("upside_down").and_then(Value::as_bool),
            upside_down.then_some(true),
            "{text:?}"
        );
    }
}

#[test]
fn ordinary_attribute_text_keeps_the_minor_fourteen_tier_and_omits_both_keys() {
    for geometry in [
        definition_geometry(false, false),
        insert_geometry(false, false),
    ] {
        let bytes = write_bytes(&snapshot(Some(geometry)));
        assert_eq!(
            minor_of(&bytes),
            14,
            "no generation flag is the block-attribute tier"
        );
        let loaded = read_bytes(&bytes);
        assert!(!loaded.snapshot.has_attribute_text_generation());
        let payload = &loaded.snapshot.shards[0].elements[0].payload["geometry"];
        let text = if payload["class"].as_str() == Some("cad:AttributeDefinition") {
            &payload["text"]
        } else {
            &payload["attributes"][0]["text"]
        };
        assert!(text.get("backwards").is_none(), "{text:?}");
        assert!(text.get("upside_down").is_none(), "{text:?}");
    }
}

#[test]
fn a_minor_sixty_seven_archive_without_the_new_fields_still_opens() {
    let bytes = with_minor(
        &write_bytes(&snapshot(Some(definition_geometry(false, false)))),
        67,
    );
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_attribute_text_generation());
}

#[test]
fn a_pre_sixty_eight_archive_with_a_generation_flag_is_refused() {
    for geometry in [
        definition_geometry(true, false),
        definition_geometry(false, true),
        insert_geometry(true, false),
        insert_geometry(false, true),
    ] {
        let bytes = with_minor(&write_bytes(&snapshot(Some(geometry))), 67);
        let error = refused_as_lower_minor(&bytes);
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}

#[test]
fn a_minor_above_the_ceiling_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(Some(definition_geometry(false, false)))),
        u64::from(cad_domain::ymodel::FORMAT_MINOR) + 1,
    );
    let error = refused_as_lower_minor(&bytes);
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

fn definition_with_single_line(value: &str) -> Value {
    let mut geometry = definition_geometry(false, false);
    geometry["single_line_value"] = Value::String(value.to_string());
    geometry
}

fn insert_with_single_line(value: &str) -> Value {
    let mut geometry = insert_geometry(false, false);
    geometry["attributes"][0]["single_line_value"] = Value::String(value.to_string());
    geometry
}

#[test]
fn an_attribute_single_line_value_is_written_at_minor_116_and_reads_back() {
    for (geometry, expected) in [
        (
            definition_with_single_line("first\\Psecond"),
            "first\\Psecond",
        ),
        (insert_with_single_line("%%C70"), "%%C70"),
    ] {
        let bytes = write_bytes(&snapshot(Some(geometry)));
        assert_eq!(minor_of(&bytes), 116, "the single-line value tier");
        let loaded = read_bytes(&bytes);
        assert!(loaded.snapshot.has_attribute_single_line_value());
        let payload = &loaded.snapshot.shards[0].elements[0].payload["geometry"];
        let stored = if payload["class"].as_str() == Some("cad:AttributeDefinition") {
            payload.get("single_line_value")
        } else {
            payload["attributes"][0].get("single_line_value")
        };
        assert_eq!(
            stored.and_then(Value::as_str),
            Some(expected),
            "{payload:?}"
        );
    }
}

#[test]
fn an_ordinary_attribute_omits_single_line_value_and_keeps_the_lower_minor() {
    for geometry in [
        definition_geometry(false, false),
        insert_geometry(false, false),
    ] {
        let bytes = write_bytes(&snapshot(Some(geometry)));
        assert_eq!(
            minor_of(&bytes),
            14,
            "no single-line value keeps the block-attribute tier"
        );
        let loaded = read_bytes(&bytes);
        assert!(!loaded.snapshot.has_attribute_single_line_value());
        let payload = &loaded.snapshot.shards[0].elements[0].payload["geometry"];
        let stored = if payload["class"].as_str() == Some("cad:AttributeDefinition") {
            payload.get("single_line_value")
        } else {
            payload["attributes"][0].get("single_line_value")
        };
        assert!(stored.is_none(), "{payload:?}");
    }
}

#[test]
fn a_minor_115_archive_with_a_single_line_value_is_refused() {
    for geometry in [
        definition_with_single_line("first\\Psecond"),
        insert_with_single_line("%%C70"),
    ] {
        let bytes = with_minor(&write_bytes(&snapshot(Some(geometry))), 115);
        let error = refused_as_lower_minor(&bytes);
        assert_eq!(
            error.marker,
            cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
            "{error}"
        );
    }
}
