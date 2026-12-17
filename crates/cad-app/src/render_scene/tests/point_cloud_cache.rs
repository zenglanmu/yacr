#![allow(unused_imports, unused_macros)]
use super::*;

use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, EntityRenderAttributes, Layer};
use cad_domain::{
    BundledKind, DatabaseId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId,
    Transform3,
};

fn point_cloud_drawing() -> DrawingDatabase {
    let bytes: Arc<[u8]> = Arc::from(
        b"0 0 0 255 0 0\n1 2 3 0 255 0\n4 5 6 255 255 255\n"
            .to_vec()
            .into_boxed_slice(),
    );
    let key = cad_resources::pointcloud::point_cloud_resource_key(
        &bytes,
        cad_resources::pointcloud::PointCloudFormat::Xyz,
    );
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_resource(BundledKind::PointCloud, &key, &key, bytes)
        .unwrap();
    let id = EntityId(1);
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbPointCloud".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::PointCloud {
                resource: Some(key),
                transform: Transform3::identity(),
                bounds_min: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 0.0,
                },
                bounds_max: Point3 {
                    x: 4.0,
                    y: 5.0,
                    z: 6.0,
                },
                point_count: 3,
                visible: true,
            },
            draw_order: 0,
        })
        .unwrap();
    builder
        .set_entity_render_attributes(id, EntityRenderAttributes::default())
        .unwrap();
    builder.finish().unwrap()
}

#[test]
fn prepare_shared_decodes_point_clouds_once_and_reuses_the_cache() {
    let drawing = Arc::new(point_cloud_drawing());
    let layers = LayerOverrideSet::new();
    let mut controller = CadSceneController::default();
    controller
        .prepare_shared(
            Some(Arc::clone(&drawing)),
            DocumentId(1),
            None,
            &layers,
            SpaceSelection::Model,
        )
        .unwrap();
    let cache = controller
        .point_clouds
        .as_ref()
        .expect("point-cloud cache installed");
    assert_eq!(cache.len(), 1);
    let cache_ptr = Arc::as_ptr(cache) as usize;
    let delta = controller
        .ready
        .as_ref()
        .unwrap()
        .base
        .to_delta()
        .expect("resident delta");
    let line_vertices: usize = delta
        .added
        .iter()
        .filter(|batch| batch.topology == cad_scene::RenderTopology::Lines)
        .map(|batch| batch.vertices.len())
        .sum();
    assert_eq!(
        line_vertices, 6,
        "three points become three zero-length line pairs (two vertices each), one colour bucket per point; got {:?}",
        delta
            .added
            .iter()
            .map(|batch| (batch.topology, batch.vertices.len()))
            .collect::<Vec<_>>()
    );
    assert!(delta.added.iter().all(|batch| {
        batch.topology != cad_scene::RenderTopology::Lines || batch.vertices.len() == 2
    }));

    controller
        .prepare_shared(
            Some(Arc::clone(&drawing)),
            DocumentId(1),
            None,
            &layers,
            SpaceSelection::Model,
        )
        .unwrap();
    assert_eq!(
        controller
            .point_clouds
            .as_ref()
            .map(|cache| Arc::as_ptr(cache) as usize),
        Some(cache_ptr),
        "an unchanged drawing keeps the decoded cache and SceneVersion"
    );
}
