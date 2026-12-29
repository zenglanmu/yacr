#![allow(unused_imports, unused_macros)]
use super::*;

fn point(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

fn fit_db(lines: &[(Point3, Point3)], base: Point3) -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(21));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    let members: Vec<EntityId> = (0..lines.len() as u128)
        .map(|index| EntityId(10 + index))
        .collect();
    builder
        .insert_block(cad_db::BlockDefinition {
            id: cad_domain::BlockId(1),
            entities: members.clone(),
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(cad_domain::BlockId(1), "FIT", base)
        .unwrap();
    builder.set_block_source_handle(cad_domain::BlockId(1), 0xABCD);
    for (index, (start, end)) in lines.iter().enumerate() {
        let id = 10 + index as u128;
        builder
            .insert_entity(DbEntity {
                object: DbObject {
                    id: ObjectId(id),
                    type_key: "AcDbLine".into(),
                    revision: Revision(0),
                    source_handle: None,
                },
                id: EntityId(id),
                layer: LayerId(0),
                space: SpaceId::Block(cad_domain::BlockId(1)),
                geometry: SemanticGeometry::Line {
                    start: *start,
                    end: *end,
                },
                draw_order: 0,
            })
            .unwrap();
    }
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "TCH_OPENING".into(),
                revision: Revision(0),
                source_handle: Some("2C".into()),
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Opaque {
                type_key: "TCH_OPENING".into(),
                version: 0,
                payload: Vec::new(),
            },
            draw_order: 3,
        })
        .unwrap();
    builder.finish().unwrap()
}

fn scene_points(db: &DrawingDatabase, primitive: VendorPrimitive) -> Vec<[f64; 3]> {
    let store = VendorRepresentationStore::new(
        31,
        vec![VendorEntityPrimitives {
            handle: 0x2C,
            primitives: vec![primitive],
        }],
    );
    let (delta, _stats) = build_scene_stats_with_vendor(
        db,
        TaskStamp::new(DocumentId(81), 0),
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        Some(&store),
    )
    .expect("scene");
    let mut points = Vec::new();
    for batch in delta.added.iter().filter(|batch| {
        batch
            .sources
            .iter()
            .any(|source| source.entity == EntityId(1))
    }) {
        for vertex in &batch.vertices {
            points.push([
                batch.local_origin.x + vertex[0] as f64,
                batch.local_origin.y + vertex[1] as f64,
                batch.local_origin.z + vertex[2] as f64,
            ]);
        }
    }
    points
}

fn has_point(points: &[[f64; 3]], expected: [f64; 3]) -> bool {
    points.iter().any(|point| {
        (point[0] - expected[0]).abs() < 1e-4
            && (point[1] - expected[1]).abs() < 1e-4
            && (point[2] - expected[2]).abs() < 1e-4
    })
}

#[test]
pub(crate) fn a_block_fit_centres_the_scaled_bbox_and_rotates_about_z() {
    // Block extents are 2 x 4; target 10 x 20 gives scale (5, 5, 1).
    let db = fit_db(
        &[(point(0.0, 0.0, 0.0), point(2.0, 4.0, 0.0))],
        point(0.0, 0.0, 0.0),
    );
    let primitive = VendorPrimitive::BlockFit {
        block: 0xABCD,
        origin: point(100.0, 50.0, 7.0),
        target_size: point(10.0, 20.0, -1.0),
        rotation: std::f64::consts::FRAC_PI_2,
        anchor: crate::vendor::BLOCK_FIT_ANCHOR_CENTER_XY,
        flags: 0,
    };
    let points = scene_points(&db, primitive);
    // Centre (1,2)*5=(5,10); rotated 90 deg is (-10,5); placed origin is
    // (100,50,7)-(-10,5,0)=(110,45,7). Endpoint (2,4)->(90,55,7).
    assert!(has_point(&points, [110.0, 45.0, 7.0]), "start: {points:?}");
    assert!(has_point(&points, [90.0, 55.0, 7.0]), "end: {points:?}");
}

#[test]
pub(crate) fn a_block_fit_bottom_centre_anchor_ignores_z_and_uses_base_point() {
    // With base (1,2,1), local points (1,2,1)->(3,6,1) are q = (0,0,0)->(2,4,0).
    let db = fit_db(
        &[(point(1.0, 2.0, 1.0), point(3.0, 6.0, 1.0))],
        point(1.0, 2.0, 1.0),
    );
    let primitive = VendorPrimitive::BlockFit {
        block: 0xABCD,
        origin: point(100.0, 50.0, 9.0),
        target_size: point(10.0, 20.0, 3.0),
        rotation: 0.0,
        anchor: crate::vendor::BLOCK_FIT_ANCHOR_BOTTOM_CENTER,
        flags: 0,
    };
    let points = scene_points(&db, primitive);
    // q extents 2 x 4 x 0 -> scale (5,5,1); bottom-centre anchor q=(1,0)*5=(5,0)
    // -> placed origin (95,50,9); endpoints (95,50,9)/(105,70,9).
    assert!(has_point(&points, [95.0, 50.0, 9.0]), "start: {points:?}");
    assert!(has_point(&points, [105.0, 70.0, 9.0]), "end: {points:?}");
}

