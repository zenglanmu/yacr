#![allow(unused_imports, unused_macros)]
use super::*;

use std::sync::Arc;

fn p(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

use crate::validate::{
    REASON_POINTCLOUD_BOUNDS, REASON_POINTCLOUD_POINT_COUNT, REASON_POINTCLOUD_RESOURCE,
    REASON_POINTCLOUD_TRANSFORM,
};

pub(crate) const CLOUD_KEY: &str = "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.las";

fn cloud_bytes() -> Arc<[u8]> {
    Arc::from(b"LASF\0\0\0\0point cloud payload".to_vec())
}

fn cloud_geometry() -> SemanticGeometry {
    SemanticGeometry::PointCloud {
        resource: Some(CLOUD_KEY.to_string()),
        transform: Transform3 {
            matrix: [
                [0.0, -1.0, 0.0, 5.0],
                [1.0, 0.0, 0.0, 0.0],
                [0.0, 0.0, 1.0, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ],
        },
        bounds_min: p(0.0, 0.0, 0.0),
        bounds_max: Point3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        },
        point_count: 1_250_000,
        visible: false,
    }
}

fn cloud_entity(id: u128, geometry: SemanticGeometry) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbPointCloud".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry,
        draw_order: 0,
    }
}

#[test]
fn accepts_a_well_formed_point_cloud_and_degenerate_bounds() {
    let geometry = cloud_geometry();
    assert!(validate_geometry(&geometry).is_ok());

    // An unresolved cloud (no bundled resource) is legal, and the visibility
    // flag has no invalid Boolean value.
    let unresolved = SemanticGeometry::PointCloud {
        resource: None,
        transform: Transform3::identity(),
        bounds_min: p(1.0, 2.0, 3.0),
        bounds_max: p(1.0, 2.0, 3.0),
        point_count: 1,
        visible: true,
    };
    assert!(validate_geometry(&unresolved).is_ok());
}

#[test]
fn rejects_invalid_point_clouds_with_stable_reasons() {
    let assert_invalid = |geometry: SemanticGeometry, reason: &str| {
        let error = validate_geometry(&geometry).expect_err("invalid point cloud");
        assert!(
            matches!(error, CadError::InvalidInput(_)),
            "expected InvalidInput, got {error:?}"
        );
        let message = error.to_string();
        assert!(message.contains(reason), "expected {reason} in {message}");
    };

    // Non-finite transform.
    let mut non_finite = cloud_geometry();
    if let SemanticGeometry::PointCloud { transform, .. } = &mut non_finite {
        transform.matrix[0][0] = f64::NAN;
    }
    assert_invalid(non_finite, REASON_POINTCLOUD_TRANSFORM);

    // Singular transform.
    let mut singular = cloud_geometry();
    if let SemanticGeometry::PointCloud { transform, .. } = &mut singular {
        transform.matrix[1][0] = 0.0;
    }
    assert_invalid(singular, REASON_POINTCLOUD_TRANSFORM);

    // Non-affine transform (last row is not [0, 0, 0, 1]).
    let mut non_affine = cloud_geometry();
    if let SemanticGeometry::PointCloud { transform, .. } = &mut non_affine {
        transform.matrix[3][0] = 1.0;
    }
    assert_invalid(non_affine, REASON_POINTCLOUD_TRANSFORM);

    // Non-finite bounds.
    let mut non_finite_bounds = cloud_geometry();
    if let SemanticGeometry::PointCloud { bounds_max, .. } = &mut non_finite_bounds {
        bounds_max.z = f64::INFINITY;
    }
    assert_invalid(non_finite_bounds, REASON_POINTCLOUD_BOUNDS);

    // Inverted bounds (min > max on one axis).
    let mut inverted_bounds = cloud_geometry();
    if let SemanticGeometry::PointCloud {
        bounds_min,
        bounds_max,
        ..
    } = &mut inverted_bounds
    {
        bounds_min.y = 2.5;
        bounds_max.y = 2.0;
    }
    assert_invalid(inverted_bounds, REASON_POINTCLOUD_BOUNDS);

    // Invalid resource key for the pointcloud kind.
    for bad_key in [
        "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.png".to_string(),
        "4c2f2e0a5f3d9b7c1e8a6d4b2c0f9e71.LAS".to_string(),
        "../scan.las".to_string(),
    ] {
        let mut bad_resource = cloud_geometry();
        if let SemanticGeometry::PointCloud { resource, .. } = &mut bad_resource {
            *resource = Some(bad_key);
        }
        assert_invalid(bad_resource, REASON_POINTCLOUD_RESOURCE);
    }

    // A point cloud with no points is refused.
    let mut empty_cloud = cloud_geometry();
    if let SemanticGeometry::PointCloud { point_count, .. } = &mut empty_cloud {
        *point_count = 0;
    }
    assert_invalid(empty_cloud, REASON_POINTCLOUD_POINT_COUNT);
}

