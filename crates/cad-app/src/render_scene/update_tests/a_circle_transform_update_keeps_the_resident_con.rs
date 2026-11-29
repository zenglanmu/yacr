#![allow(unused_imports, unused_macros)]
use super::*;

/// A conic batch is not a special case for the controller: a transform-only move
/// of a circle is published as the same single in-place overwrite, so the
/// renderer's conic fit gate (not a full rebuild) decides the GPU write.
#[test]
pub(crate) fn a_circle_transform_update_keeps_the_resident_conic_base() {
    let before = database_with_circle();
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before.clone(), None);

    let (base, base_revision, batch_len, range) = {
        let ready = controller.ready.as_ref().unwrap();
        (
            ready.base.clone(),
            ready.base_revision,
            ready.base.batch_len(),
            controller
                .entity_batch_range(EntityId(1))
                .expect("the circle owns a resident batch"),
        )
    };
    let before_batch = controller
        .ready
        .as_ref()
        .unwrap()
        .base
        .materialized(range.clone())
        .expect("resident payload")
        .remove(0);
    assert_eq!(
        before_batch.topology,
        RenderTopology::Conics,
        "a circle is one SDF conic batch"
    );
    assert_eq!(before_batch.conics.len(), 1);
    let start_x = before_batch.conics[0].center.x;
    let radius = before_batch.conics[0].major.x;

    let (after, receipt) = move_entity(&before, EntityId(1), 100.0);
    assert_eq!(
        receipt.delta,
        CommitDelta::Update(EntityId(1)),
        "a circle translation is the in-place arm"
    );
    prepare(&mut controller, after.clone(), Some(&receipt));

    let ready = controller.ready.as_ref().unwrap();
    assert_eq!(
        ready.base_revision, base_revision,
        "the conic move does not advance the base revision"
    );
    assert!(
        Arc::ptr_eq(ready.base.prefix_delta(), base.prefix_delta()),
        "the prefix Arc is retained (no rebuild)"
    );
    assert_eq!(
        ready.base.batch_len(),
        batch_len,
        "an in-place conic update never changes the batch count"
    );
    assert_eq!(
        controller.entity_batch_range(EntityId(1)),
        Some(range.clone()),
        "the moved circle keeps the same resident batch range"
    );
    assert_eq!(
        ready
            .overwrites
            .iter()
            .map(|(index, _)| *index)
            .collect::<Vec<_>>(),
        vec![range.start],
        "the circle move is published as one in-place overwrite"
    );
    let moved = ready
        .base
        .materialized(range)
        .expect("resident payload")
        .remove(0);
    assert_eq!(moved.topology, before_batch.topology);
    assert_eq!(moved.conics.len(), 1, "the conic count is unchanged");
    assert_eq!(
        moved.conics[0].center.x,
        start_x + 100.0,
        "the resident CPU base already holds the moved centre"
    );
    assert_eq!(
        moved.conics[0].major.x, radius,
        "a translation does not change the radius"
    );
}