#[test]
pub(crate) fn a_block_fit_degenerate_extent_leaves_unit_scale_and_negative_target_is_explicit() {
    // The line has zero Y extent (constant y=5), so a positive Y target must
    // fall back to unit scale instead of dividing by zero.
    let db = fit_db(
        &[(point(0.0, 5.0, 0.0), point(2.0, 5.0, 0.0))],
        point(0.0, 0.0, 0.0),
    );
    let primitive = VendorPrimitive::BlockFit {
        block: 0xABCD,
        origin: point(0.0, 0.0, 0.0),
        target_size: point(10.0, 20.0, -2.0),
        rotation: 0.0,
        anchor: crate::vendor::BLOCK_FIT_ANCHOR_ORIGIN,
        flags: 0,
    };
    let points = scene_points(&db, primitive);
    // X fits 2 -> 10; Y stays unit scale so y=5; Z is the explicit -2 scale
    // and the geometry has z=0.
    assert!(has_point(&points, [0.0, 5.0, 0.0]), "start: {points:?}");
    assert!(has_point(&points, [10.0, 5.0, 0.0]), "end: {points:?}");
}

#[test]
pub(crate) fn a_block_fit_y_follow_x_flag_switches_on_tall_blocks() {
    // Tall block: extent 2 x 4, target X 10 => scaleX 5 and scaleY 5.
    let tall = fit_db(
        &[(point(0.0, 0.0, 0.0), point(2.0, 4.0, 0.0))],
        point(0.0, 0.0, 0.0),
    );
    let points = scene_points(
        &tall,
        VendorPrimitive::BlockFit {
            block: 0xABCD,
            origin: point(0.0, 0.0, 0.0),
            target_size: point(10.0, 0.0, 1.0),
            rotation: 0.0,
            anchor: crate::vendor::BLOCK_FIT_ANCHOR_ORIGIN,
            flags: crate::vendor::BLOCK_FIT_FLAG_Y_FOLLOW_X,
        },
    );
    assert!(has_point(&points, [0.0, 0.0, 0.0]), "start: {points:?}");
    assert!(has_point(&points, [10.0, 20.0, 0.0]), "end: {points:?}");

    // Wide block: extent 2 x 0.5, so Y stays at unit scale.
    let wide = fit_db(
        &[(point(0.0, 0.0, 0.0), point(2.0, 0.5, 0.0))],
        point(0.0, 0.0, 0.0),
    );
    let points = scene_points(
        &wide,
        VendorPrimitive::BlockFit {
            block: 0xABCD,
            origin: point(0.0, 0.0, 0.0),
            target_size: point(10.0, 0.0, 1.0),
            rotation: 0.0,
            anchor: crate::vendor::BLOCK_FIT_ANCHOR_ORIGIN,
            flags: crate::vendor::BLOCK_FIT_FLAG_Y_FOLLOW_X,
        },
    );
    assert!(has_point(&points, [10.0, 0.5, 0.0]), "wide end: {points:?}");
}

#[test]
pub(crate) fn a_block_fit_with_an_unknown_handle_draws_nothing() {
    let db = fit_db(
        &[(point(0.0, 0.0, 0.0), point(2.0, 4.0, 0.0))],
        point(0.0, 0.0, 0.0),
    );
    let primitive = VendorPrimitive::BlockFit {
        block: 0xDEAD,
        origin: point(10.0, 20.0, 0.0),
        target_size: point(10.0, 20.0, -1.0),
        rotation: 0.0,
        anchor: crate::vendor::BLOCK_FIT_ANCHOR_CENTER_XY,
        flags: 0,
    };
    let points = scene_points(&db, primitive);
    assert!(points.is_empty(), "no invented geometry: {points:?}");
}

#[test]
pub(crate) fn a_block_fit_mirror_flag_flips_the_block_axes() {
    // A real-size 3D door/window block (nominal 1200 x 100 x 1800, like the
    // `$TCHSYS$WIN3D` definition in TCH drawings) is fitted to the opening size.
    let db = fit_db(
        &[(point(0.0, 0.0, 0.0), point(1200.0, 100.0, 1800.0))],
        point(0.0, 0.0, 0.0),
    );
    let fitted = scene_points(
        &db,
        VendorPrimitive::BlockFit {
            block: 0xABCD,
            origin: point(0.0, 0.0, 0.0),
            target_size: point(900.0, 100.0, 1500.0),
            rotation: 0.0,
            anchor: crate::vendor::BLOCK_FIT_ANCHOR_ORIGIN,
            flags: 0,
        },
    );
    assert!(has_point(&fitted, [0.0, 0.0, 0.0]), "start: {fitted:?}");
    assert!(
        has_point(&fitted, [900.0, 100.0, 1500.0]),
        "fitted end: {fitted:?}"
    );

    let mirrored = scene_points(
        &db,
        VendorPrimitive::BlockFit {
            block: 0xABCD,
            origin: point(0.0, 0.0, 0.0),
            target_size: point(900.0, 100.0, 1500.0),
            rotation: 0.0,
            anchor: crate::vendor::BLOCK_FIT_ANCHOR_ORIGIN,
            flags: crate::vendor::BLOCK_FIT_FLAG_MIRROR_X | crate::vendor::BLOCK_FIT_FLAG_MIRROR_Y,
        },
    );
    assert!(
        has_point(&mirrored, [-900.0, -100.0, 1500.0]),
        "mirrored end: {mirrored:?}"
    );
    assert!(
        !has_point(&mirrored, [900.0, 100.0, 1500.0]),
        "unmirrored corner must not survive: {mirrored:?}"
    );
}
