#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn drawing_transform_insert_composes_onto_the_instance() {
    let mut db = writable_db();
    let insert = DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbBlockReference".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(point(1.0, 0.0)),
            attributes: Vec::new(),
        },
        draw_order: 1,
    };
    db.apply_drawing_changes("seed", TransactionId(1), vec![(EntityId(1), Some(insert))])
        .unwrap();
    let mut tx = db
        .begin_drawing_transaction("move", TransactionId(2))
        .unwrap();
    tx.transform_entity(EntityId(1), &Transform3::translation(point(5.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    match &db.entity(EntityId(1)).unwrap().geometry {
        SemanticGeometry::Insert { transform, .. } => {
            let p = transform.apply_point(point(0.0, 0.0));
            assert_eq!(p, point(6.0, 0.0));
        }
        other => panic!("unexpected {other:?}"),
    }
}
#[test]
pub(crate) fn drawing_delete_cleans_block_membership_and_render_attributes() {
    let mut db = writable_db();
    // A block-member entity plus a model insert referencing the block.
    let mut member = line_entity(10, point(0.0, 0.0), point(1.0, 0.0));
    member.space = SpaceId::Block(BlockId(0));
    db.apply_drawing_changes("seed", TransactionId(1), vec![(EntityId(10), Some(member))])
        .unwrap();
    // Insert path auto-registered membership.
    assert!(db
        .block(BlockId(0))
        .unwrap()
        .entities
        .contains(&EntityId(10)));

    db.apply_drawing_changes(
        "attrs",
        TransactionId(2),
        vec![(
            EntityId(10),
            Some({
                let mut m = db.entity(EntityId(10)).unwrap().clone();
                m.draw_order = 5;
                m
            }),
        )],
    )
    .unwrap();
    assert!(db.entity_render_attributes(EntityId(10)).color == EntityColor::ByLayer);

    let mut tx = db
        .begin_drawing_transaction("delete", TransactionId(3))
        .unwrap();
    tx.delete_entity(EntityId(10)).unwrap();
    let changes = tx.commit().unwrap();
    assert_eq!(changes.changes, vec![ObjectChange::Delete(ObjectId(10))]);
    assert!(db.entity(EntityId(10)).is_none());
    assert!(!db
        .block(BlockId(0))
        .unwrap()
        .entities
        .contains(&EntityId(10)));
}
#[test]
pub(crate) fn drawing_delete_prunes_dynamic_visibility_lists() {
    use crate::tables::{DynamicBlockState, DynamicBlockVisibility};
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(10), EntityId(11)],
        dynamic_visibility: None,
    })
    .unwrap();
    for id in [10u128, 11] {
        let mut e = raw_entity(
            id,
            SpaceId::Block(BlockId(0)),
            SemanticGeometry::Point(point(id as f64, 0.0)),
        );
        e.layer = LayerId(0);
        b.insert_entity(e).unwrap();
    }
    b.set_block_dynamic_visibility(
        BlockId(0),
        DynamicBlockVisibility {
            member_entities: vec![EntityId(10), EntityId(11)],
            states: vec![DynamicBlockState {
                name: "A".into(),
                entities: vec![EntityId(10)],
            }],
            active_state: None,
        },
    )
    .unwrap();
    let mut db = b.finish().unwrap();

    let mut tx = db
        .begin_drawing_transaction("delete", TransactionId(1))
        .unwrap();
    tx.delete_entity(EntityId(10)).unwrap();
    tx.commit().unwrap();
    let vis = db.block_dynamic_visibility(BlockId(0)).unwrap();
    assert!(!vis.member_entities.contains(&EntityId(10)));
    assert!(!vis.states[0].entities.contains(&EntityId(10)));
    assert!(vis.member_entities.contains(&EntityId(11)));
}
#[test]
pub(crate) fn drawing_id_allocation_is_monotonic_and_never_reuses_a_deleted_id() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(line_entity(7, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    let mut db = b.finish().unwrap();
    // Initialised from the largest existing id.
    assert_eq!(db.next_entity_id(), EntityId(8));

    let first = db.allocate_entity_id();
    let second = db.allocate_entity_id();
    assert_eq!(first, EntityId(8));
    assert_eq!(second, EntityId(9));
    assert_eq!(db.next_entity_id(), EntityId(10));

    // Insert id 8 then delete it; the allocator must not hand out 8 again.
    let mut e = line_entity(8, point(0.0, 0.0), point(1.0, 0.0));
    e.layer = LayerId(0);
    db.apply_drawing_changes("seed", TransactionId(1), vec![(EntityId(8), Some(e))])
        .unwrap();
    db.apply_drawing_changes("del", TransactionId(2), vec![(EntityId(8), None)])
        .unwrap();
    assert!(db.entity(EntityId(8)).is_none());
    assert_eq!(db.allocate_entity_id(), EntityId(10));
}
#[test]
pub(crate) fn drawing_builder_initialises_allocator_from_block_members_too() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    let mut member = line_entity(50, point(0.0, 0.0), point(1.0, 0.0));
    member.space = SpaceId::Block(BlockId(0));
    member.layer = LayerId(0);
    b.insert_entity(member).unwrap();
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(50)],
        dynamic_visibility: None,
    })
    .unwrap();
    let db = b.finish().unwrap();
    assert_eq!(db.next_entity_id(), EntityId(51));
}
#[test]
pub(crate) fn drawing_scene_identity_changes_on_every_write() {
    let mut db = writable_db();
    let identity0 = db.scene_identity();
    db.apply_drawing_changes(
        "insert",
        TransactionId(1),
        vec![(
            EntityId(1),
            Some(line_entity(1, point(0.0, 0.0), point(1.0, 0.0))),
        )],
    )
    .unwrap();
    let identity1 = db.scene_identity();
    assert_ne!(identity0, identity1);

    let changeset = db
        .apply_drawing_changes(
            "update",
            TransactionId(2),
            vec![(
                EntityId(1),
                Some(line_entity(1, point(0.0, 0.0), point(9.0, 0.0))),
            )],
        )
        .unwrap();
    assert_eq!(changeset.after, Revision(2));
    let identity2 = db.scene_identity();
    assert_ne!(identity1, identity2);

    db.apply_drawing_changes("delete", TransactionId(3), vec![(EntityId(1), None)])
        .unwrap();
    assert_ne!(db.scene_identity(), identity2);
}
#[test]
pub(crate) fn drawing_insert_into_block_auto_registers_membership() {
    let mut db = writable_db();
    let mut member = line_entity(20, point(0.0, 0.0), point(1.0, 0.0));
    member.space = SpaceId::Block(BlockId(0));
    db.apply_drawing_changes("seed", TransactionId(1), vec![(EntityId(20), Some(member))])
        .unwrap();
    assert!(db
        .block(BlockId(0))
        .unwrap()
        .entities
        .contains(&EntityId(20)));
}
#[test]
pub(crate) fn drawing_reason_is_required() {
    let mut db = writable_db();
    match db.begin_drawing_transaction("   ", TransactionId(1)) {
        Err(CadError::InvalidInput(_)) => {}
        Err(other) => panic!("unexpected error {other:?}"),
        Ok(_) => panic!("an empty reason must be rejected"),
    }
}
#[test]
pub(crate) fn drawing_validate_geometry_covers_supported_kinds() {
    // A representative valid geometry of each supported kind passes.
    let valid = vec![
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 0.0), point(1.0, 0.0)],
            bulges: vec![0.0, 0.0],
            closed: false,
            width: 0.0,
        },
        SemanticGeometry::Circle {
            center: point(0.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 1.0,
        },
        SemanticGeometry::Arc {
            center: point(0.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 1.0,
            start: 0.0,
            sweep: 1.0,
        },
        SemanticGeometry::Ellipse {
            center: point(0.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            major_axis: point(2.0, 0.0),
            ratio: 0.5,
            start: 0.0,
            sweep: std::f64::consts::TAU,
        },
        SemanticGeometry::Spline {
            degree: 2,
            knots: vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            control_points: vec![point(0.0, 0.0), point(1.0, 1.0), point(2.0, 0.0)],
            weights: vec![1.0, 1.0, 1.0],
            closed: false,
        },
        SemanticGeometry::Point(point(3.0, 4.0)),
        SemanticGeometry::Text {
            text: "x".into(),
            position: point(0.0, 0.0),
            style: StyleId(0),
            height: 2.5,
            rotation: 0.0,
            font: None,
            h_align: TextAlignH::Left,
            v_align: TextAlignV::Baseline,
            wrap_width: None,
            width_factor: 1.0,
            line_spacing: cad_domain::TextLineSpacing::default(),
            mirrored: false,
        },
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        SemanticGeometry::Mesh(Mesh {
            vertices: vec![point(0.0, 0.0), point(1.0, 0.0), point(0.0, 1.0)],
            triangles: vec![[0, 1, 2]],
            normals: Vec::new(),
            face_sources: Vec::new(),
            colors: Vec::new(),
            uvs: Vec::new(),
            texture: None,
            pbr: None,
        }),
        SemanticGeometry::Image {
            origin: point(0.0, 0.0),
            u: point(0.5, 0.0),
            v: point(0.0, 0.5),
            pixels: [640.0, 480.0],
            file: Some("logo.png".into()),
            clip: None,
            visible: true,
            adjust: ImageAdjust::default(),
        },
        SemanticGeometry::Mask {
            boundary: vec![point(0.0, 0.0), point(2.0, 0.0), point(2.0, 2.0)],
            inverted: false,
        },
    ];
    for geometry in valid {
        crate::validate_geometry(&geometry)
            .unwrap_or_else(|e| panic!("expected valid, got {e:?} for {geometry:?}"));
    }

    // The same kinds with degenerate values are rejected.
    assert!(crate::validate_geometry(&SemanticGeometry::Mesh(Mesh {
        vertices: vec![point(0.0, 0.0), point(1.0, 0.0), point(0.0, 1.0)],
        triangles: vec![[0, 1, 99]],
        normals: Vec::new(),
        face_sources: Vec::new(),
        colors: Vec::new(),
        uvs: Vec::new(),
        texture: None,
        pbr: None,
    }))
    .is_err());
    assert!(crate::validate_geometry(&SemanticGeometry::Spline {
        degree: 2,
        knots: vec![0.0],
        control_points: vec![point(0.0, 0.0)],
        weights: Vec::new(),
        closed: false,
    })
    .is_err());
    assert!(crate::validate_geometry(&SemanticGeometry::Ellipse {
        center: point(0.0, 0.0),
        normal: Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0
        },
        major_axis: point(0.0, 0.0),
        ratio: 0.5,
        start: 0.0,
        sweep: 1.0,
    })
    .is_err());
}
