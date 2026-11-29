#![allow(unused_imports, unused_macros)]
use super::*;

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
pub(crate) fn a_vendor_entity_inside_a_block_is_expanded_under_its_insert() {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(11));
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
    builder.set_block_source_handle(cad_domain::BlockId(1), 0xABCD);
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(2),
                type_key: "TCH_WALL".into(),
                revision: Revision(0),
                source_handle: Some("ABC".into()),
            },
            id: EntityId(2),
            layer: LayerId(0),
            space: SpaceId::Block(cad_domain::BlockId(1)),
            geometry: SemanticGeometry::Opaque {
                type_key: "TCH_WALL".into(),
                version: 0,
                payload: Vec::new(),
            },
            draw_order: 0,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(1),
                type_key: "INSERT".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Insert {
                block: cad_domain::BlockId(1),
                transform: cad_domain::Transform3::translation(Point3 {
                    x: 10.0,
                    y: 0.0,
                    z: 0.0,
                }),
                attributes: Vec::new(),
            },
            draw_order: 0,
        })
        .unwrap();
    let db = builder.finish().unwrap();
    let store = VendorRepresentationStore::new(
        14,
        vec![VendorEntityPrimitives {
            handle: 0xABC,
            primitives: vec![VendorPrimitive::Lines(vec![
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
            ])],
        }],
    );
    let (delta, _stats) = build_scene_stats_with_vendor(
        &db,
        TaskStamp::new(DocumentId(74), 0),
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        Some(&store),
    )
    .expect("scene");
    let batch = delta
        .added
        .iter()
        .find(|batch| {
            batch.sources.iter().any(|source| {
                source.entity == EntityId(2) && source.instance.0 == vec![EntityId(1)]
            })
        })
        .expect("the block member's derived geometry carries its instance path");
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
    assert!(absolute
        .iter()
        .any(|point| { (point[0] - 10.0).abs() < 1e-6 && (point[1] - 0.0).abs() < 1e-6 }));
    assert!(absolute
        .iter()
        .any(|point| { (point[0] - 11.0).abs() < 1e-6 && (point[1] - 0.0).abs() < 1e-6 }));
}
#[test]
#[ignore]
pub(crate) fn a_real_block_containing_tch_entities_expands_them() {
    use cad_connector_acadrust::Importer as _;

    let Ok(path) = std::env::var("YACR_TEST_DWG") else {
        return;
    };
    let bytes = std::fs::read(path).expect("read fixture");
    let request = cad_connector_acadrust::ImportRequest {
        document: DocumentId(1),
        database: DatabaseId(1),
        bytes: std::sync::Arc::from(bytes),
        limits: cad_connector_acadrust::ImportLimits::default(),
        generation: 0,
        xref: None,
    };
    let drawing = cad_connector_acadrust::AcadrustImporter::new()
        .import(&request, &|| false)
        .expect("import");
    // A model-space INSERT whose block owns a TCH member that the vendor pass
    // also extracted. This is the real shape the walker must reach.
    let vendor_handles: std::collections::HashSet<u64> = drawing
        .vendor_records
        .iter()
        .map(|record| record.handle)
        .collect();
    let mut found: Option<(EntityId, EntityId, u64)> = None;
    for insert in drawing.database.model_space() {
        let SemanticGeometry::Insert { block, .. } = &insert.geometry else {
            continue;
        };
        let Some(definition) = drawing.database.block(*block) else {
            continue;
        };
        for member_id in &definition.entities {
            let Some(member) = drawing.database.entity(*member_id) else {
                continue;
            };
            let Some(handle) = member.object.source_handle.as_deref() else {
                continue;
            };
            let Ok(value) = u64::from_str_radix(handle, 16) else {
                continue;
            };
            if vendor_handles.contains(&value) {
                found = Some((insert.id, member.id, value));
                break;
            }
        }
        if found.is_some() {
            break;
        }
    }
    let (insert_id, member_id, handle) = found.expect("a real INSERT owns a TCH member");
    let store = VendorRepresentationStore::new(
        15,
        vec![VendorEntityPrimitives {
            handle,
            primitives: vec![VendorPrimitive::Lines(vec![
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
            ])],
        }],
    );
    let (delta, stats) = build_scene_stats_with_vendor(
        &drawing.database,
        TaskStamp::new(DocumentId(1), 0),
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        Some(&store),
    )
    .expect("scene");
    assert!(stats.fragments_in > 0);
    eprintln!(
        "real block insert {:?} member {:?} handle {:X} fragments={}",
        insert_id, member_id, handle, stats.fragments_in
    );
    assert!(delta.added.iter().any(|batch| batch
        .sources
        .iter()
        .any(|source| { source.entity == member_id && source.instance.0 == vec![insert_id] })));
}

// ---- Source-baked `invisible` entities are not assembled ----
pub(crate) fn line(id: u128, space: SpaceId, y: f64, draw_order: i64) -> DbEntity {
    DbEntity {
        object: DbObject {
            id: ObjectId(id),
            type_key: "AcDbLine".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(id),
        layer: LayerId(0),
        space,
        geometry: SemanticGeometry::Line {
            start: Point3 { x: 0.0, y, z: 0.0 },
            end: Point3 { x: 10.0, y, z: 0.0 },
        },
        draw_order,
    }
}
/// Layer 0 only, with model lines 1 (visible) and 2 (source-baked hidden).
pub(crate) fn db_with_baked_hidden_model_entity() -> DrawingDatabase {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(9));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(line(1, SpaceId::Model, 0.0, 1))
        .unwrap();
    builder
        .insert_entity(line(2, SpaceId::Model, 5.0, 2))
        .unwrap();
    builder.set_hidden_entities([EntityId(2)]).unwrap();
    builder.finish().unwrap()
}
#[test]
pub(crate) fn baked_hidden_model_entity_emits_no_batch() {
    let db = db_with_baked_hidden_model_entity();
    let (delta, stats) = build_scene_stats_with_vendor(
        &db,
        TaskStamp::new(DocumentId(73), 0),
        None,
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        None,
    )
    .unwrap();
    assert_eq!(stats.fragments_in, 1, "only the visible line is assembled");
    assert!(delta.added.iter().all(|batch| batch
        .sources
        .iter()
        .all(|source| source.entity != EntityId(2))));
}
