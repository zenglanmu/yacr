//! The point-cloud tier (`.ymodel` minor 62): a document carrying a
//! `cad:PointCloud` entity or a `pointcloud` bundled resource is stamped 62 and
//! round-trips its geometry and resource bytes unchanged.

mod common;

use std::sync::Arc;

use cad_db::{
    ChangeScope, DbEntity, DbObject, DocumentSnapshot, DocumentStore, DrawingDatabase,
    DrawingDatabaseBuilder, Layer, MemorySink, MemorySource,
};
use cad_domain::{
    BundledKind, DatabaseId, DocumentIdentity, EntityId, LayerId, ObjectId, Point3, Revision,
    SemanticGeometry, SpaceId, Transform3, UnitContext,
};
use cad_store_zip::ZipDocumentStore;

use common::sha256_hex;

const CLOUD_BYTES: &[u8] = b"LASF\0\0\0\0point cloud payload bytes";

fn cloud_key() -> String {
    format!("{}.las", &sha256_hex(CLOUD_BYTES)[..32])
}

fn cloud_geometry(resource: String) -> SemanticGeometry {
    SemanticGeometry::PointCloud {
        resource: Some(resource),
        transform: Transform3 {
            matrix: [
                [2.0, 0.0, 0.0, 10.0],
                [0.0, 0.5, 0.0, -3.0],
                [0.0, 0.0, 1.0, 4.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        },
        bounds_min: Point3 {
            x: -1.0,
            y: -2.0,
            z: -3.0,
        },
        bounds_max: Point3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        },
        point_count: 987_654,
        visible: false,
    }
}

fn entity(geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbPointCloud".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: 0,
    }
}

fn base_builder() -> DrawingDatabaseBuilder {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(12));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
}

fn snapshot_of(db: &DrawingDatabase) -> DocumentSnapshot {
    db.snapshot(
        UnitContext::drawing_units(),
        DocumentIdentity::Temporary(1),
        Vec::new(),
        Revision(1),
    )
    .expect("snapshot")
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
    use std::io::{Cursor, Read};
    use zip::ZipArchive;
    let mut archive = ZipArchive::new(Cursor::new(bytes.to_vec())).expect("zip");
    let mut file = archive
        .by_name(cad_store_zip::MANIFEST_ENTRY)
        .expect("manifest");
    let mut body = Vec::new();
    file.read_to_end(&mut body).expect("manifest body");
    let manifest: serde_json::Value = serde_json::from_slice(&body).expect("manifest json");
    manifest["format"]["minor"].as_u64().expect("minor")
}

#[test]
fn a_point_cloud_is_written_at_minor_sixty_two_and_round_trips() {
    let key = cloud_key();
    let geometry = cloud_geometry(key.clone());
    let mut builder = base_builder();
    builder
        .insert_resource(
            BundledKind::PointCloud,
            &key,
            "scan.las",
            Arc::from(CLOUD_BYTES),
        )
        .expect("resource");
    builder
        .insert_entity(entity(geometry.clone()))
        .expect("entity");
    let db = builder.finish().expect("database");
    let snapshot = snapshot_of(&db);
    assert!(snapshot.has_point_cloud());

    let bytes = write_bytes(&snapshot);
    assert_eq!(
        minor_of(&bytes),
        62,
        "a point-cloud element or resource is the minor-62 tier"
    );

    let loaded = read_bytes(&bytes);
    assert!(loaded.snapshot.has_point_cloud());
    assert_eq!(
        loaded.snapshot.resource_names[&(BundledKind::PointCloud, key.clone())],
        "scan.las"
    );
    assert_eq!(
        &loaded.snapshot.resources[&(BundledKind::PointCloud, key.clone())][..],
        CLOUD_BYTES
    );

    let hydrated = DrawingDatabase::from_snapshot(&loaded.snapshot).expect("hydrate");
    assert_eq!(
        hydrated.entity(EntityId(1)).map(|row| &row.geometry),
        Some(&geometry)
    );
    assert_eq!(
        hydrated
            .resource(BundledKind::PointCloud, &key)
            .map(|bytes| &bytes[..]),
        Some(CLOUD_BYTES)
    );
    assert_eq!(
        hydrated.resource_name(BundledKind::PointCloud, &key),
        Some("scan.las")
    );
}

#[test]
fn a_pointcloud_resource_without_an_entity_still_stamps_minor_sixty_two() {
    let key = cloud_key();
    let mut builder = base_builder();
    builder
        .insert_resource(
            BundledKind::PointCloud,
            &key,
            "scan.las",
            Arc::from(CLOUD_BYTES),
        )
        .expect("resource");
    let db = builder.finish().expect("database");
    let snapshot = snapshot_of(&db);
    assert!(snapshot.has_point_cloud());

    let bytes = write_bytes(&snapshot);
    assert_eq!(
        minor_of(&bytes),
        62,
        "the pointcloud resource token alone is the minor-62 tier"
    );
    let loaded = read_bytes(&bytes);
    assert_eq!(
        &loaded.snapshot.resources[&(BundledKind::PointCloud, key)][..],
        CLOUD_BYTES
    );
}
