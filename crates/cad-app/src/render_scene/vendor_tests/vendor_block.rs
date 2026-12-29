
#[test]
pub(crate) fn a_vendor_block_reference_expands_the_imported_block() {
    let db = db_with_symbol_block();
    let store = VendorRepresentationStore::new(
        12,
        vec![VendorEntityPrimitives {
            handle: 0x2C,
            primitives: vec![VendorPrimitive::Block {
                block: 0xABCD,
                origin: Point3 {
                    x: 10.0,
                    y: 20.0,
                    z: 0.0,
                },
                scale: Point3 {
                    x: 2.0,
                    y: 2.0,
                    z: 1.0,
                },
                rotation: 0.0,
            }],
        }],
    );
    let (delta, stats) = build_scene_stats_with_vendor(
        &db,
        TaskStamp::new(DocumentId(73), 0),
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        Some(&store),
    )
    .expect("scene");
    assert!(
        stats.fragments_in >= 1,
        "the block member became a fragment"
    );
    let batch = delta
        .added
        .iter()
        .find(|batch| {
            batch
                .sources
                .iter()
                .any(|source| source.entity == EntityId(1))
        })
        .expect("the block geometry is sourced to the TCH entity");
    let absolute: Vec<[f64; 2]> = batch
        .vertices
        .iter()
        .map(|vertex| {
            [
                batch.local_origin.x + vertex[0] as f64,
                batch.local_origin.y + vertex[1] as f64,
            ]
        })
        .collect();
    assert!(
        absolute
            .iter()
            .any(|point| { (point[0] - 10.0).abs() < 1e-6 && (point[1] - 20.0).abs() < 1e-6 }),
        "the insert origin is applied: {absolute:?}"
    );
    assert!(
        absolute
            .iter()
            .any(|point| { (point[0] - 12.0).abs() < 1e-6 && (point[1] - 20.0).abs() < 1e-6 }),
        "the x scale is applied: {absolute:?}"
    );
}
#[test]
pub(crate) fn a_vendor_block_reference_with_an_unknown_handle_draws_nothing() {
    let db = db_with_symbol_block();
    let store = VendorRepresentationStore::new(
        13,
        vec![VendorEntityPrimitives {
            handle: 0x2C,
            primitives: vec![VendorPrimitive::Block {
                block: 0xDEAD,
                origin: Point3 {
                    x: 10.0,
                    y: 20.0,
                    z: 0.0,
                },
                scale: Point3 {
                    x: 1.0,
                    y: 1.0,
                    z: 1.0,
                },
                rotation: 0.0,
            }],
        }],
    );
    let (_delta, stats) = build_scene_stats_with_vendor(
        &db,
        TaskStamp::new(DocumentId(73), 0),
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        Some(&store),
    )
    .expect("scene");
    assert_eq!(stats.fragments_in, 0, "no invented geometry");
}
#[test]
pub(crate) fn a_vendor_block_affine_shear_maps_the_member_and_subtracts_the_base_point() {
    let db = db_with_symbol_block_line(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.5,
            y: 0.0,
            z: 0.0,
        },
    );
    let store = VendorRepresentationStore::new(
        21,
        vec![VendorEntityPrimitives {
            handle: 0x2C,
            primitives: vec![VendorPrimitive::BlockAffine {
                block: 0xABCD,
                origin: Point3 {
                    x: 10.0,
                    y: 20.0,
                    z: 0.0,
                },
                x_axis: Point3 {
                    x: 1.0,
                    y: 1.0,
                    z: 0.0,
                },
                y_axis: Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                z_axis: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            }],
        }],
    );
    let (delta, stats) = build_scene_stats_with_vendor(
        &db,
        TaskStamp::new(DocumentId(75), 0),
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        Some(&store),
    )
    .expect("scene");
    assert!(stats.fragments_in >= 1);
    let batch = delta
        .added
        .iter()
        .find(|batch| {
            batch
                .sources
                .iter()
                .any(|source| source.entity == EntityId(1))
        })
        .expect("the block geometry is sourced to the TCH entity");
    let absolute: Vec<[f64; 3]> = batch
        .vertices
        .iter()
        .map(|vertex| {
            [
                batch.local_origin.x + vertex[0] as f64,
                batch.local_origin.y + vertex[1] as f64,
                batch.local_origin.z + vertex[2] as f64,
            ]
        })
        .collect();
    // Local (0,0,0) - base (0.5,0,0) = (-0.5,0,0); xAxis (1,1,0) -> (9.5,19.5,0).
    assert!(
        absolute.iter().any(|point| (point[0] - 9.5).abs() < 1e-5
            && (point[1] - 19.5).abs() < 1e-5
            && point[2].abs() < 1e-5),
        "shear and base point apply: {absolute:?}"
    );
    // Local (1,0,0) - base = (0.5,0,0); xAxis -> (10.5,20.5,0).
    assert!(
        absolute.iter().any(|point| (point[0] - 10.5).abs() < 1e-5
            && (point[1] - 20.5).abs() < 1e-5
            && point[2].abs() < 1e-5),
        "the sheared far endpoint is exact: {absolute:?}"
    );
}
#[test]
pub(crate) fn a_vendor_block_affine_rotates_about_x_by_ninety_degrees() {
    let db = db_with_symbol_block_line(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        },
    );
    let store = VendorRepresentationStore::new(
        22,
        vec![VendorEntityPrimitives {
            handle: 0x2C,
            primitives: vec![VendorPrimitive::BlockAffine {
                block: 0xABCD,
                origin: Point3 {
                    x: 10.0,
                    y: 20.0,
                    z: 30.0,
                },
                // Rotation about X by +90 degrees: Y -> +Z, Z -> -Y.
                x_axis: Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                y_axis: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                z_axis: Point3 {
                    x: 0.0,
                    y: -1.0,
                    z: 0.0,
                },
            }],
        }],
    );
    let (delta, stats) = build_scene_stats_with_vendor(
        &db,
        TaskStamp::new(DocumentId(76), 0),
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        Some(&store),
    )
    .expect("scene");
    assert!(stats.fragments_in >= 1);
    let batch = delta
        .added
        .iter()
        .find(|batch| {
            batch
                .sources
                .iter()
                .any(|source| source.entity == EntityId(1))
        })
        .expect("the block geometry is sourced to the TCH entity");
    let absolute: Vec<[f64; 3]> = batch
        .vertices
        .iter()
        .map(|vertex| {
            [
                batch.local_origin.x + vertex[0] as f64,
                batch.local_origin.y + vertex[1] as f64,
                batch.local_origin.z + vertex[2] as f64,
            ]
        })
        .collect();
    assert!(
        absolute.iter().any(|point| (point[0] - 10.0).abs() < 1e-5
            && (point[1] - 20.0).abs() < 1e-5
            && (point[2] - 30.0).abs() < 1e-5),
        "the insertion origin maps the block origin: {absolute:?}"
    );
    // Local (0,1,0) maps to origin + yAxis = (10,20,31).
    assert!(
        absolute.iter().any(|point| (point[0] - 10.0).abs() < 1e-5
            && (point[1] - 20.0).abs() < 1e-5
            && (point[2] - 31.0).abs() < 1e-5),
        "rotation about X maps local Y to world Z: {absolute:?}"
    );
}
#[test]
pub(crate) fn a_vendor_block_affine_with_an_unknown_handle_draws_nothing() {
    let db = db_with_symbol_block();
    let store = VendorRepresentationStore::new(
        23,
        vec![VendorEntityPrimitives {
            handle: 0x2C,
            primitives: vec![VendorPrimitive::BlockAffine {
                block: 0xDEAD,
                origin: Point3 {
                    x: 10.0,
                    y: 20.0,
                    z: 0.0,
                },
                x_axis: Point3 {
                    x: 1.0,
                    y: 0.0,
                    z: 0.0,
                },
                y_axis: Point3 {
                    x: 0.0,
                    y: 1.0,
                    z: 0.0,
                },
                z_axis: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
            }],
        }],
    );
    let (_delta, stats) = build_scene_stats_with_vendor(
        &db,
        TaskStamp::new(DocumentId(77), 0),
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        Some(&store),
    )
    .expect("scene");
    assert_eq!(stats.fragments_in, 0, "no invented geometry");
}
/// A TCH source entity (handle `2C`) plus one imported block (`0xABCD`) whose
/// single member is a line from `start` to `end` in block-local coordinates.
fn db_with_symbol_block_line(start: Point3, end: Point3, base: Point3) -> cad_db::DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(12));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_block(cad_db::BlockDefinition {
            id: cad_domain::BlockId(1),
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    builder
        .set_block_metadata(cad_domain::BlockId(1), "SYM", base)
        .unwrap();
    builder.set_block_source_handle(cad_domain::BlockId(1), 0xABCD);
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(2),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(2),
            layer: LayerId(0),
            space: SpaceId::Block(cad_domain::BlockId(1)),
            geometry: SemanticGeometry::Line { start, end },
            draw_order: 0,
        })
        .unwrap();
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
