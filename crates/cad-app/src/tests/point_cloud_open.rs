//! Standalone point-cloud open: the format dispatcher routes a supported
//! point-cloud stream to the one `AcDbPointCloud` document with the source
//! bytes embedded as a document resource, and reports its honest boundary
//! (display/pick only, extraction/measurement not implemented).

use crate::import::{FormatImporter, ImportLimits, ImportRequest, Importer};
use cad_domain::{BundledKind, DatabaseId, DocumentId, Point3, SemanticGeometry};
use std::sync::Arc;

fn request(bytes: &[u8]) -> ImportRequest {
    ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: Arc::from(bytes.to_vec().into_boxed_slice()),
        limits: ImportLimits::default(),
        generation: 0,
        xref: None,
    }
}

#[test]
fn opening_an_xyz_cloud_builds_one_embedded_point_cloud_entity() {
    let bytes = b"0 0 0 255 0 0\n1 2 3 0 255 0\n4 5 6\n";
    let imported = FormatImporter::new()
        .import(&request(bytes), &|| false)
        .expect("XYZ point cloud opens");
    assert_eq!(imported.report.connector, Some("pointcloud"));
    assert!(imported
        .report
        .diagnostics
        .iter()
        .any(|d| d.code == "pointcloud.imported"));

    let entities: Vec<_> = imported.database.entities().collect();
    assert_eq!(entities.len(), 1);
    let entity = entities[0];
    assert_eq!(entity.object.type_key, "AcDbPointCloud");
    let SemanticGeometry::PointCloud {
        resource,
        point_count,
        bounds_min,
        bounds_max,
        transform,
        visible,
    } = &entity.geometry
    else {
        panic!("expected one PointCloud entity, got {:?}", entity.geometry);
    };
    assert_eq!(point_count, &3);
    assert_eq!(
        *bounds_min,
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0
        }
    );
    assert_eq!(
        *bounds_max,
        Point3 {
            x: 4.0,
            y: 5.0,
            z: 6.0
        }
    );
    assert_eq!(*transform, cad_domain::Transform3::identity());
    assert!(*visible);
    let key = resource.as_deref().expect("content-addressed resource key");
    assert!(key.ends_with(".xyz"));
    let embedded = imported
        .database
        .resource(BundledKind::PointCloud, key)
        .expect("bytes are embedded");
    assert_eq!(embedded.as_ref(), bytes.as_slice());
}

#[test]
fn opening_a_corrupt_point_cloud_fails_with_its_named_marker() {
    // A PCD header declaring more points than the payload provides is refused
    // by the decoder rather than imported as an empty/partial document.
    let bytes = b"VERSION 0.7\nFIELDS x y z\nSIZE 4 4 4\nTYPE F F F\nCOUNT 1 1 1\nWIDTH 2\nHEIGHT 1\nPOINTS 2\nDATA ascii\n0 0 0\n";
    let error = match FormatImporter::new().import(&request(bytes), &|| false) {
        Ok(_) => panic!("truncated PCD must be refused"),
        Err(error) => error,
    };
    let text = format!("{error:?}");
    assert!(text.contains("pointcloud."), "{text}");
}
