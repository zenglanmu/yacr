//! The HATCH boundary-association tier (`.ymodel` minor 64).
//!
//! An associative hatch is stamped 64 and reads back with its `assoc.paths`
//! record; a non-associative hatch keeps the plain minor and omits the key, and
//! a pre-64 archive still opens.

mod common;

use std::io::{Cursor, Read};

use serde_json::Value;
use zip::ZipArchive;

use cad_db::{
    ChangeScope, DbEntity, DbObject, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, Layer, MemorySink, MemorySource,
};
use cad_domain::{
    DatabaseId, DocumentIdentity, EntityId, HatchAssocPath, HatchAssociativity, HatchFill,
    HatchGeometry, HatchLoop, HatchLoopFlags, HatchPatternType, HatchPlane, HatchStyle, LayerId,
    ObjectId, Point3, Revision, SemanticGeometry, SpaceId, UnitContext,
};
use cad_store_zip::{ZipDocumentStore, MANIFEST_ENTRY};

use common::with_manifest;

fn hatch_entity(id: u128, assoc: bool) -> DbEntity {
    let square = HatchLoop::new(
        vec![[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]],
        vec![0.0; 4],
        HatchLoopFlags(HatchLoopFlags::POLYLINE),
    );
    let hatch = HatchGeometry::new(
        vec![square],
        HatchPlane::default(),
        HatchStyle::Normal,
        HatchFill::Solid,
        Vec::new(),
        None,
        HatchPatternType::Predefined,
    )
    .expect("fixture hatch");
    let hatch = if assoc {
        hatch
            .with_associativity(Some(HatchAssociativity::new(vec![HatchAssocPath::new(
                0,
                vec![EntityId(7)],
            )])))
            .expect("valid association")
    } else {
        hatch
    };
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbHatch".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Hatch(Box::new(hatch)),
        draw_order: id as i64,
    }
}

fn boundary_entity() -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(7),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(7),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Line {
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 4.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 1,
    }
}

fn database(assoc: bool) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder.insert_entity(boundary_entity()).unwrap();
    builder.insert_entity(hatch_entity(8, assoc)).unwrap();
    builder.finish().unwrap()
}

fn snapshot(assoc: bool) -> DocumentSnapshot {
    let db = database(assoc);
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

#[test]
fn an_associative_hatch_is_written_at_minor_sixty_four_and_reads_back() {
    let bytes = write_bytes(&snapshot(true));
    assert_eq!(
        minor_of(&bytes),
        u64::from(cad_domain::ymodel::FORMAT_MINOR),
        "an associative hatch takes the top minor (64)"
    );
    assert_eq!(minor_of(&bytes), 64);
    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_hatch_assoc());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let SemanticGeometry::Hatch(hatch) = &reopened.entity(EntityId(8)).expect("hatch").geometry
    else {
        panic!("entity 8 is a hatch");
    };
    let assoc = hatch.assoc().expect("association survives the round trip");
    assert_eq!(assoc.paths().len(), 1);
    assert_eq!(assoc.paths()[0].loop_index, 0);
    assert_eq!(assoc.paths()[0].boundaries, vec![EntityId(7)]);
}

#[test]
fn a_non_associative_hatch_keeps_the_plain_minor_and_omits_the_key() {
    let bytes = write_bytes(&snapshot(false));
    assert_eq!(minor_of(&bytes), 4, "a non-associative hatch is plain");
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_hatch_assoc());
    let reopened = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("reopen");
    let SemanticGeometry::Hatch(hatch) = &reopened.entity(EntityId(8)).expect("hatch").geometry
    else {
        panic!("entity 8 is a hatch");
    };
    assert!(hatch.assoc().is_none());
}

#[test]
fn a_minor_sixty_three_archive_still_opens_without_an_association() {
    let bytes = with_minor(&write_bytes(&snapshot(false)), 63);
    let loaded = read_bytes(&bytes);
    assert!(!loaded.snapshot.has_hatch_assoc());
}

#[test]
fn a_minor_above_the_ceiling_is_refused() {
    let bytes = with_minor(
        &write_bytes(&snapshot(true)),
        u64::from(cad_domain::ymodel::FORMAT_MINOR) + 1,
    );
    let mut source = MemorySource::new(bytes);
    let error = ZipDocumentStore::new()
        .read(&mut source)
        .expect_err("a newer minor is refused");
    assert_eq!(
        error.marker,
        cad_domain::ymodel::markers::UNSUPPORTED_MINOR,
        "{error}"
    );
}
