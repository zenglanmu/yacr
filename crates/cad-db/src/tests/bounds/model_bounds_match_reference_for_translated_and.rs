#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn model_bounds_match_reference_for_translated_and_rotated_blocks() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // Block 0: a unit line.
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(10)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        10,
        SpaceId::Block(BlockId(0)),
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(1.0, 0.0),
        },
    ))
    .unwrap();
    // Block 1: one translated and one rotated INSERT of block 0.
    b.insert_block(BlockDefinition {
        id: BlockId(1),
        entities: vec![EntityId(11), EntityId(12)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        11,
        SpaceId::Block(BlockId(1)),
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(point(5.0, 0.0)),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    b.insert_entity(raw_entity(
        12,
        SpaceId::Block(BlockId(1)),
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: rotate_degrees(90.0),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    // Two model instances of block 1: the translation memo applies to one and
    // the rotated nested INSERT must still expand exactly.
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(1),
            transform: Transform3::translation(point(0.0, 0.0)),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    b.insert_entity(raw_entity(
        2,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(1),
            transform: Transform3::translation(point(100.0, 0.0)),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    let db = b.finish().unwrap();
    assert_bounds_match_reference(&db);
    assert!(db.bounds().is_some());
}
#[test]
pub(crate) fn model_bounds_match_reference_for_deep_block_chains() {
    // Below the depth limit the translation memo is used throughout; at and
    // beyond it both paths must truncate identically.
    for length in [20usize, 40] {
        let db = block_chain_db(length);
        assert_bounds_match_reference(&db);
    }
    // The short chain reaches its terminal line...
    assert!(block_chain_db(20).bounds().is_some());
    // ...and the long one is truncated before reaching the line.
    assert!(block_chain_db(40).bounds().is_none());
}
#[test]
pub(crate) fn model_bounds_match_reference_for_cyclic_blocks() {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    // Block 0 inserts itself.
    b.insert_block(BlockDefinition {
        id: BlockId(0),
        entities: vec![EntityId(2)],
        dynamic_visibility: None,
    })
    .unwrap();
    b.insert_entity(raw_entity(
        2,
        SpaceId::Block(BlockId(0)),
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(point(1.0, 0.0)),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    b.insert_entity(raw_entity(
        1,
        SpaceId::Model,
        SemanticGeometry::Insert {
            block: BlockId(0),
            transform: Transform3::translation(point(0.0, 0.0)),
            attributes: Vec::new(),
        },
    ))
    .unwrap();
    let db = b.finish().unwrap();
    assert_bounds_match_reference(&db);
    assert_eq!(db.bounds(), None);
}
#[test]
pub(crate) fn model_bounds_match_reference_for_every_visibility_state() {
    for active in [Some("A"), Some("B"), None] {
        let db = visibility_bounds_db(active);
        assert_bounds_match_reference(&db);
    }
}

// ---------------------------------------------------------------------------
// Insert-only incremental bounds (P2c)
//
// Insertion is monotone, so an insert-only model-space batch may update the
// revision-tagged memo in O(inserted) instead of re-scanning the scene. Every
// other shape must leave the memo invalid. `valid_bounds_cache_revision_for_test`
// is `None` when the memo is stale, so "the commit did/did not refresh it" is
// observable without a `bounds()` call in between.
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn insert_only_batch_extends_bounds_memo_without_recomputing() {
    let mut db = writable_db();
    // Populate the memo for the pre-write revision.
    assert_eq!(db.bounds(), None);
    let before = db.revision();
    assert_eq!(db.valid_bounds_cache_revision_for_test(), Some(before));

    let mut tx = db
        .begin_drawing_transaction("insert", TransactionId(1))
        .unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(3.0, 4.0)))
        .unwrap();
    tx.commit().unwrap();

    // No `bounds()` call since the commit: the memo was written by the write path
    // itself, at the new revision, and it is exact.
    assert_ne!(db.revision(), before);
    assert_eq!(
        db.valid_bounds_cache_revision_for_test(),
        Some(db.revision())
    );
    assert_eq!(db.cached_bounds_revision_for_test(), Some(db.revision()));
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(3.0, 4.0))));
    assert_bounds_match_reference(&db);
}
#[test]
pub(crate) fn update_only_batch_leaves_bounds_memo_invalid() {
    let mut db = writable_db();
    let mut tx = db
        .begin_drawing_transaction("insert", TransactionId(1))
        .unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(1.0, 0.0))));
    let populated = db.revision();
    assert_eq!(db.valid_bounds_cache_revision_for_test(), Some(populated));

    // An update can shrink or otherwise rewrite the extent, so the memo must stay
    // invalid: the old tag is left behind, never relabelled with a union.
    let mut tx = db
        .begin_drawing_transaction("update", TransactionId(2))
        .unwrap();
    tx.update_entity(line_entity(1, point(0.0, 0.0), point(10.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.valid_bounds_cache_revision_for_test(), None);
    assert_eq!(db.cached_bounds_revision_for_test(), Some(populated));
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(10.0, 0.0))));
    assert_bounds_match_reference(&db);
}
#[test]
pub(crate) fn delete_only_batch_leaves_bounds_memo_invalid() {
    let mut db = writable_db();
    let mut tx = db
        .begin_drawing_transaction("insert", TransactionId(1))
        .unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    tx.insert_entity(line_entity(2, point(0.0, 0.0), point(0.0, 5.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(1.0, 5.0))));
    let populated = db.revision();

    let mut tx = db
        .begin_drawing_transaction("delete", TransactionId(2))
        .unwrap();
    tx.delete_entity(EntityId(2)).unwrap();
    tx.commit().unwrap();
    assert_eq!(db.valid_bounds_cache_revision_for_test(), None);
    assert_eq!(db.cached_bounds_revision_for_test(), Some(populated));
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(1.0, 0.0))));
    assert_bounds_match_reference(&db);
}
#[test]
pub(crate) fn insert_outside_current_bounds_extends_the_memo() {
    let mut db = writable_db();
    let mut tx = db
        .begin_drawing_transaction("insert", TransactionId(1))
        .unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(1.0, 0.0))));
    let populated = db.revision();

    // The new row is far outside the cached box; the union must include it.
    let mut tx = db
        .begin_drawing_transaction("insert far", TransactionId(2))
        .unwrap();
    tx.insert_entity(line_entity(2, point(100.0, 100.0), point(101.0, 101.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_ne!(db.revision(), populated);
    assert_eq!(
        db.valid_bounds_cache_revision_for_test(),
        Some(db.revision())
    );
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(101.0, 101.0))));
    assert_bounds_match_reference(&db);
}
#[test]
pub(crate) fn paper_space_insert_does_not_touch_bounds_memo() {
    let mut db = writable_db();
    let mut tx = db
        .begin_drawing_transaction("insert", TransactionId(1))
        .unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(1.0, 0.0))));
    let populated = db.revision();

    let mut paper = line_entity(2, point(1000.0, 0.0), point(1001.0, 0.0));
    paper.space = SpaceId::Paper(LayoutId(1));
    let mut tx = db
        .begin_drawing_transaction("insert paper", TransactionId(2))
        .unwrap();
    tx.insert_entity(paper).unwrap();
    tx.commit().unwrap();

    // Paper space does not contribute to `bounds()`, so this is not an
    // insert-only extend: the memo stays stale and the next read recomputes.
    assert_eq!(db.valid_bounds_cache_revision_for_test(), None);
    assert_eq!(db.cached_bounds_revision_for_test(), Some(populated));
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(1.0, 0.0))));
    assert_bounds_match_reference(&db);
}
#[test]
pub(crate) fn insert_does_not_repair_an_already_stale_bounds_memo() {
    let mut db = writable_db();
    let mut tx = db
        .begin_drawing_transaction("insert", TransactionId(1))
        .unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(100.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(100.0, 0.0))));
    let stale = db.revision();

    // Shrink the extent without reading `bounds()`: the memo is now stale and
    // still tagged with the *old* (larger) box.
    let mut tx = db
        .begin_drawing_transaction("shrink", TransactionId(2))
        .unwrap();
    tx.update_entity(line_entity(1, point(50.0, 0.0), point(100.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.valid_bounds_cache_revision_for_test(), None);
    assert_eq!(db.cached_bounds_revision_for_test(), Some(stale));

    // An insert-only batch must not union onto that stale box (`0..100`): the
    // exact answer is `50..201`, not `0..201`.
    let mut tx = db
        .begin_drawing_transaction("insert far", TransactionId(3))
        .unwrap();
    tx.insert_entity(line_entity(2, point(200.0, 0.0), point(201.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.valid_bounds_cache_revision_for_test(), None);
    assert_eq!(db.cached_bounds_revision_for_test(), Some(stale));
    assert_eq!(db.bounds(), Some((point(50.0, 0.0), point(201.0, 0.0))));
    assert_bounds_match_reference(&db);
}

// ---------------------------------------------------------------------------
// Scene identity is independent of bounds (P4-pre)
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn scene_identity_does_not_consult_or_repair_the_bounds_memo() {
    let mut db = writable_db();
    let mut tx = db
        .begin_drawing_transaction("insert", TransactionId(1))
        .unwrap();
    tx.insert_entity(line_entity(1, point(0.0, 0.0), point(1.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    // Populate the memo once, so "valid at the current revision" is observable.
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(1.0, 0.0))));
    let populated = db.revision();
    assert_eq!(db.valid_bounds_cache_revision_for_test(), Some(populated));

    // An update cannot be folded into the memo, so it is left stale: still
    // tagged with the pre-write revision.
    let mut tx = db
        .begin_drawing_transaction("update", TransactionId(2))
        .unwrap();
    tx.update_entity(line_entity(1, point(0.0, 0.0), point(10.0, 0.0)))
        .unwrap();
    tx.commit().unwrap();
    assert_eq!(db.valid_bounds_cache_revision_for_test(), None);
    assert_eq!(db.cached_bounds_revision_for_test(), Some(populated));

    // Identity is O(1): if it consulted `bounds()` the memo would be repaired to
    // the new revision. It must stay exactly as the write left it, while the
    // identity still changes because the revision did.
    let identity = db.scene_identity();
    assert_eq!(db.valid_bounds_cache_revision_for_test(), None);
    assert_eq!(db.cached_bounds_revision_for_test(), Some(populated));
    assert_eq!(identity.revision, db.revision());

    // `bounds()` itself is still exact and lazily recomputed on demand.
    assert_eq!(db.bounds(), Some((point(0.0, 0.0), point(10.0, 0.0))));
    assert_eq!(
        db.valid_bounds_cache_revision_for_test(),
        Some(db.revision())
    );
    assert_bounds_match_reference(&db);
}

// ---------------------------------------------------------------------------
// ADR-0055: attribute text contributes to bounds.
// ---------------------------------------------------------------------------
pub(crate) fn attribute_text(x: f64, y: f64, height: f64) -> AttributeText {
    AttributeText {
        position: point(x, y),
        height,
        rotation: 0.0,
        style: StyleId(0),
        width_factor: 1.0,
        h_align: TextAlignH::Left,
        v_align: TextAlignV::Baseline,
        wrap_width: None,
        line_spacing: TextLineSpacing::default(),
        font: None,
        oblique: 0.0,
        backwards: false,
        upside_down: false,
    }
}
