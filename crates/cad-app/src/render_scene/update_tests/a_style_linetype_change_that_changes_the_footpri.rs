#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_style_linetype_change_that_changes_the_footprint_falls_back_to_a_full_rebuild() {
    // The line is translucent (`alpha != 1.0`), so the representation emits one
    // fragment per dash instead of packing the dashes into one fragment. That
    // makes the linetype change subdivide the entity into more batches — the
    // negative case: STYLE is admissible by mask, the footprint is not.
    let translucent = EntityRenderAttributes {
        clip: None,
        transparency: EntityTransparency::Explicit(0.5),
        ..EntityRenderAttributes::default()
    };
    let mut builder = database_builder(2);
    builder
        .set_entity_render_attributes(EntityId(1), translucent)
        .unwrap();
    let before = Arc::new(builder.finish().unwrap());

    let mut controller = CadSceneController::default();
    prepare(&mut controller, before.clone(), None);
    let (base, base_revision, range) = {
        let ready = controller.ready.as_ref().unwrap();
        (
            ready.base.clone(),
            ready.base_revision,
            controller
                .entity_batch_range(EntityId(1))
                .expect("entity 1 owns a resident batch"),
        )
    };
    assert_eq!(
        range.len(),
        1,
        "a continuous translucent line is exactly one batch"
    );

    let mut after = before.as_ref().clone();
    let mut transaction = after
        .begin_drawing_transaction("test: dashed", TransactionId(10))
        .unwrap();
    transaction
        .update_entity_display(
            EntityId(1),
            EntityRenderAttributes {
                clip: None,
                transparency: EntityTransparency::Explicit(0.5),
                linetype: EntityLineType::Explicit {
                    name: "DASHED".into(),
                    pattern: LinetypePattern::from_elements([0.25, -0.125]),
                    scale: 1.0,
                },
                ..EntityRenderAttributes::default()
            },
        )
        .unwrap();
    let changes = transaction.commit().unwrap();
    let after = Arc::new(after);
    assert_eq!(
        dirty_entities(&changes),
        vec![(EntityId(1), ChangeMask::STYLE.union(ChangeMask::METADATA))],
        "a linetype edit is a display-state write: STYLE plus the database's METADATA stamp"
    );
    let receipt = DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes)
        .expect("a style update is described precisely");
    assert_eq!(
        receipt.delta,
        CommitDelta::Update(EntityId(1)),
        "the mask alone would admit it: STYLE is display state"
    );

    prepare(&mut controller, after.clone(), Some(&receipt));

    let ready = controller.ready.as_ref().unwrap();
    assert!(
        !ready.base.same_as(&base),
        "the linetype change does not keep the resident base"
    );
    assert!(
        !Arc::ptr_eq(ready.base.prefix_delta(), base.prefix_delta()),
        "a declined footprint proof must not reuse the resident prefix Arc"
    );
    assert_eq!(
        ready.base_revision,
        base_revision + 1,
        "the full rebuild advances the base revision"
    );
    assert!(
        ready.overwrites.is_empty(),
        "a refused footprint is never a partial write"
    );
    let dashed_range = controller
        .entity_batch_range(EntityId(1))
        .expect("the rebuilt index records the entity again");
    assert!(
        dashed_range.len() > range.len(),
        "the dashes are separate resident batches ({dashed_range:?} vs {range:?})"
    );
    let dashed = ready
        .base
        .materialized(dashed_range)
        .expect("resident payload")
        .remove(0);
    assert!(
        !dashed.linetype.elements.is_empty(),
        "the rebuilt base really carries the dash pattern"
    );
}
#[test]
pub(crate) fn classification_keeps_a_mixed_update_and_insert_on_the_full_rebuild() {
    let before = database_with(2);
    let mut after = before.as_ref().clone();
    let inserted = after.allocate_entity_id();
    let draw_order = before
        .model_space()
        .iter()
        .map(|entity| entity.draw_order)
        .max()
        .unwrap_or(-1)
        + 1;
    let mut transaction = after
        .begin_drawing_transaction("test: move+insert", TransactionId(5))
        .unwrap();
    transaction
        .transform_entity(EntityId(1), &Transform3::translation(p(0.0, 10.0)))
        .unwrap();
    transaction
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(inserted.0),
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: inserted,
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: p(100.0, 0.0),
                end: p(105.0, 0.0),
            },
            draw_order,
        })
        .unwrap();
    let changes = transaction.commit().unwrap();
    let after = Arc::new(after);
    let receipt = DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes)
        .expect("a mixed update+insert is described precisely");
    assert_eq!(
        receipt.delta,
        CommitDelta::Other,
        "a mixed update+insert is neither a pure update nor an append"
    );
}
#[test]
pub(crate) fn transform_update_keeps_the_resident_base_and_moves_the_batch_in_place() {
    let before = database_with(3);
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before.clone(), None);

    let (base, base_revision, batch_len, range) = {
        let ready = controller.ready.as_ref().unwrap();
        let range = controller
            .entity_batch_range(EntityId(2))
            .expect("entity 2 owns a resident batch");
        (
            ready.base.clone(),
            ready.base_revision,
            ready.base.batch_len(),
            range,
        )
    };
    assert_eq!(range, 1..2, "one line batch per entity");
    let moved_before = controller
        .ready
        .as_ref()
        .unwrap()
        .base
        .materialized(range.clone())
        .expect("resident payload");
    assert_eq!(moved_before.len(), 1);
    // The world start of the line before the move.
    let world_x = |batch: &RenderBatch| batch.local_origin.x + f64::from(batch.vertices[0][0]);
    assert_eq!(world_x(&moved_before[0]), 10.0);

    let (after, receipt) = move_entity(&before, EntityId(2), 100.0);
    prepare(&mut controller, after.clone(), Some(&receipt));

    let ready = controller.ready.as_ref().unwrap();
    assert_eq!(
        controller.entity_batch_range(EntityId(2)),
        Some(range.clone()),
        "the moved entity keeps the same resident batch range"
    );
    assert_eq!(
        ready.base.batch_len(),
        batch_len,
        "an in-place update never changes the resident batch count"
    );
    assert_eq!(
        ready.base_revision, base_revision,
        "the base publication revision does not advance: the GPU keeps its base"
    );
    assert!(
        Arc::ptr_eq(ready.base.prefix_delta(), base.prefix_delta()),
        "the prefix Arc is retained (no rebuild)"
    );
    assert!(
        !ready.base.same_as(&base),
        "the replaced per-batch Arc is a new resident identity"
    );
    assert_eq!(
        ready
            .overwrites
            .iter()
            .map(|(index, _)| *index)
            .collect::<Vec<_>>(),
        vec![range.start],
        "the move is published as one in-place overwrite at the resident slot"
    );
    let moved_after = ready
        .base
        .materialized(range.clone())
        .expect("resident payload");
    assert_eq!(moved_after.len(), 1);
    assert_eq!(
        world_x(&moved_after[0]),
        110.0,
        "the resident CPU base already holds the moved geometry"
    );
    assert_eq!(moved_after[0].draw_order, moved_before[0].draw_order);
    assert_eq!(moved_after[0].sources, moved_before[0].sources);
    assert_eq!(moved_after[0].topology, moved_before[0].topology);
    // Every other entity's batches are untouched.
    for (index, batch) in ready
        .base
        .resident_batches()
        .expect("resident payload")
        .into_iter()
        .enumerate()
    {
        if index == range.start {
            continue;
        }
        let before_batch = base
            .resident_batches()
            .expect("resident payload")
            .into_iter()
            .nth(index)
            .expect("same batch count");
        assert_eq!(batch, before_batch, "batch {index} must be unchanged");
    }

    // Bounds are lazily stale, then exact on demand: the controller never
    // recomputes them (the database memo is revision-tagged and the update left it
    // invalid), and this first consumer sees the moved extent exactly.
    let (min, max) = after.bounds().expect("model-space bounds");
    assert_eq!(min.x, 0.0);
    assert_eq!(
        max.x, 115.0,
        "the moved line reaches 110..115, beyond entity 3's 20..25"
    );
    assert_eq!(min.y, 0.0);
    assert_eq!(max.y, 0.0);
}
#[test]
pub(crate) fn an_update_that_does_not_fit_falls_back_to_a_full_rebuild() {
    let before = database_with(2);
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before.clone(), None);
    let base = controller.ready.as_ref().unwrap().base.clone();
    let base_revision = controller.ready.as_ref().unwrap().base_revision;
    let range = controller.entity_batch_range(EntityId(1)).unwrap();

    let (after, receipt) = move_entity(&before, EntityId(1), 50.0);
    // The rebuilt delta cannot prove the resident batch range (for example a
    // stretch that subdivides a different number of batches).
    controller.set_fail_next_update_fit(true);
    prepare(&mut controller, after.clone(), Some(&receipt));

    let ready = controller.ready.as_ref().unwrap();
    assert!(
        !ready.base.same_as(&base),
        "a declined in-place update must full-rebuild (new base identity)"
    );
    assert!(
        !Arc::ptr_eq(ready.base.prefix_delta(), base.prefix_delta()),
        "the declined update must not reuse the resident prefix Arc"
    );
    assert_eq!(
        ready.base_revision,
        base_revision + 1,
        "the full rebuild advances the base revision"
    );
    assert!(
        ready.overwrites.is_empty(),
        "a full rebuild publishes no in-place overwrite"
    );
    assert_eq!(
        controller.entity_batch_range(EntityId(1)),
        Some(range.clone()),
        "the rebuilt index records the entity again"
    );
    let batch = ready
        .base
        .materialized(range)
        .expect("resident payload")
        .remove(0);
    assert_eq!(
        batch.local_origin.x + f64::from(batch.vertices[0][0]),
        50.0,
        "the rebuilt base contains the moved geometry"
    );
}
/// One layer and one circle entity (`EntityId(1)`) at the origin, radius 5.
pub(crate) fn database_with_circle() -> Arc<DrawingDatabase> {
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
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
                center: p(0.0, 0.0),
                normal: Point3 {
                    x: 0.0,
                    y: 0.0,
                    z: 1.0,
                },
                radius: 5.0,
            },
            draw_order: 0,
        })
        .unwrap();
    Arc::new(builder.finish().unwrap())
}
