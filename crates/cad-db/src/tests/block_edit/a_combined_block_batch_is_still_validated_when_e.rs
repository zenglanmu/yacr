#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_combined_block_batch_is_still_validated_when_entities_are_staged() {
    let base = point(4.0, 0.0);
    let block = BlockId(8);

    // The block row claims no members, but the same batch moves entity 1 into
    // its space. The post-batch member list — built only because block rows
    // exist — must still catch the mismatch.
    let db = block_db();
    let member = moved_into(&db, EntityId(1), block, base);
    assert_refused_unchanged(
        db,
        &[(block, Some(row("B1", block, Vec::new(), base)))],
        vec![(EntityId(1), Some(member))],
        "block.member_list_mismatch",
    );

    // The same combined shape with a matching member list commits once.
    let mut db = block_db();
    let member = moved_into(&db, EntityId(1), block, base);
    let before = db.revision();
    let changes = db
        .apply_drawing_changes_with_blocks(
            "combined create",
            TransactionId(1),
            &[(block, Some(row("B1", block, vec![EntityId(1)], base)))],
            vec![(EntityId(1), Some(member))],
        )
        .expect("the member list matches the post-batch view");
    assert_eq!(changes.after, Revision(before.0 + 1));
    assert_eq!(db.block(block).unwrap().entities, vec![EntityId(1)]);
    assert_eq!(db.entity(EntityId(1)).unwrap().space, SpaceId::Block(block));
}
#[test]
pub(crate) fn the_block_allocator_is_monotonic_across_deletes_and_replays() {
    let mut db = block_db();
    assert_eq!(db.next_block_id(), BlockId(8));

    let first = db.allocate_block_id();
    assert_eq!(first, BlockId(8));
    create(&mut db, first, "A", Vec::new());
    assert_eq!(db.next_block_id(), BlockId(9));

    // Deleting the block does not rewind the allocator: an id carries a
    // generation-like meaning.
    db.apply_drawing_changes_with_blocks(
        "delete A",
        TransactionId(101),
        &[(first, None)],
        Vec::new(),
    )
    .expect("a clean block deletes");
    assert_eq!(db.next_block_id(), BlockId(9));

    let second = db.allocate_block_id();
    assert_eq!(second, BlockId(9));
    assert_ne!(second, first);

    // A replayed recorded id (history/undo shape) bumps the allocator past it.
    let replayed = BlockId(100);
    create(&mut db, replayed, "REPLAY", Vec::new());
    assert_eq!(db.next_block_id(), BlockId(101));
    assert_eq!(db.allocate_block_id(), BlockId(101));
}
#[test]
pub(crate) fn block_delete_is_refused_while_referenced_and_cleans_up_once_free() {
    let mut db = block_db();
    let block = db.allocate_block_id();
    let base = point(0.0, 0.0);
    let member = moved_into(&db, EntityId(1), block, base);
    let reference = reference_entity(3, block, base);
    db.apply_drawing_changes_with_blocks(
        "BLOCK",
        TransactionId(1),
        &[(block, Some(row("B1", block, vec![EntityId(1)], base)))],
        vec![
            (EntityId(1), Some(member.clone())),
            (EntityId(3), Some(reference)),
        ],
    )
    .expect("one atomic create");
    let revision = db.revision();

    // The member still owns the old block space.
    assert_refused_unchanged(db.clone(), &[(block, None)], Vec::new(), "block.in_use");
    // Moving the member out is not enough while the INSERT survives.
    let mut back_to_model = member;
    back_to_model.space = SpaceId::Model;
    assert_refused_unchanged(
        db.clone(),
        &[(block, None)],
        vec![(EntityId(1), Some(back_to_model))],
        "block.in_use",
    );

    // Move the member out and delete the reference: the block is free.
    let mut back_to_model = db.entity(EntityId(1)).unwrap().clone();
    back_to_model.space = SpaceId::Model;
    let changes = db
        .apply_drawing_changes_with_blocks(
            "undo BLOCK",
            TransactionId(2),
            &[(block, None)],
            vec![(EntityId(1), Some(back_to_model)), (EntityId(3), None)],
        )
        .expect("nothing references the block any more");
    assert_eq!(changes.before, revision);
    assert_eq!(changes.after, Revision(revision.0 + 1));

    assert!(db.block(block).is_none(), "the row is gone");
    assert!(db.block_metadata(block).is_none(), "the metadata is gone");
    assert!(
        db.block_name(block).is_none(),
        "the name index entry is gone"
    );
    assert!(
        db.block_by_name("B1").is_none(),
        "the name no longer resolves"
    );
    assert!(
        db.block_entities(block).is_empty(),
        "no member is reachable through the deleted block"
    );

    // The name is free again, and the allocator is still past the deleted id.
    assert_eq!(db.next_block_id(), BlockId(9));
    let replacement = db.allocate_block_id();
    create(&mut db, replacement, "B1", Vec::new());
    assert!(db.block_by_name("B1").is_some());
}
#[test]
pub(crate) fn a_staged_block_is_a_valid_reference_target_only_inside_the_batch() {
    let db = block_db();
    let new = BlockId(8);
    let mut member = db.entity(EntityId(1)).unwrap().clone();
    member.space = SpaceId::Block(new);
    let insert = reference_entity(3, new, point(0.0, 0.0));

    // Standalone validation refuses the not-yet-existing definition.
    assert!(
        crate::validate::validate_entity(&db, EntityId(1), &member).is_err(),
        "SpaceId::Block(new) is dangling outside the batch"
    );
    assert!(
        crate::validate::validate_entity(&db, EntityId(3), &insert).is_err(),
        "Insert {{ block: new }} is dangling outside the batch"
    );

    // The same rows are valid with the batch's block id staged.
    let staged: BTreeSet<BlockId> = [new].into_iter().collect();
    let no_layers: BTreeSet<LayerId> = BTreeSet::new();
    let no_layouts: BTreeSet<LayoutId> = BTreeSet::new();
    crate::validate::validate_entity_in(
        &db,
        EntityId(1),
        &member,
        &staged,
        &no_layers,
        &no_layouts,
        super::super::EntityGeometryCheck::NewWrite,
    )
    .expect("the staged block owns this member");
    crate::validate::validate_entity_in(
        &db,
        EntityId(3),
        &insert,
        &staged,
        &no_layers,
        &no_layouts,
        super::super::EntityGeometryCheck::NewWrite,
    )
    .expect("the staged block is an insert target");
}
#[test]
pub(crate) fn converting_to_a_block_and_back_preserves_bounds_and_membership() {
    let mut db = block_db();
    let original_bounds = db.bounds().expect("the two model lines have bounds");
    let block = db.allocate_block_id();
    let base = point(4.0, 0.0);

    let member1 = moved_into(&db, EntityId(1), block, base);
    let member2 = moved_into(&db, EntityId(2), block, base);
    let mut tx = db
        .begin_drawing_transaction("BLOCK", TransactionId(1))
        .unwrap();
    tx.stage_create_block(row("B1", block, vec![EntityId(1), EntityId(2)], base))
        .unwrap();
    tx.update_entity(member1).unwrap();
    tx.update_entity(member2).unwrap();
    tx.insert_entity(reference_entity(3, block, base)).unwrap();
    tx.commit().unwrap();

    assert_close(
        db.bounds().expect("the INSERT expands the block"),
        original_bounds,
    );
    assert_eq!(
        db.block_entities(block)
            .iter()
            .map(|entity| entity.id)
            .collect::<Vec<_>>(),
        vec![EntityId(1), EntityId(2)]
    );

    // Undo shape: members back to model space, reference deleted, row deleted —
    // still one revision.
    let mut model1 = db.entity(EntityId(1)).unwrap().clone();
    model1.space = SpaceId::Model;
    model1.geometry = SemanticGeometry::Line {
        start: point(0.0, 0.0),
        end: point(4.0, 0.0),
    };
    let mut model2 = db.entity(EntityId(2)).unwrap().clone();
    model2.space = SpaceId::Model;
    model2.geometry = SemanticGeometry::Line {
        start: point(4.0, 0.0),
        end: point(4.0, 3.0),
    };
    db.apply_drawing_changes_with_blocks(
        "undo BLOCK",
        TransactionId(2),
        &[(block, None)],
        vec![
            (EntityId(1), Some(model1)),
            (EntityId(2), Some(model2)),
            (EntityId(3), None),
        ],
    )
    .expect("the undo-shaped batch");

    assert!(db.block(block).is_none());
    assert!(
        !db.block(BlockId(0))
            .unwrap()
            .entities
            .contains(&EntityId(1)),
        "the member list was cleaned by the detach step"
    );
    assert_eq!(
        db.model_space()
            .iter()
            .map(|entity| entity.id)
            .collect::<Vec<_>>(),
        vec![EntityId(1), EntityId(2)]
    );
    assert_close(
        db.bounds().expect("model-space lines again"),
        original_bounds,
    );
}
#[test]
pub(crate) fn block_patch_records_the_before_and_after_rows() {
    let db = block_db();
    let before = BlockRow {
        definition: db.block(BlockId(7)).unwrap().clone(),
        metadata: db.block_metadata(BlockId(7)).cloned(),
    };
    let after = BlockRow {
        definition: BlockDefinition {
            id: BlockId(7),
            entities: Vec::new(),
            dynamic_visibility: None,
        },
        metadata: Some(BlockMetadata {
            name: "RENAMED".into(),
            base_point: point(1.0, 2.0),
        }),
    };
    let patch = BlockPatch {
        id: BlockId(7),
        before: Some(before.clone()),
        after: Some(after.clone()),
    };
    assert_eq!(patch.id, BlockId(7));
    assert_eq!(patch.before.as_ref(), Some(&before));
    assert_eq!(patch.after.as_ref(), Some(&after));
    // Revision bumps are the change signal; a block patch carries no ChangeSet.
    assert_eq!(db.revision(), Revision(0));
}
pub(crate) fn assert_close(actual: (Point3, Point3), expected: (Point3, Point3)) {
    for (got, want) in [(actual.0, expected.0), (actual.1, expected.1)] {
        assert!(
            (got.x - want.x).abs() < 1e-9
                && (got.y - want.y).abs() < 1e-9
                && (got.z - want.z).abs() < 1e-9,
            "bounds differ: got {got:?}, want {want:?}"
        );
    }
}
