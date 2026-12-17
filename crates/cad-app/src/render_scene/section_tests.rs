//! A document section plane really clips the assembled model batches.

use super::*;
use cad_db::{DbEntity, DbObject, DrawingDatabaseBuilder, Layer};
use cad_domain::section::SectionPlane;
use cad_domain::{DocumentId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId, TaskStamp};

fn document(plane: Option<SectionPlane>) -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: cad_domain::EntityId(1),
            layer: cad_domain::LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: -1.0,
                },
                end: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            },
            draw_order: 0,
        })
        .unwrap();
    builder.set_section_plane(plane).unwrap();
    builder.finish().unwrap()
}

fn max_world_z(delta: &cad_scene::SceneDelta) -> f64 {
    delta
        .added
        .iter()
        .flat_map(|batch| {
            batch
                .vertices
                .iter()
                .map(move |v| batch.local_origin.z + f64::from(v[2]))
        })
        .fold(f64::NEG_INFINITY, f64::max)
}

fn z_plane(active: bool) -> SectionPlane {
    SectionPlane::new(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
    )
    .unwrap()
    .with_active(active)
}

#[test]
fn an_active_section_plane_clips_the_model_batches() {
    let delta = build_scene(
        &document(Some(z_plane(true))),
        TaskStamp::new(DocumentId(1), 0),
    )
    .expect("scene");
    assert!(!delta.added.is_empty());
    assert!(
        max_world_z(&delta) <= 1.0e-5,
        "the above-plane half must be clipped, got {}",
        max_world_z(&delta)
    );
}

#[test]
fn a_paused_or_absent_plane_leaves_the_model_intact() {
    for plane in [None, Some(z_plane(false))] {
        let delta = build_scene(&document(plane), TaskStamp::new(DocumentId(1), 0)).expect("scene");
        assert!(
            (max_world_z(&delta) - 1.0).abs() < 1.0e-5,
            "an inactive/absent plane must not clip, got {}",
            max_world_z(&delta)
        );
    }
}

fn mesh_crossing_the_cut() -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(cad_domain::DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: cad_domain::LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(2),
                type_key: "AcDbMesh".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: cad_domain::EntityId(2),
            layer: cad_domain::LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Mesh(cad_domain::Mesh {
                vertices: vec![
                    Point3 {
                        x: 0.0,
                        y: 0.0,
                        z: -1.0,
                    },
                    Point3 {
                        x: 1.0,
                        y: 0.0,
                        z: -1.0,
                    },
                    Point3 {
                        x: 0.0,
                        y: 1.0,
                        z: 1.0,
                    },
                ],
                triangles: vec![[0, 1, 2]],
                ..cad_domain::Mesh::default()
            }),
            draw_order: 0,
        })
        .unwrap();
    builder.finish().unwrap()
}

#[test]
fn a_plan_crop_clips_the_model_to_the_rectangular_view_boundary() {
    let database = mesh_crossing_the_cut();
    let display = super::DisplaySettings {
        plan_cut_micrometres: Some(0),
        plan_crop_micrometres: Some([0, 0, 500_000, 2_000_000]),
        ..super::DisplaySettings::default()
    };
    let (delta, _stats, _ranges) = super::assembly::build_scene_stats_with_vendor_indexed(
        &database,
        TaskStamp::new(DocumentId(1), 0),
        None,
        None,
        &crate::layers::LayerOverrideSet::new(),
        cad_representation::SpaceSelection::Model,
        None,
        display,
        None,
    )
    .expect("scene");
    let max_x = delta
        .added
        .iter()
        .filter(|batch| batch.topology == cad_scene::RenderTopology::Mesh)
        .flat_map(|batch| {
            batch
                .vertices
                .iter()
                .map(move |vertex| batch.local_origin.x + f64::from(vertex[0]))
        })
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(max_x <= 0.500_001, "crop keeps x <= 0.5, got {max_x}");
}

#[test]
fn a_plan_cut_clips_above_the_plane_and_appends_one_contour_batch() {
    let database = mesh_crossing_the_cut();
    let display = super::DisplaySettings {
        plan_cut_micrometres: Some(0),
        ..super::DisplaySettings::default()
    };
    let (delta, _stats, _ranges) = super::assembly::build_scene_stats_with_vendor_indexed(
        &database,
        TaskStamp::new(DocumentId(1), 0),
        None,
        None,
        &crate::layers::LayerOverrideSet::new(),
        cad_representation::SpaceSelection::Model,
        None,
        display,
        None,
    )
    .expect("scene");
    assert!(
        max_world_z(&delta) <= 1.0e-5,
        "the above-plane half must be clipped, got {}",
        max_world_z(&delta)
    );
    let contours: Vec<_> = delta
        .added
        .iter()
        .filter(|batch| batch.topology == cad_scene::RenderTopology::Lines)
        .collect();
    assert_eq!(contours.len(), 1, "one cut contour batch");
    assert_eq!(contours[0].vertices.len(), 2, "one segment");
    assert_eq!(contours[0].color, [0.5, 0.5, 0.5]);
    assert_eq!(contours[0].draw_order, 899_000);
}
