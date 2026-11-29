#![allow(unused_imports, unused_macros)]
use super::*;

/// A model-space database whose block definition holds one wipeout mask member,
/// so inserting an `INSERT` of that block yields a per-entity delta that carries
/// `SceneDelta::masks` — the append-decline trigger.
pub(crate) fn mask_block_database() -> (Arc<DrawingDatabase>, BlockId) {
    let block = BlockId(1);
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
                type_key: "AcDbLine".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(1),
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry: SemanticGeometry::Line {
                start: p(0.0, 0.0),
                end: p(10.0, 0.0),
            },
            draw_order: 0,
        })
        .unwrap();
    builder
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(2),
                type_key: "AcDbWipeout".into(),
                revision: Revision(0),
                source_handle: None,
            },
            id: EntityId(2),
            layer: LayerId(0),
            space: SpaceId::Block(block),
            geometry: SemanticGeometry::Mask {
                boundary: vec![p(2.0, 2.0), p(4.0, 2.0), p(4.0, 4.0)],
                inverted: false,
            },
            draw_order: 0,
        })
        .unwrap();
    builder
        .insert_block(BlockDefinition {
            id: block,
            entities: vec![EntityId(2)],
            dynamic_visibility: None,
        })
        .unwrap();
    (Arc::new(builder.finish().unwrap()), block)
}
pub(crate) fn declined_append_fixture() -> (
    Arc<DrawingDatabase>,
    Arc<DrawingDatabase>,
    DrawingEditReceipt,
) {
    let (before, block) = mask_block_database();
    let (after, changes) = insert_entity(
        &before,
        SemanticGeometry::Insert {
            block,
            transform: Transform3::identity(),
            attributes: Vec::new(),
        },
        "AcDbBlockReference",
    );
    let receipt = DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes)
        .expect("an INSERT is append-eligible by class");
    (before, after, receipt)
}
#[test]
pub(crate) fn declined_append_rescans_point_markers_like_a_full_rebuild() {
    let (before, after, receipt) = declined_append_fixture();
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before.clone(), None);
    controller.fail_after_point_staging = true;
    let declined = controller.prepare_shared_with_overlays_and_images_and_edit(
        Some(after.clone()),
        DocumentId(1),
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        &OverlayInputs::default(),
        None,
        Some(&receipt),
    );
    assert!(
        declined.is_err(),
        "a declined append is a full rebuild and must rescan the POINT markers"
    );

    // Without the hook the same transition publishes a full rebuild, never an
    // append proof, and the CPU scene equals a normal full build.
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before, None);
    prepare(&mut controller, after.clone(), Some(&receipt));
    let ready = controller.ready.as_ref().unwrap();
    assert!(ready.base_append.is_none(), "the append was declined");
    let full = build_scene(&after, ready.base.stamp().clone()).unwrap();
    assert!(
        !full.masks.is_empty(),
        "the block's wipeout member is what declined the append"
    );
    assert_eq!(
        ready.base.to_delta().expect("resident payload").added,
        full.added
    );
    assert_eq!(ready.base.images(), full.images);
    assert_eq!(ready.base.masks(), full.masks);
}
#[test]
pub(crate) fn taken_append_skips_the_point_marker_rescan() {
    let (before, after, changes) = transition();
    let receipt = DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes).unwrap();
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before, None);
    controller.fail_after_point_staging = true;
    let taken = controller.prepare_shared_with_overlays_and_images_and_edit(
        Some(after),
        DocumentId(1),
        None,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
        &OverlayInputs::default(),
        None,
        Some(&receipt),
    );
    assert!(
        taken.is_ok(),
        "a taken append must not run the drawing-wide POINT marker scan"
    );
    assert!(controller.ready.as_ref().unwrap().base_append.is_some());
}
#[test]
pub(crate) fn receipt_requires_one_insert_and_the_published_revision_pair() {
    let (before, after, published) = transition();
    let changes = published.as_ref();
    let inserted = match changes.changes.as_slice() {
        [ObjectChange::Insert(object)] => *object,
        other => panic!("a LINE commit inserts exactly one object, got {other:?}"),
    };
    let inserted_entity = EntityId(inserted.0);

    // A revision-only publish (the layer/point-style shape) has no entries.
    let empty = ChangeSet {
        changes: Vec::new(),
        ..changes.clone()
    };
    assert!(DrawingEditReceipt::from_commit(before.clone(), after.clone(), &empty).is_none());

    // The very same Arc is not a transition.
    assert!(DrawingEditReceipt::from_commit(before.clone(), before.clone(), changes).is_none());
    // A different Arc with identical content is not the published snapshot.
    let cloned = Arc::new(before.as_ref().clone());
    assert!(DrawingEditReceipt::from_commit(before.clone(), cloned, changes).is_none());
    // Reversed snapshots: the changeset follows `before`, not `after`.
    assert!(DrawingEditReceipt::from_commit(after.clone(), before.clone(), changes).is_none());
    // Wrong `before` revision.
    let wrong_before = ChangeSet {
        before: Revision(changes.before.0 + 1),
        ..changes.clone()
    };
    assert!(
        DrawingEditReceipt::from_commit(before.clone(), after.clone(), &wrong_before).is_none()
    );

    // Two distinct inserted ids in one commit.
    let two_inserts = ChangeSet {
        changes: vec![
            ObjectChange::Insert(ObjectId(9001)),
            ObjectChange::Insert(ObjectId(9002)),
        ],
        ..changes.clone()
    };
    assert_eq!(dirty_entities(&two_inserts).len(), 2);
    assert!(DrawingEditReceipt::from_commit(before.clone(), after.clone(), &two_inserts).is_none());

    // Update-only: the single dirty id was never inserted.
    let update_only = ChangeSet {
        changes: vec![ObjectChange::Update(inserted, ChangeMask::STYLE)],
        ..changes.clone()
    };
    assert_eq!(
        dirty_entities(&update_only),
        vec![(inserted_entity, ChangeMask::STYLE)]
    );
    assert!(DrawingEditReceipt::from_commit(before.clone(), after.clone(), &update_only).is_none());

    // The reported id already exists before the commit.
    let already_present = ChangeSet {
        changes: vec![ObjectChange::Insert(ObjectId(1))],
        ..changes.clone()
    };
    assert!(
        DrawingEditReceipt::from_commit(before.clone(), after.clone(), &already_present).is_none()
    );

    // The documented insert-with-display shape: `Insert(id)` followed by
    // `Update(id, STYLE)` for the *same* id is one dirty entity and is admitted.
    let insert_with_style = ChangeSet {
        changes: vec![
            ObjectChange::Insert(inserted),
            ObjectChange::Update(inserted, ChangeMask::STYLE),
        ],
        ..changes.clone()
    };
    assert_eq!(
        dirty_entities(&insert_with_style),
        vec![(inserted_entity, ChangeMask::STYLE)]
    );
    assert!(
        DrawingEditReceipt::from_commit(before.clone(), after.clone(), &insert_with_style)
            .is_some()
    );

    // A plain insert is one dirty id; `Insert` carries no mask of its own.
    assert_eq!(
        dirty_entities(changes),
        vec![(inserted_entity, ChangeMask(0))]
    );
}
pub(crate) fn issued_edit(
    before: Arc<DrawingDatabase>,
) -> (Arc<DrawingDatabase>, DrawingEditReceipt) {
    let mut host = HostController::with_demo_document([800.0, 600.0]).unwrap();
    host.application
        .workspace
        .documents
        .get_mut(&DocumentId(1))
        .unwrap()
        .drawing = before;
    let (trace, receipt) = host
        .execute_traced_with_edit(Command {
            schema_version: 1,
            id: CommandId::CreateLine,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: line_points(),
        })
        .unwrap();
    trace.result.unwrap();
    (host.drawing().unwrap(), receipt.unwrap())
}
#[test]
pub(crate) fn published_base_not_last_adopted_document_authorizes_append() {
    let (before, after, changes) = transition();
    let receipt = DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes).unwrap();
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before, None);
    // A borrowed preparation replaces the base without adopting a shared Arc.
    controller
        .prepare(
            Some(&after),
            DocumentId(1),
            None,
            &LayerOverrideSet::new(),
            SpaceSelection::Model,
        )
        .unwrap();
    prepare(&mut controller, after.clone(), Some(&receipt));
    let ready = controller.ready.as_ref().unwrap();
    assert!(ready.base_append.is_none());
    assert_eq!(
        ready.base.to_delta().expect("resident payload").added,
        build_scene(&after, ready.base.stamp().clone())
            .unwrap()
            .added
    );

    let (next, receipt) = issued_edit(after.clone());
    let mut controller = CadSceneController::default();
    prepare(&mut controller, receipt.before.clone(), None);
    // Adoption of B fails: the published base still belongs to A.
    assert!(controller
        .prepare_shared(
            Some(next.clone()),
            DocumentId(1),
            None,
            &LayerOverrideSet::new(),
            SpaceSelection::Paper(cad_domain::LayoutId(99999))
        )
        .is_err());
    // Use a different B -> C receipt: A must not be treated as B's base.
    let (third, third_receipt) = issued_edit(next);
    prepare(&mut controller, third.clone(), Some(&third_receipt));
    assert!(controller.ready.as_ref().unwrap().base_append.is_none());
    assert_eq!(
        controller
            .ready
            .as_ref()
            .unwrap()
            .base
            .to_delta()
            .expect("resident payload")
            .added,
        build_scene(
            &third,
            controller.ready.as_ref().unwrap().base.stamp().clone()
        )
        .unwrap()
        .added
    );
}
#[test]
pub(crate) fn sequential_appends_bind_each_immediate_predecessor() {
    let (before, _, _) = transition();
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before.clone(), None);
    let mut previous = controller.ready.as_ref().unwrap().base.clone();
    let mut drawing = before;
    for _ in 0..2 {
        let (after, receipt) = issued_edit(drawing);
        assert!(Arc::ptr_eq(receipt.after(), &after));
        prepare(&mut controller, after.clone(), Some(&receipt));
        let ready = controller.ready.as_ref().unwrap();
        assert!(ready
            .base_append
            .as_ref()
            .unwrap()
            .predecessor
            .same_as(&previous));
        assert_eq!(
            ready.base.to_delta().expect("resident payload").added,
            build_scene(&after, ready.base.stamp().clone())
                .unwrap()
                .added
        );
        assert_eq!(ready.base.stamp().object_revision, after.revision());
        previous = ready.base.clone();
        drawing = after;
    }
}