#[test]
fn bounds_transform_the_eight_local_corners_through_stored_and_outer_transforms() {
    let geometry = cloud_geometry();
    let mut local = BoundsAccumulator::new();
    local.add_geometry(&geometry);
    let (min, max) = local.finish().expect("bounds");
    // Local box (0..1, 0..2, 0..3) rotated 90 degrees about Z and shifted +5 X:
    // X = 5 - y in 3..=5, Y = x in 0..=1, Z in 0..=3.
    assert_eq!(min, p(3.0, 0.0, 0.0));
    assert_eq!(
        max,
        Point3 {
            x: 5.0,
            y: 1.0,
            z: 3.0
        }
    );

    // An outer transform composes after the stored local->world transform.
    let outer = Transform3::translation(p(0.0, 10.0, -2.0));
    let mut nested = BoundsAccumulator::new();
    nested.add_geometry_transformed(&geometry, &outer);
    let (min, max) = nested.finish().expect("nested bounds");
    assert_eq!(min, p(3.0, 10.0, -2.0));
    assert_eq!(
        max,
        Point3 {
            x: 5.0,
            y: 11.0,
            z: 1.0
        }
    );
}

#[test]
fn transforming_composes_the_outer_transform_onto_the_stored_one() {
    let geometry = cloud_geometry();
    let outer = Transform3::translation(p(1.0, 2.0, 3.0));
    let moved = crate::transform_geometry(&geometry, &outer).expect("point cloud transforms");
    let SemanticGeometry::PointCloud {
        resource,
        transform,
        bounds_min,
        bounds_max,
        point_count,
        visible,
    } = moved
    else {
        panic!("expected point cloud");
    };
    let SemanticGeometry::PointCloud {
        transform: stored,
        bounds_min: want_min,
        bounds_max: want_max,
        point_count: want_count,
        visible: want_visible,
        ..
    } = geometry
    else {
        unreachable!()
    };
    assert_eq!(resource.as_deref(), Some(CLOUD_KEY));
    assert_eq!(transform, outer.matrix_mul(&stored));
    // Local bounds stay local; they are not mutated by the outer transform.
    assert_eq!(bounds_min, want_min);
    assert_eq!(bounds_max, want_max);
    assert_eq!(point_count, want_count);
    assert_eq!(visible, want_visible);
    // The composed transform maps a local point through storage then outer.
    let local = p(1.0, 2.0, 3.0);
    let expected = outer.apply_point(stored.apply_point(local));
    let actual = transform.apply_point(local);
    assert_eq!(actual, expected);
}

#[test]
fn snapshot_round_trip_preserves_pointcloud_entity_and_resource() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .expect("layer");
    builder
        .insert_resource(
            BundledKind::PointCloud,
            CLOUD_KEY,
            "scan.las",
            cloud_bytes(),
        )
        .expect("resource");
    builder
        .insert_entity(cloud_entity(1, cloud_geometry()))
        .expect("entity");
    let db = builder.finish().expect("database");

    let snapshot = db
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            Revision(1),
        )
        .expect("snapshot");
    assert!(snapshot.has_point_cloud());
    assert_eq!(
        snapshot.resource_names[&(BundledKind::PointCloud, CLOUD_KEY.to_string())],
        "scan.las"
    );

    let hydrated = DrawingDatabase::from_snapshot(&snapshot).expect("hydrate");
    let entity = hydrated.entity(EntityId(1)).expect("point-cloud entity");
    assert_eq!(entity.geometry, cloud_geometry());
    assert_eq!(
        hydrated
            .resource(BundledKind::PointCloud, CLOUD_KEY)
            .map(|bytes| &bytes[..]),
        Some(&cloud_bytes()[..])
    );
    assert_eq!(
        hydrated.resource_name(BundledKind::PointCloud, CLOUD_KEY),
        Some("scan.las")
    );

    // Snapshot -> database -> snapshot is a fixed point, bytes included.
    let again = hydrated
        .snapshot(
            UnitContext::drawing_units(),
            DocumentIdentity::Temporary(1),
            Vec::new(),
            Revision(1),
        )
        .expect("second snapshot");
    assert_eq!(again, snapshot);
    assert!(again.bytes_equal(&snapshot));
}
