#![allow(unused_imports, unused_macros)]
use super::*;

pub(crate) fn p(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}
/// Run one command and return `(pre-commit snapshot, post-commit snapshot, the
/// authoritative changeset the commit published)`.
pub(crate) fn commit(
    host: &mut HostController,
    id: CommandId,
    payload: CommandPayload,
) -> (Arc<DrawingDatabase>, Arc<DrawingDatabase>, Arc<ChangeSet>) {
    let before = host.drawing().unwrap();
    let traced = host
        .execute_traced(Command {
            schema_version: 1,
            id,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload,
        })
        .unwrap();
    let outcome = traced.result.unwrap();
    let changes = outcome
        .changes
        .clone()
        .expect("a committed create publishes a ChangeSet");
    (before, host.drawing().unwrap(), changes)
}
pub(crate) fn line_points() -> CommandPayload {
    CommandPayload::Points(vec![p(2.0, 3.0), p(4.0, 5.0)])
}
pub(crate) fn transition() -> (Arc<DrawingDatabase>, Arc<DrawingDatabase>, Arc<ChangeSet>) {
    let mut host = HostController::with_demo_document([800.0, 600.0]).unwrap();
    commit(&mut host, CommandId::CreateLine, line_points())
}
pub(crate) fn prepare_fonts(
    controller: &mut CadSceneController,
    db: Arc<DrawingDatabase>,
    fonts: Option<Arc<FontEngine>>,
    edit: Option<&DrawingEditReceipt>,
) {
    controller
        .prepare_shared_with_overlays_and_images_and_edit(
            Some(db),
            DocumentId(1),
            fonts,
            &LayerOverrideSet::new(),
            SpaceSelection::Model,
            &OverlayInputs::default(),
            None,
            edit,
        )
        .unwrap();
}
pub(crate) fn prepare(
    controller: &mut CadSceneController,
    db: Arc<DrawingDatabase>,
    edit: Option<&DrawingEditReceipt>,
) {
    prepare_fonts(controller, db, None, edit);
}
/// A test font engine with the repository's open font as the fallback, so a
/// created TEXT really shapes into batches. Without it both paths would still
/// agree, but on the unshaped placeholder — a vacuous comparison.
pub(crate) fn test_fonts() -> Arc<FontEngine> {
    let mut fonts = FontEngine::new();
    fonts
        .register(
            "osifont.ttf",
            Arc::from(include_bytes!("../../../../../fonts/osifont.ttf").as_slice()),
        )
        .unwrap();
    fonts.set_fallback(vec!["osifont.ttf".into()]);
    Arc::new(fonts)
}
#[test]
pub(crate) fn line_append_matches_full_assembly_and_retains_predecessor_across_overlay() {
    let (before, after, changes) = transition();
    let receipt = DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes).unwrap();
    let mut controller = CadSceneController::default();
    prepare(&mut controller, before, None);
    let predecessor = controller.ready.as_ref().unwrap().base.clone();
    prepare(&mut controller, after.clone(), Some(&receipt));
    let ready = controller.ready.as_ref().unwrap();
    let append = ready.base_append.as_ref().expect("authorized append");
    assert!(append.predecessor.same_as(&predecessor));
    assert_eq!(append.keep_batches, predecessor.batch_len());
    let full = build_scene(&after, ready.base.stamp().clone()).unwrap();
    assert_eq!(
        ready.base.to_delta().expect("resident payload").added,
        full.added
    );
    assert_eq!(ready.base.images(), full.images);
    assert_eq!(ready.base.masks(), full.masks);
    let mut overlays = OverlayInputs::default();
    overlays.visibility.axes = !overlays.visibility.axes;
    controller
        .prepare_shared_with_overlays_and_images_and_edit(
            Some(after),
            DocumentId(1),
            None,
            &LayerOverrideSet::new(),
            SpaceSelection::Model,
            &overlays,
            None,
            Some(&receipt),
        )
        .unwrap();
    assert!(controller
        .ready
        .as_ref()
        .unwrap()
        .base_append
        .as_ref()
        .unwrap()
        .predecessor
        .same_as(&predecessor));
}
#[test]
pub(crate) fn line_append_rejects_wrong_predecessor_and_font_changes() {
    for font_change in [false, true] {
        let (before, after, changes) = transition();
        let receipt =
            DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes).unwrap();
        let mut controller = CadSceneController::default();
        let adopted = if font_change {
            before
        } else {
            Arc::new(before.as_ref().clone())
        };
        prepare(&mut controller, adopted, None);
        if font_change {
            controller.fonts_changed();
        }
        prepare(&mut controller, after.clone(), Some(&receipt));
        let ready = controller.ready.as_ref().unwrap();
        assert!(ready.base_append.is_none());
        assert_eq!(
            ready.base.to_delta().expect("resident payload").added,
            build_scene(&after, ready.base.stamp().clone())
                .unwrap()
                .added
        );
    }
}
#[test]
pub(crate) fn non_line_single_entity_inserts_take_the_append_path() {
    let fonts = test_fonts();
    let cases: Vec<(&str, CommandId, CommandPayload)> = vec![
        (
            "circle",
            CommandId::CreateCircle,
            CommandPayload::Points(vec![p(10.0, 10.0), p(30.0, 10.0)]),
        ),
        (
            "open lwpolyline",
            CommandId::CreatePolyline,
            CommandPayload::Points(vec![p(1.0, 1.0), p(2.0, 4.0), p(6.0, 2.0)]),
        ),
        (
            "closed lwpolyline (RECTANG)",
            CommandId::CreateRectangle,
            CommandPayload::Points(vec![p(20.0, 20.0), p(60.0, 45.0)]),
        ),
        (
            "text",
            CommandId::CreateText,
            CommandPayload::Text {
                position: p(100.0, 100.0),
                text: "YACR".into(),
                height: 25.0,
            },
        ),
    ];
    for (label, id, payload) in cases {
        let mut host = HostController::with_demo_document([800.0, 600.0]).unwrap();
        let (before, after, changes) = commit(&mut host, id, payload);
        let receipt = DrawingEditReceipt::from_commit(before.clone(), after.clone(), &changes)
            .unwrap_or_else(|| panic!("{label}: a single model insert must be admitted"));
        let mut controller = CadSceneController::default();
        prepare_fonts(&mut controller, before, Some(fonts.clone()), None);
        prepare_fonts(
            &mut controller,
            after.clone(),
            Some(fonts.clone()),
            Some(&receipt),
        );
        let ready = controller.ready.as_ref().unwrap();
        assert!(ready.base_append.is_some(), "{label}: append proof");
        assert!(
            !ready
                .base
                .to_delta()
                .expect("resident payload")
                .added
                .is_empty(),
            "{label}: the entity draws"
        );
        let full = build_scene_with_fonts(&after, ready.base.stamp().clone(), Some(fonts.clone()))
            .unwrap();
        assert_eq!(
            ready.base.to_delta().expect("resident payload").added,
            full.added,
            "{label}: batches"
        );
        assert_eq!(ready.base.images(), full.images, "{label}: images");
        assert_eq!(ready.base.masks(), full.masks, "{label}: masks");
    }
}
#[test]
pub(crate) fn point_insert_is_restricted_to_the_full_rebuild() {
    // A visible POINT's glyph is drawing-wide marker overlay state
    // (`$PDMODE`/`$PDSIZE` scan) that only a full base rebuild recomputes, so the
    // receipt must decline even though the insert is otherwise well-formed.
    let mut host = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let (before, after, changes) = commit(
        &mut host,
        CommandId::CreatePoint,
        CommandPayload::Points(vec![p(5.0, 6.0)]),
    );
    assert_eq!(dirty_entities(&changes).len(), 1);
    assert!(DrawingEditReceipt::from_commit(before, after, &changes).is_none());

    let mut host = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let (_, receipt) = host
        .execute_traced_with_edit(Command {
            schema_version: 1,
            id: CommandId::CreatePoint,
            document: DocumentId(1),
            viewport: ViewportId(1),
            payload: CommandPayload::Points(vec![p(7.0, 8.0)]),
        })
        .unwrap();
    assert!(receipt.is_none(), "the host funnel declines a POINT insert");
}
/// Insert one entity through the sanctioned transaction path on a clone of
/// `before`, returning the new snapshot and the changeset the commit published.
pub(crate) fn insert_entity(
    before: &Arc<DrawingDatabase>,
    geometry: SemanticGeometry,
    type_key: &str,
) -> (Arc<DrawingDatabase>, ChangeSet) {
    let mut after = before.as_ref().clone();
    let id = after.allocate_entity_id();
    let draw_order = before
        .model_space()
        .iter()
        .map(|entity| entity.draw_order)
        .max()
        .unwrap_or(-1)
        + 1;
    let mut transaction = after
        .begin_drawing_transaction("test: single insert", TransactionId(1))
        .unwrap();
    transaction
        .insert_entity(DbEntity {
            object: DbObject {
                id: ObjectId(id.0),
                type_key: type_key.into(),
                revision: Revision(0),
                source_handle: None,
            },
            id,
            layer: LayerId(0),
            space: SpaceId::Model,
            geometry,
            draw_order,
        })
        .unwrap();
    let changes = transaction.commit().unwrap();
    (Arc::new(after), changes)
}
#[test]
pub(crate) fn receipt_declines_an_image_insert() {
    let host = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let before = host.drawing().unwrap();
    let (after, changes) = insert_entity(
        &before,
        SemanticGeometry::Image {
            origin: p(0.0, 0.0),
            u: p(1.0, 0.0),
            v: p(0.0, 1.0),
            pixels: [1.0, 1.0],
            file: None,
            clip: None,
            visible: true,
            adjust: cad_domain::ImageAdjust::default(),
        },
        "AcDbRasterImage",
    );
    assert!(changes.follows(before.id(), before.revision()));
    assert!(matches!(
        changes.changes.as_slice(),
        [ObjectChange::Insert(_)]
    ));
    assert!(
        DrawingEditReceipt::from_commit(before, after, &changes).is_none(),
        "an IMAGE insert always contributes raster draw items the append path cannot upload"
    );
}
#[test]
pub(crate) fn receipt_declines_a_mask_insert() {
    let host = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let before = host.drawing().unwrap();
    let (after, changes) = insert_entity(
        &before,
        SemanticGeometry::Mask {
            boundary: vec![p(0.0, 0.0), p(2.0, 0.0), p(2.0, 2.0)],
            inverted: false,
        },
        "AcDbWipeout",
    );
    assert!(changes.follows(before.id(), before.revision()));
    assert!(matches!(
        changes.changes.as_slice(),
        [ObjectChange::Insert(_)]
    ));
    assert!(
        DrawingEditReceipt::from_commit(before, after, &changes).is_none(),
        "a WIPEOUT/MASK insert always contributes mask draw items the append path cannot upload"
    );
}
#[test]
pub(crate) fn appendable_delta_requires_no_image_or_mask_draw_items() {
    let delta = SceneDelta {
        stamp: TaskStamp::new(DocumentId(1), 1),
        added: vec![],
        images: vec![],
        masks: vec![],
    };
    assert!(super::super::appendable_delta(&delta));

    let with_image = SceneDelta {
        images: vec![ImageBatch {
            resource: ResourceKey("yacr-test.png".into()),
            transform: Transform3::identity(),
            clip: None,
            alpha: 1.0,
            draw_order: 0,
            sources: vec![],
            adjust: cad_domain::ImageAdjust::default(),
        }],
        ..delta.clone()
    };
    assert!(!super::super::appendable_delta(&with_image));

    let with_mask = SceneDelta {
        masks: vec![MaskBatch {
            polygon: Arc::from(vec![p(0.0, 0.0), p(2.0, 0.0), p(2.0, 2.0)]),
            inverted: false,
            frame: None,
            draw_order: 0,
            sources: vec![],
        }],
        ..delta
    };
    assert!(!super::super::appendable_delta(&with_mask));
}
