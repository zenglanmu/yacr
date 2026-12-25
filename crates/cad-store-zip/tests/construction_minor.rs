//! The construction-geometry tier (`.ymodel` minor 81): an element with
//! `render_attributes.construction = true` is stamped 81, an ordinary document
//! keeps its lower minor, the flag round-trips, and a minor-80 archive carrying
//! the marker is refused instead of silently losing it.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DbEntity, DbObject, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, EntityRenderAttributes, Layer, MemorySink, MemorySource,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry,
    SpaceId, UnitContext,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn line_entity(id: u128) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 10.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: id as i64,
    }
}

fn database(construction: bool) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(line_entity(7)).unwrap();
    builder
        .set_entity_render_attributes(
            EntityId(7),
            EntityRenderAttributes {
                construction,
                ..EntityRenderAttributes::default()
            },
        )
        .unwrap();
    builder.finish().unwrap()
}

fn snapshot(construction: bool) -> DocumentSnapshot {
    let db = database(construction);
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        db.revision(),
    )
    .unwrap()
}

fn write_bytes(snapshot: &DocumentSnapshot) -> Vec<u8> {
    let mut sink = MemorySink::new();
    ZipDocumentStore::new()
        .write(snapshot, &ChangeScope::default(), &mut sink)
        .expect("write archive");
    sink.committed_bytes().expect("bytes").to_vec()
}

fn read_bytes(bytes: &[u8]) -> cad_db::LoadedDocument {
    let mut source = MemorySource::new(bytes.to_vec());
    ZipDocumentStore::new().read(&mut source).expect("read")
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
fn a_construction_marker_is_written_at_minor_eighty_one_and_reads_back() {
    let bytes = write_bytes(&snapshot(true));
    assert_eq!(manifest(&bytes)["format"]["minor"], 81);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_construction_geometry());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert!(reopened
        .entity_render_attributes(EntityId(7))
        .construction);
}

#[test]
fn an_ordinary_document_keeps_the_lower_tier_and_omits_the_marker() {
    let bytes = write_bytes(&snapshot(false));
    assert_eq!(manifest(&bytes)["format"]["minor"], 4);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_construction_geometry());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    assert!(!reopened
        .entity_render_attributes(EntityId(7))
        .construction);
}

#[test]
fn a_minor_eighty_archive_with_construction_geometry_is_refused() {
    let bytes = with_minor(&write_bytes(&snapshot(true)), 80);
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a minor-80 archive carrying a construction marker is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}

#[test]
fn a_minor_eighty_archive_without_construction_still_opens() {
    let bytes = with_minor(&write_bytes(&snapshot(false)), 80);
    let mut source = MemorySource::new(bytes);
    let loaded = ZipDocumentStore::new().read(&mut source).expect("read");
    assert!(!loaded.snapshot.has_construction_geometry());
}
