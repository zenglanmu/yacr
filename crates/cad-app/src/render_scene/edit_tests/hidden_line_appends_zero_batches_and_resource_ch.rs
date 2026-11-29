#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn hidden_line_appends_zero_batches_and_resource_changes_fall_back() {
    let (before, after, changes) = transition();
    let receipt = DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes).unwrap();
    let inserted = match &receipt.delta {
        super::super::edit::CommitDelta::Append(inserted) => *inserted,
        other => panic!("expected an append receipt, got {other:?}"),
    };
    let layer = after.entity(inserted).unwrap().layer;
    let mut hidden = LayerOverrideSet::new();
    hidden.set(layer, false);
    let mut controller = CadSceneController::default();
    controller
        .prepare_shared(
            Some(before.clone()),
            DocumentId(1),
            None,
            &hidden,
            SpaceSelection::Model,
        )
        .unwrap();
    let count = controller.ready.as_ref().unwrap().base.batch_len();
    controller
        .prepare_shared_with_overlays_and_images_and_edit(
            Some(after.clone()),
            DocumentId(1),
            None,
            &hidden,
            SpaceSelection::Model,
            &OverlayInputs::default(),
            None,
            Some(&receipt),
        )
        .unwrap();
    let ready = controller.ready.as_ref().unwrap();
    assert!(ready.base_append.is_some());
    assert_eq!(
        ready.base.to_delta().expect("resident payload").added.len(),
        count
    );
    assert_eq!(
        ready.base.to_delta().expect("resident payload").added,
        build_scene_with_overrides(&after, ready.base.stamp().clone(), None, &hidden)
            .unwrap()
            .added
    );

    for change_font in [false, true] {
        let mut controller = CadSceneController::default();
        controller
            .prepare_shared(
                Some(before.clone()),
                DocumentId(1),
                Some(Arc::new(FontEngine::new())),
                &hidden,
                SpaceSelection::Model,
            )
            .unwrap();
        let fonts = if change_font {
            Some(Arc::new(FontEngine::new()))
        } else {
            None
        };
        controller
            .prepare_shared_with_overlays_and_images_and_edit(
                Some(after.clone()),
                DocumentId(1),
                fonts,
                &hidden,
                SpaceSelection::Model,
                &OverlayInputs::default(),
                None,
                Some(&receipt),
            )
            .unwrap();
        assert!(controller.ready.as_ref().unwrap().base_append.is_none());
    }
}
#[test]
pub(crate) fn failed_full_build_does_not_poison_points_for_subsequent_valid_append() {
    let mut host = HostController::with_demo_document([800.0, 600.0]).unwrap();
    host.create_point(p(5.0, 6.0)).unwrap();
    let before = host.drawing().unwrap();
    host.create_point(p(90.0, 60.0)).unwrap();
    let rejected = host.drawing().unwrap();
    let (after, receipt) = issued_edit(before.clone());
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before, None);
    let points = controller.point_markers.clone();
    let style = controller.point_display_style;
    let base = controller.ready.as_ref().unwrap().base.clone();
    controller.fail_after_point_staging = true;
    assert!(controller
        .prepare_shared(
            Some(rejected),
            DocumentId(1),
            None,
            &LayerOverrideSet::new(),
            SpaceSelection::Model
        )
        .is_err());
    assert_eq!(controller.point_markers, points);
    assert_eq!(controller.point_display_style, style);
    assert!(controller.ready.as_ref().unwrap().base.same_as(&base));
    prepare(&mut controller, after.clone(), Some(&receipt));
    assert!(controller.ready.as_ref().unwrap().base_append.is_some());
    let mut full = CadSceneController::default();
    prepare(&mut full, after, None);
    assert_eq!(controller.point_markers, full.point_markers);
    assert_eq!(controller.point_display_style, full.point_display_style);
    assert_eq!(
        controller.ready.as_ref().unwrap().highlight.added,
        full.ready.as_ref().unwrap().highlight.added
    );
}
#[test]
pub(crate) fn styled_dashed_line_uses_the_full_provider_and_compaction_path() {
    use cad_db::{DrawingDatabaseBuilder, Layer, LayerAttributes, LineType, LinetypePattern};
    use cad_domain::{DatabaseId, LayerId, LinetypeId};
    let mut builder = DrawingDatabaseBuilder::new(DatabaseId(1));
    builder
        .insert_layer(Layer {
            id: LayerId(0),
            name: "0".into(),
            visible: true,
        })
        .unwrap();
    builder
        .insert_linetype(LineType {
            id: LinetypeId(1),
            name: "DASHED".into(),
            pattern: LinetypePattern::from_elements([0.25, -0.125]),
            complex: false,
        })
        .unwrap();
    builder
        .set_layer_attributes(
            LayerId(0),
            LayerAttributes {
                linetype: "DASHED".into(),
                opacity: 0.5,
                ..LayerAttributes::default()
            },
        )
        .unwrap();
    let before = Arc::new(builder.finish().unwrap());
    let (after, receipt) = issued_edit(before.clone());
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before, None);
    prepare(&mut controller, after.clone(), Some(&receipt));
    let ready = controller.ready.as_ref().unwrap();
    assert!(ready.base_append.is_some());
    assert!(!ready
        .base
        .to_delta()
        .expect("resident payload")
        .added
        .is_empty());
    assert!(ready
        .base
        .to_delta()
        .expect("resident payload")
        .added
        .iter()
        .all(|batch| batch.alpha == 0.5));
    assert!(ready
        .base
        .metadata()
        .into_iter()
        .all(|batch| !batch.linetype.elements.is_empty()));
    assert_eq!(
        ready.base.to_delta().expect("resident payload").added,
        build_scene(&after, ready.base.stamp().clone())
            .unwrap()
            .added
    );
}
#[test]
pub(crate) fn changed_images_layers_and_vendor_snapshot_identity_force_full_build() {
    let (before, after, changes) = transition();
    let receipt = DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes).unwrap();
    for mode in 0..3 {
        let mut controller = CadSceneController::default();
        controller.set_vendor_representations(Some(Arc::new(VendorRepresentationStore::empty(7))));
        let images = Arc::new(DecodedImageCache::new());
        let layers = LayerOverrideSet::new();
        controller
            .prepare_shared_with_overlays_and_images(
                Some(before.clone()),
                DocumentId(1),
                None,
                &layers,
                SpaceSelection::Model,
                &OverlayInputs::default(),
                Some(images.clone()),
            )
            .unwrap();
        let mut layers = layers;
        let images = if mode == 0 {
            Arc::new(DecodedImageCache::new())
        } else {
            images
        };
        if mode == 1 {
            layers.set(cad_domain::LayerId(0), false);
        }
        if mode == 2 {
            controller
                .set_vendor_representations(Some(Arc::new(VendorRepresentationStore::empty(7))));
        }
        controller
            .prepare_shared_with_overlays_and_images_and_edit(
                Some(after.clone()),
                DocumentId(1),
                None,
                &layers,
                SpaceSelection::Model,
                &OverlayInputs::default(),
                Some(images),
                Some(&receipt),
            )
            .unwrap();
        assert!(
            controller.ready.as_ref().unwrap().base_append.is_none(),
            "mode={mode}"
        );
    }
}
