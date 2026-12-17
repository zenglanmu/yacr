//! Point-cloud representation: a decoded `PointCloud` entity becomes
//! `DisplayPrimitive::Points` batches with the entity transform applied, and
//! unresolved/invisible clouds are reported explicitly rather than fabricated.

#![allow(unused_imports, unused_macros)]
use super::*;

use cad_resources::pointcloud::{
    decode_point_cloud, point_cloud_resource_key, DecodedPointCloudCache, PointCloudFormat,
};

fn point_cloud_db(resource: Option<&str>, visible: bool) -> cad_db::DrawingDatabase {
    let geometry = SemanticGeometry::PointCloud {
        resource: resource.map(str::to_string),
        transform: Transform3::translation(p3(1.0, 2.0, 3.0)),
        bounds_min: p3(0.0, 0.0, 0.0),
        bounds_max: p3(10.0, 10.0, 10.0),
        point_count: 3,
        visible,
    };
    geometry_db(entity(1, geometry))
}

fn point_cloud_context(cache: DecodedPointCloudCache) -> RepresentationContext {
    context().with_point_clouds(Arc::new(cache))
}

fn decoded_sample() -> (String, cad_resources::pointcloud::DecodedPointCloud) {
    let bytes = b"0 0 0 255 0 0\n1 2 3 0 255 0\n4 5 6 255 255 255\n";
    let cloud = decode_point_cloud(bytes, Some(PointCloudFormat::Xyz)).expect("decode sample");
    let key = point_cloud_resource_key(bytes, PointCloudFormat::Xyz);
    (key, cloud)
}

fn points_of(rep: &DisplayRepresentation) -> Vec<Point3> {
    rep.fragments
        .iter()
        .flat_map(|fragment| match &fragment.primitive {
            DisplayPrimitive::Points(points) => points.iter().copied().collect::<Vec<_>>(),
            _ => panic!("expected only Points fragments"),
        })
        .collect()
}

#[test]
fn a_decoded_cloud_becomes_transformed_point_fragments() {
    let (key, cloud) = decoded_sample();
    let mut cache = DecodedPointCloudCache::new();
    cache.insert(cad_resources::ResourceKey(key.clone()), cloud);
    let db = point_cloud_db(Some(&key), true);
    let entity = db.entity(EntityId(1)).expect("entity");
    let rep = ProviderRegistry::with_default_provider()
        .build_expanded(&db, entity, &point_cloud_context(cache))
        .expect("representation");
    let mut points = points_of(&rep);
    points.sort_by(|a, b| (a.x, a.y, a.z).partial_cmp(&(b.x, b.y, b.z)).unwrap());
    assert_eq!(
        points,
        vec![p3(1.0, 2.0, 3.0), p3(2.0, 4.0, 6.0), p3(5.0, 7.0, 9.0)]
    );
    assert!(!rep.fragments.is_empty());
    assert!(!rep
        .diagnostics
        .iter()
        .any(|d| d.code == "pointcloud.resource_unresolved"));
}

#[test]
fn a_missing_or_undecoded_resource_is_reported_not_fabricated() {
    let (key, _cloud) = decoded_sample();
    let db = point_cloud_db(Some(&key), true);
    let entity = db.entity(EntityId(1)).expect("entity");
    let rep = ProviderRegistry::with_default_provider()
        .build_expanded(
            &db,
            entity,
            &point_cloud_context(DecodedPointCloudCache::new()),
        )
        .expect("representation");
    assert!(rep.fragments.is_empty());
    assert!(rep
        .diagnostics
        .iter()
        .any(|d| d.code == "pointcloud.resource_unresolved"));

    let db = point_cloud_db(None, true);
    let entity = db.entity(EntityId(1)).expect("entity");
    let rep = ProviderRegistry::with_default_provider()
        .build_expanded(&db, entity, &context())
        .expect("representation");
    assert!(rep.fragments.is_empty());
    assert!(rep
        .diagnostics
        .iter()
        .any(|d| d.code == "pointcloud.resource_unresolved"));
}

#[test]
fn an_invisible_cloud_emits_nothing() {
    let (key, cloud) = decoded_sample();
    let mut cache = DecodedPointCloudCache::new();
    cache.insert(cad_resources::ResourceKey(key.clone()), cloud);
    let db = point_cloud_db(Some(&key), false);
    let entity = db.entity(EntityId(1)).expect("entity");
    let rep = ProviderRegistry::with_default_provider()
        .build_expanded(&db, entity, &point_cloud_context(cache))
        .expect("representation");
    assert!(rep.fragments.is_empty());
}

#[test]
fn display_stride_is_one_under_budget_and_bounds_the_shown_count() {
    assert_eq!(crate::provider::point_cloud::display_stride(0), 1);
    assert_eq!(
        crate::provider::point_cloud::display_stride(
            crate::provider::point_cloud::MAX_DISPLAY_POINTS
        ),
        1
    );
    let over = crate::provider::point_cloud::MAX_DISPLAY_POINTS + 1;
    let stride = crate::provider::point_cloud::display_stride(over);
    assert_eq!(stride, 2);
    assert!(over.div_ceil(stride) <= crate::provider::point_cloud::MAX_DISPLAY_POINTS);
}
