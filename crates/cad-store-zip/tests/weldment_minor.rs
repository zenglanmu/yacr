//! The weldment tier (`.ymodel` minor 44) and its opaque round trip.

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

fn snapshot() -> DocumentSnapshot {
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
    document.tables.set(
        TableKind::Weldment,
        vec![serde_json::json!({ "entity": 5, "line": 3, "size": 5.0 })],
    );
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
fn a_document_with_weldment_members_is_minor_forty_four() {
    let bytes = write_bytes(&snapshot());
    assert_eq!(manifest(&bytes)["format"]["minor"], 44);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::Weldment)
        .expect("member row")[0];
    assert_eq!(row["size"], 5.0);
}

#[test]
fn a_document_with_weldment_end_caps_is_minor_forty_five() {
    let mut document = snapshot();
    document.tables.set(
        TableKind::WeldmentFeatures,
        vec![serde_json::json!({ "entity": 6, "member": 5, "thickness": 3.0 })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 45);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::WeldmentFeatures)
        .expect("cap row")[0];
    assert_eq!(row["thickness"], 3.0);
}

#[test]
fn a_document_with_weldment_gussets_is_minor_forty_six() {
    let mut document = snapshot();
    document.tables.set(
        TableKind::WeldmentGussets,
        vec![serde_json::json!({
            "entity": 9, "member_a": 5, "member_b": 7, "height": 40.0, "thickness": 4.0
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 46);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::WeldmentGussets)
        .expect("gusset row")[0];
    assert_eq!(row["height"], 40.0);
}

#[test]
fn a_document_with_weld_beads_is_minor_forty_seven() {
    let mut document = snapshot();
    document.tables.set(
        TableKind::WeldmentWelds,
        vec![serde_json::json!({
            "entity": 9, "member_a": 5, "member_b": 7, "leg": 6.0, "length": 40.0
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 47);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::WeldmentWelds)
        .expect("weld row")[0];
    assert_eq!(row["leg"], 6.0);
}

#[test]
fn a_document_with_weldment_profiles_is_minor_forty_eight() {
    let mut document = snapshot();
    document.tables.set(
        TableKind::WeldmentProfiles,
        vec![serde_json::json!({
            "name": "T40x4", "kind": "tube", "width": 40.0, "height": 40.0, "wall": 4.0
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 48);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::WeldmentProfiles)
        .expect("profile row")[0];
    assert_eq!(row["wall"], 4.0);
}

#[test]
fn a_document_with_a_weldment_cut_list_is_minor_forty_nine() {
    let mut document = snapshot();
    document.tables.set(
        TableKind::WeldmentCutList,
        vec![serde_json::json!({
            "section": "SQUARE 5", "kind": "square", "size": 5.0, "length": 160.0, "quantity": 2
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 49);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::WeldmentCutList)
        .expect("cut-list row")[0];
    assert_eq!(row["quantity"], 2);
}

#[test]
fn a_document_with_weldment_end_trims_is_minor_fifty_one() {
    let mut document = snapshot();
    document.tables.set(
        TableKind::Weldment,
        vec![serde_json::json!({
            "entity": 5, "line": 3, "size": 5.0, "end_trim": 20.0
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 51);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::Weldment)
        .expect("member row")[0];
    assert_eq!(row["end_trim"], 20.0);
}

#[test]
fn a_document_with_weld_symbols_is_minor_fifty_three() {
    let mut document = snapshot();
    document.tables.set(
        TableKind::WeldmentSymbols,
        vec![serde_json::json!({
            "member": 9, "kind": "FILLET", "length": 40.0, "angle": 45.0
        })],
    );
    let bytes = write_bytes(&document);
    assert_eq!(manifest(&bytes)["format"]["minor"], 53);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    let row = &loaded
        .snapshot
        .tables
        .get(TableKind::WeldmentSymbols)
        .expect("symbol row")[0];
    assert_eq!(row["kind"], "FILLET");
}
