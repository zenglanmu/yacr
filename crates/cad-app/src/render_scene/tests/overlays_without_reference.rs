#![allow(unused_imports, unused_macros)]
use super::*;

/// Overlay inputs with the reference axes/grid off, so a test isolates the
/// selection/preview overlay from the world-space reference overlays.
pub(crate) fn overlays_without_reference() -> OverlayInputs {
    OverlayInputs {
        visibility: OverlayVisibility {
            axes: false,
            grid: false,
            ..OverlayVisibility::default()
        },
        ..OverlayInputs::default()
    }
}
pub(crate) fn prepare(
    controller: &mut CadSceneController,
    db: Option<&DrawingDatabase>,
    fonts: Option<Arc<FontEngine>>,
) -> CadResult<()> {
    controller.prepare(
        db,
        DocumentId(73),
        fonts,
        &LayerOverrideSet::new(),
        SpaceSelection::Model,
    )
}
#[test]
pub(crate) fn fonts_change_rebuilds_the_base_and_a_repeat_is_a_no_op() {
    let db = DrawingDatabaseBuilder::new(DatabaseId(9)).finish().unwrap();
    let mut controller = CadSceneController::default();
    let first_fonts = Arc::new(FontEngine::new());
    controller.fonts_changed();
    prepare(&mut controller, Some(&db), Some(first_fonts.clone())).unwrap();
    let first = controller.ready.as_ref().unwrap();
    assert_eq!(first.base.stamp().document, DocumentId(73));
    assert_eq!(first.base.stamp().object_revision, db.revision());
    let base = first.base.clone();
    let base_revision = first.base_revision;
    let revision = first.revision;
    prepare(&mut controller, Some(&db), Some(first_fonts)).unwrap();
    assert_eq!(controller.ready.as_ref().unwrap().revision, revision);
    assert!(base.same_as(&controller.ready.as_ref().unwrap().base));
    controller.fonts_changed();
    prepare(
        &mut controller,
        Some(&db),
        Some(Arc::new(FontEngine::new())),
    )
    .unwrap();
    assert!(controller.ready.as_ref().unwrap().base_revision > base_revision);
}
#[test]
pub(crate) fn viewport_grid_change_rebuilds_overlay_without_rebuilding_base() {
    let db = Arc::new(db_with_line());
    let layers = LayerOverrideSet::new();
    let mut overlays = OverlayInputs {
        viewport_bounds: Some((
            cad_domain::Point3 {
                x: -10.0,
                y: -5.0,
                z: 0.0,
            },
            cad_domain::Point3 {
                x: 10.0,
                y: 5.0,
                z: 0.0,
            },
        )),
        visibility: OverlayVisibility {
            grid: true,
            axes: false,
            ..OverlayVisibility::default()
        },
        ..OverlayInputs::default()
    };
    let mut controller = CadSceneController::default();
    controller
        .prepare_shared_with_overlays(
            Some(db.clone()),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
        )
        .unwrap();
    let base = controller.ready.as_ref().unwrap().base.clone();
    let base_revision = controller.ready.as_ref().unwrap().base_revision;
    let revision = controller.ready.as_ref().unwrap().revision;
    overlays.viewport_bounds = Some((
        cad_domain::Point3 {
            x: 1000.0,
            y: -2.0,
            z: 0.0,
        },
        cad_domain::Point3 {
            x: 1400.0,
            y: 2.0,
            z: 0.0,
        },
    ));
    controller
        .prepare_shared_with_overlays(
            Some(db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
        )
        .unwrap();
    let current = controller.ready.as_ref().unwrap();
    assert!(base.same_as(&current.base));
    assert_eq!(current.base_revision, base_revision);
    assert!(current.revision > revision);
}
#[test]
pub(crate) fn image_cache_is_carried_into_the_prepared_scene_and_a_repeat_is_a_no_op() {
    let db = Arc::new(db_with_line());
    let mut controller = CadSceneController::default();
    let layers = LayerOverrideSet::new();
    let overlays = overlays_without_reference();
    let cache = Arc::new(DecodedImageCache::new());
    controller
        .prepare_shared_with_overlays_and_images(
            Some(db.clone()),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
            Some(cache.clone()),
        )
        .unwrap();
    let first = controller.ready.as_ref().unwrap();
    let carried = first.images.as_ref().expect("cache is carried");
    assert!(Arc::ptr_eq(carried, &cache));
    let base = first.base.clone();
    let base_revision = first.base_revision;
    let revision = first.revision;

    // The same cache pointer is a no-op: the base Arc is reused.
    controller
        .prepare_shared_with_overlays_and_images(
            Some(db.clone()),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
            Some(cache.clone()),
        )
        .unwrap();
    assert_eq!(controller.ready.as_ref().unwrap().revision, revision);
    assert!(base.same_as(&controller.ready.as_ref().unwrap().base));

    // A new cache pointer rebuilds the base and carries the new cache.
    let replacement = Arc::new(DecodedImageCache::new());
    controller
        .prepare_shared_with_overlays_and_images(
            Some(db.clone()),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
            Some(replacement.clone()),
        )
        .unwrap();
    let after = controller.ready.as_ref().unwrap();
    assert!(after.base_revision > base_revision);
    assert!(Arc::ptr_eq(after.images.as_ref().unwrap(), &replacement));

    // `None` is the previous behaviour and clears the carried cache.
    controller
        .prepare_shared_with_overlays_and_images(
            Some(db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
            None,
        )
        .unwrap();
    assert!(controller.ready.as_ref().unwrap().images.is_none());
}
#[test]
pub(crate) fn failed_build_keeps_previous_version_and_close_publishes_empty_scene() {
    let db = DrawingDatabaseBuilder::new(DatabaseId(9)).finish().unwrap();
    let mut controller = CadSceneController::default();
    prepare(&mut controller, Some(&db), None).unwrap();
    let previous = controller.ready.as_ref().unwrap().revision;
    assert!(controller
        .prepare(
            Some(&db),
            DocumentId(73),
            None,
            &LayerOverrideSet::new(),
            SpaceSelection::Paper(LayoutId(999)),
        )
        .is_err());
    assert_eq!(controller.ready.as_ref().unwrap().revision, previous);
    assert!(controller.diagnostic.is_some());
    prepare(&mut controller, None, None).unwrap();
    let closed = controller.ready.as_ref().unwrap();
    assert!(closed.base.batch_len() == 0 && closed.highlight.added.is_empty());
    assert!(closed.revision > previous);
    assert!(controller.diagnostic.is_none());
}
#[test]
pub(crate) fn shared_adoption_distinguishes_opens_even_with_equal_database_identity() {
    let first = Arc::new(DrawingDatabaseBuilder::new(DatabaseId(8)).finish().unwrap());
    let second = Arc::new((*first).clone());
    let mut controller = CadSceneController::default();
    let layers = LayerOverrideSet::new();
    controller
        .prepare_shared(
            Some(first.clone()),
            DocumentId(1),
            None,
            &layers,
            SpaceSelection::Model,
        )
        .unwrap();
    let revision = controller.ready.as_ref().unwrap().base_revision;
    controller
        .prepare_shared(
            Some(first),
            DocumentId(1),
            None,
            &layers,
            SpaceSelection::Model,
        )
        .unwrap();
    assert_eq!(controller.ready.as_ref().unwrap().base_revision, revision);
    controller
        .prepare_shared(
            Some(second),
            DocumentId(1),
            None,
            &layers,
            SpaceSelection::Model,
        )
        .unwrap();
    assert!(controller.ready.as_ref().unwrap().base_revision > revision);
}
pub(crate) fn db_with_line() -> DrawingDatabase {
    use cad_db::{DbEntity, DbObject, Layer};
    use cad_domain::{EntityId, LayerId, ObjectId, Point3, Revision, SemanticGeometry, SpaceId};
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(9));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    b.insert_entity(DbEntity {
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
            start: Point3 {
                x: 0.0,
                y: 0.0,
                z: 0.0,
            },
            end: Point3 {
                x: 5.0,
                y: 0.0,
                z: 0.0,
            },
        },
        draw_order: 0,
    })
    .unwrap();
    b.finish().unwrap()
}
#[test]
pub(crate) fn entity_selection_change_publishes_flags_without_rebuilding_the_overlay() {
    use crate::selection::{model_ref, SelectionSet};
    let db = db_with_line();
    let mut controller = CadSceneController::default();
    let layers = LayerOverrideSet::new();
    let empty = overlays_without_reference();
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &empty,
        )
        .unwrap();
    let first = controller.ready.as_ref().unwrap();
    let base = first.base.clone();
    let base_revision = first.base_revision;
    let highlight = first.highlight.clone();
    assert!(first.highlight.added.is_empty());
    assert!(first.entity_flags.is_empty());

    // Selecting the line is the flags path: the base and the (empty) overlay
    // delta are both reused; only the entity flags change.
    let overlays = OverlayInputs {
        selection: SelectionSet::from_refs([model_ref(DocumentId(73), cad_domain::EntityId(1))]),
        visibility: OverlayVisibility {
            axes: false,
            grid: false,
            ..OverlayVisibility::default()
        },
        ..OverlayInputs::default()
    };
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
        )
        .unwrap();
    let after = controller.ready.as_ref().unwrap();
    assert!(
        base.same_as(&after.base),
        "the base drawing must be reused across a selection change"
    );
    assert_eq!(after.base_revision, base_revision);
    assert!(
        Arc::ptr_eq(&highlight, &after.highlight),
        "an entity-level selection must not rebuild the overlay delta"
    );
    assert!(after.highlight.added.is_empty());
    assert_eq!(
        after.entity_flags,
        vec![(
            model_ref(DocumentId(73), cad_domain::EntityId(1)),
            cad_scene::FLAG_SELECTED
        )]
    );

    // Rebuilding with the same selection is a no-op (revision unchanged).
    let revision = after.revision;
    controller
        .prepare_with_overlays(
            Some(&db),
            DocumentId(73),
            None,
            &layers,
            SpaceSelection::Model,
            &overlays,
        )
        .unwrap();
    assert_eq!(controller.ready.as_ref().unwrap().revision, revision);
}
