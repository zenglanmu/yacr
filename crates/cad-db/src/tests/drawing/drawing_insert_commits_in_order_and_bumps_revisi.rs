#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn drawing_insert_commits_in_order_and_bumps_revision() {
    let mut db = writable_db();
    let mut tx = db
        .begin_drawing_transaction("create line", TransactionId(7))
        .unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    tx.insert_entity(line_entity(2, point(0.0, 0.0), point(0.0, 1.0)))
        .unwrap();
    assert_eq!(tx.staged_len(), 2);
    let changes = tx.commit().unwrap();
    assert_eq!(changes.before, Revision(0));
    assert_eq!(changes.after, Revision(1));
    assert_eq!(db.revision(), Revision(1));
    // Caller staging order is preserved, even though ids are not sorted.
    assert_eq!(
        changes.changes,
        vec![
            ObjectChange::Insert(ObjectId(1)),
            ObjectChange::Insert(ObjectId(2)),
        ]
    );
    assert!(changes.follows(DatabaseId(1), Revision(0)));
}
#[test]
pub(crate) fn drawing_empty_transaction_is_a_noop() {
    let mut db = writable_db();
    let before = db.revision();
    let tx = db
        .begin_drawing_transaction("nothing", TransactionId(1))
        .unwrap();
    let changes = tx.commit().unwrap();
    assert!(changes.is_empty());
    assert_eq!(changes.before, changes.after);
    assert_eq!(changes.before, before);
    assert_eq!(db.revision(), before);
    assert_eq!(db.entity_count(), 0);
}
#[test]
pub(crate) fn drawing_rollback_leaves_no_state() {
    let mut db = writable_db();
    {
        let mut tx = db
            .begin_drawing_transaction("edit", TransactionId(1))
            .unwrap();
        tx.insert_entity(line_entity(1, point(0.0, 0.0), point(1.0, 0.0)))
            .unwrap();
        assert_eq!(tx.staged_len(), 1);
        tx.rollback();
    }
    assert_eq!(db.entity_count(), 0);
    assert_eq!(db.revision(), Revision(0));
}
#[test]
pub(crate) fn drawing_invalid_change_rejects_the_whole_transaction() {
    let mut db = writable_db();
    let before_identity = db.scene_identity();
    // Entity 99 has a zero-length line, which validation rejects.
    let mut tx = db
        .begin_drawing_transaction("mixed", TransactionId(1))
        .unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    tx.insert_entity(line_entity(99, point(2.0, 2.0), point(2.0, 2.0)))
        .unwrap();
    let err = tx.commit().unwrap_err();
    assert!(matches!(err, CadError::Invariant(_)), "got {err:?}");
    // Nothing was written: no entity 1, no revision bump, same scene identity.
    assert_eq!(db.entity_count(), 0);
    assert_eq!(db.revision(), Revision(0));
    assert_eq!(db.scene_identity(), before_identity);
}
#[test]
pub(crate) fn drawing_key_mismatch_and_object_mismatch_are_rejected() {
    let mut db = writable_db();
    // Change key 5 but the entity carries id 6.
    let mut wrong = line_entity(6, point(0.0, 0.0), point(1.0, 0.0));
    wrong.object.id = ObjectId(6);
    let err = db
        .apply_drawing_changes("bad", TransactionId(1), vec![(EntityId(5), Some(wrong))])
        .unwrap_err();
    assert!(matches!(err, CadError::Invariant(_)));

    // Key/id agree but the object id does not share the value.
    let mut wrong = line_entity(5, point(0.0, 0.0), point(1.0, 0.0));
    wrong.object.id = ObjectId(1234);
    let err = db
        .apply_drawing_changes("bad", TransactionId(1), vec![(EntityId(5), Some(wrong))])
        .unwrap_err();
    assert!(matches!(err, CadError::Invariant(_)));
    assert_eq!(db.entity_count(), 0);
}
#[test]
pub(crate) fn drawing_missing_layer_and_missing_space_are_rejected() {
    let mut db = writable_db();
    let mut bad_layer = line_entity(1, point(0.0, 0.0), point(1.0, 0.0));
    bad_layer.layer = LayerId(42);
    assert!(db
        .apply_drawing_changes("x", TransactionId(1), vec![(EntityId(1), Some(bad_layer))])
        .is_err());

    let mut bad_layout = line_entity(2, point(0.0, 0.0), point(1.0, 0.0));
    bad_layout.space = SpaceId::Paper(LayoutId(9));
    assert!(db
        .apply_drawing_changes("x", TransactionId(1), vec![(EntityId(2), Some(bad_layout))])
        .is_err());

    let mut bad_block = line_entity(3, point(0.0, 0.0), point(1.0, 0.0));
    bad_block.space = SpaceId::Block(BlockId(9));
    assert!(db
        .apply_drawing_changes("x", TransactionId(1), vec![(EntityId(3), Some(bad_block))])
        .is_err());
    assert_eq!(db.entity_count(), 0);
    assert_eq!(db.revision(), Revision(0));
}
#[test]
pub(crate) fn drawing_double_modification_is_rejected() {
    let mut db = writable_db();
    let mut tx = db.begin_drawing_transaction("x", TransactionId(1)).unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    // Staging the same id again is rejected immediately, before commit.
    assert!(tx
        .insert_entity(line_entity(1, point(0.0, 0.0), point(2.0, 0.0)))
        .is_err());

    // The shared apply path also rejects a duplicated id in one batch.
    let err = db
        .apply_drawing_changes(
            "dup",
            TransactionId(1),
            vec![
                (
                    EntityId(1),
                    Some(line_entity(1, point(0.0, 0.0), point(1.0, 0.0))),
                ),
                (EntityId(1), None),
            ],
        )
        .unwrap_err();
    assert!(matches!(err, CadError::Invariant(_)));
    assert_eq!(db.entity_count(), 0);
}
#[test]
pub(crate) fn drawing_delete_missing_entity_is_rejected() {
    let mut db = writable_db();
    let mut tx = db.begin_drawing_transaction("x", TransactionId(1)).unwrap();
    assert!(tx.delete_entity(EntityId(99)).is_err());
    // Nothing valid was staged; commit is a no-op rather than a bump.
    let changes = tx.commit().unwrap();
    assert!(changes.is_empty());
    assert_eq!(db.revision(), Revision(0));
}
#[test]
pub(crate) fn drawing_update_masks_distinguish_geometry_and_style() {
    let mut db = writable_db();
    db.apply_drawing_changes(
        "seed",
        TransactionId(1),
        vec![(
            EntityId(1),
            Some(line_entity(1, point(0.0, 0.0), point(1.0, 0.0))),
        )],
    )
    .unwrap();

    // Geometry-only update.
    let changeset = db
        .apply_drawing_changes(
            "geometry",
            TransactionId(2),
            vec![(
                EntityId(1),
                Some(line_entity(1, point(0.0, 0.0), point(5.0, 0.0))),
            )],
        )
        .unwrap();
    assert_eq!(
        changeset.changes,
        vec![ObjectChange::Update(ObjectId(1), ChangeMask::GEOMETRY)]
    );

    // Style-only update (draw order changes, geometry identical).
    let mut styled = line_entity(1, point(0.0, 0.0), point(5.0, 0.0));
    styled.draw_order = 99;
    let changeset = db
        .apply_drawing_changes("style", TransactionId(3), vec![(EntityId(1), Some(styled))])
        .unwrap();
    assert_eq!(
        changeset.changes,
        vec![ObjectChange::Update(ObjectId(1), ChangeMask::STYLE)]
    );

    // Geometry and style together report both bits.
    let mut both = line_entity(1, point(0.0, 0.0), point(8.0, 0.0));
    both.draw_order = 100;
    let changeset = db
        .apply_drawing_changes("both", TransactionId(4), vec![(EntityId(1), Some(both))])
        .unwrap();
    assert_eq!(
        changeset.changes,
        vec![ObjectChange::Update(
            ObjectId(1),
            ChangeMask::GEOMETRY.union(ChangeMask::STYLE)
        )]
    );

    // An identical replacement is still an Update, never an empty mask.
    let same = line_entity(1, point(0.0, 0.0), point(8.0, 0.0));
    let mut same = same;
    same.draw_order = 100;
    let changeset = db
        .apply_drawing_changes("same", TransactionId(5), vec![(EntityId(1), Some(same))])
        .unwrap();
    match &changeset.changes[0] {
        ObjectChange::Update(_, mask) => assert_ne!(mask.0, 0),
        other => panic!("unexpected {other:?}"),
    }
}
#[test]
pub(crate) fn drawing_transform_emits_transform_and_geometry_and_bakes_the_move() {
    let mut db = writable_db();
    db.apply_drawing_changes(
        "seed",
        TransactionId(1),
        vec![(
            EntityId(1),
            Some(line_entity(1, point(0.0, 0.0), point(1.0, 0.0))),
        )],
    )
    .unwrap();

    let mut tx = db
        .begin_drawing_transaction("move", TransactionId(2))
        .unwrap();
    tx.transform_entity(EntityId(1), &Transform3::translation(point(10.0, 0.0)))
        .unwrap();
    let changeset = tx.commit().unwrap();
    assert_eq!(
        changeset.changes,
        vec![ObjectChange::Update(
            ObjectId(1),
            ChangeMask::TRANSFORM.union(ChangeMask::GEOMETRY)
        )]
    );
    match &db.entity(EntityId(1)).unwrap().geometry {
        SemanticGeometry::Line { start, end } => {
            assert_eq!(*start, point(10.0, 0.0));
            assert_eq!(*end, point(11.0, 0.0));
        }
        other => panic!("unexpected geometry {other:?}"),
    }
}
#[test]
pub(crate) fn drawing_transform_unsupported_kind_is_rejected_and_stops_nothing() {
    let mut db = writable_db();
    // Opaque/proxy geometry has no transform in this build (Text does, ADR 0019
    // decision B; its transform is covered by `tests::text_transform`).
    let opaque = DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "ACAD_PROXY_ENTITY".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Opaque {
            type_key: "ACAD_PROXY_ENTITY".into(),
            version: 1,
            payload: vec![1, 2, 3],
        },
        draw_order: 1,
    };
    db.apply_drawing_changes("seed", TransactionId(1), vec![(EntityId(1), Some(opaque))])
        .unwrap();
    let mut tx = db
        .begin_drawing_transaction("move", TransactionId(2))
        .unwrap();
    let err = tx
        .transform_entity(EntityId(1), &Transform3::translation(point(1.0, 0.0)))
        .unwrap_err();
    assert!(matches!(err, CadError::Unsupported(_)), "got {err:?}");
    // The failed stage left nothing; commit is a no-op.
    assert_eq!(tx.staged_len(), 0);
    let changes = tx.commit().unwrap();
    assert!(changes.is_empty());
    assert_eq!(db.revision(), Revision(1), "seed revision unchanged");
}
#[test]
pub(crate) fn drawing_transform_circle_requires_similarity() {
    let mut db = writable_db();
    let circle = DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbCircle".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Circle {
            center: point(0.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 2.0,
        },
        draw_order: 1,
    };
    db.apply_drawing_changes("seed", TransactionId(1), vec![(EntityId(1), Some(circle))])
        .unwrap();

    // A rotation + uniform scale keeps it a circle.
    let mut tx = db
        .begin_drawing_transaction("scale", TransactionId(2))
        .unwrap();
    tx.transform_entity(EntityId(1), &Transform3::scale(3.0))
        .unwrap();
    tx.commit().unwrap();
    match &db.entity(EntityId(1)).unwrap().geometry {
        SemanticGeometry::Circle { radius, center, .. } => {
            assert_eq!(*center, point(0.0, 0.0));
            assert!((radius - 6.0).abs() < 1e-9);
        }
        other => panic!("unexpected {other:?}"),
    }

    // A non-uniform scale would make it an ellipse: refused, not mis-stored.
    let mut shear = Transform3::identity();
    shear.matrix[0][0] = 2.0;
    shear.matrix[1][1] = 1.0;
    let mut tx = db
        .begin_drawing_transaction("squash", TransactionId(3))
        .unwrap();
    let err = tx.transform_entity(EntityId(1), &shear).unwrap_err();
    assert!(matches!(err, CadError::Unsupported(_)), "got {err:?}");
    assert_eq!(tx.staged_len(), 0);
    let _ = tx.commit().unwrap();
    // Circle radius unchanged by the rejected transform.
    match &db.entity(EntityId(1)).unwrap().geometry {
        SemanticGeometry::Circle { radius, .. } => assert!((radius - 6.0).abs() < 1e-9),
        other => panic!("unexpected {other:?}"),
    }
}
#[test]
pub(crate) fn drawing_transform_mirror_is_rejected_for_arcs_not_dropped() {
    let mut db = writable_db();
    let arc = DbEntity {
        object: DbObject {
            id: ObjectId(1),
            type_key: "AcDbArc".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id: EntityId(1),
        layer: LayerId(0),
        space: SpaceId::Model,
        geometry: SemanticGeometry::Arc {
            center: point(0.0, 0.0),
            normal: Point3 {
                x: 0.0,
                y: 0.0,
                z: 1.0,
            },
            radius: 2.0,
            start: 0.0,
            sweep: std::f64::consts::FRAC_PI_2,
        },
        draw_order: 1,
    };
    db.apply_drawing_changes("seed", TransactionId(1), vec![(EntityId(1), Some(arc))])
        .unwrap();
    // Mirror about the Y axis (negative determinant).
    let mut mirror = Transform3::identity();
    mirror.matrix[0][0] = -1.0;
    let mut tx = db
        .begin_drawing_transaction("mirror", TransactionId(2))
        .unwrap();
    let err = tx.transform_entity(EntityId(1), &mirror).unwrap_err();
    assert!(matches!(err, CadError::Unsupported(_)), "got {err:?}");
    assert_eq!(tx.staged_len(), 0);
}
