#![allow(unused_imports, unused_macros)]
use super::*;

/// DETERMINISTIC HARDWARE: a CPU-ready new base whose GPU upload is still
/// pending must never be presented as the resident old base (or any stale
/// frame). The real chunked upload leaves `pending_upload` set after one pass
/// because the base needs more than the 4 slices / 256 batches per pass.
#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "hardware GPU: run explicitly on a real adapter (P620/Vulkan)"]
pub(crate) fn current_cpu_scene_with_uncommitted_new_base_never_presents_old_base() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let gpu = headless_gpu();
    session.attach_device(gpu.device, gpu.queue).unwrap();

    // A small, fully committed old scene.
    let small = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    session.sync_drawing(Some(small));
    session.prepare().unwrap();
    drive_uploads(&session);
    let old_frame = session
        .render([800.0, 600.0], 1.0)
        .unwrap()
        .expect("old committed frame");
    assert_eq!(old_frame.completeness, FrameCompleteness::CurrentScene);
    let old_batches = renderer_batch_count(&session);

    // A large new drawing: CPU-ready immediately, GPU upload chunked and pending.
    session.sync_drawing(Some(Arc::new(db_with_lines(1500))));
    session.prepare().unwrap();
    assert!(session.preparation_current());
    session.apply_ready_updates().unwrap();
    {
        let state = session.0.borrow();
        let ready = state.controller.ready.as_ref().unwrap();
        assert!(
            !state
                .runtime
                .scene_committed(ready.revision, ready.base_revision),
            "the new base must still be uncommitted after one chunked pass"
        );
        assert!(
            state.runtime.uploading(),
            "a real (non-mocked) upload must be pending"
        );
    }
    assert!(
        session.render([800.0, 600.0], 1.0).unwrap().is_none(),
        "an uncommitted new base must strict-wait, never the resident old base"
    );
    assert!(!session.current_drawing_presented());

    // Only once the upload commits may the new scene be labeled CurrentScene.
    drive_uploads(&session);
    let new_frame = session
        .render([800.0, 600.0], 1.0)
        .unwrap()
        .expect("new committed frame");
    assert_eq!(new_frame.completeness, FrameCompleteness::CurrentScene);
    assert!(session.current_drawing_presented());
    assert!(renderer_batch_count(&session) > old_batches);
}
/// `count` separated filled quads, each carrying one stable face source on both
/// of its triangles, so selecting every face as a sub-element produces one
/// overlay batch per entity. More than 1024 of them need more than the four
/// 256-batch staging slices of one chunked pass: the real suffix upload stays
/// pending after the first `apply_ready_updates`.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn db_with_face_quads(count: usize) -> DrawingDatabase {
    let mut b = DrawingDatabaseBuilder::new(DatabaseId(1));
    b.insert_layer(Layer {
        id: LayerId(0),
        name: "0".into(),
        visible: true,
    })
    .unwrap();
    for i in 0..count {
        let id = i as u128 + 1;
        let face = cad_domain::SubElementId {
            source_key: format!("face-{id}"),
            topology_revision: Revision(0),
        };
        let mut entity = quad_entity(id, i as f64 * 4.0, 0.0, 1.0);
        match &mut entity.geometry {
            SemanticGeometry::Mesh(mesh) => {
                mesh.face_sources = vec![Some(face); mesh.triangles.len()];
            }
            other => panic!("the quad fixture must be a mesh, got {other:?}"),
        }
        b.insert_entity(entity).unwrap();
    }
    b.finish().unwrap()
}
/// DETERMINISTIC HARDWARE: while an overlay-suffix upload is still pending on an
/// unchanged resident base, the frame must be labeled `PendingOverlayInputs` and
/// must show the **stale suffix that is still resident** — never a truncated
/// base-only scene and never `CurrentScene`. Selecting every mesh face as a
/// sub-element makes the suffix span several chunked passes with the real limits.
#[cfg(not(target_arch = "wasm32"))]
#[test]
#[ignore = "hardware GPU: run explicitly on a real adapter (P620/Vulkan)"]
pub(crate) fn pending_overlay_upload_never_labels_stale_suffix_current() {
    // More than 4 staging slices x 256 batches: one `apply_ready_updates` pass
    // cannot commit this suffix, so the pending state below is deterministic.
    const FACES: usize = 1100;

    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let gpu = headless_gpu();
    session.attach_device(gpu.device, gpu.queue).unwrap();

    let drawing = Arc::new(db_with_face_quads(FACES));
    session.sync_drawing(Some(drawing));
    session.prepare().unwrap();
    drive_uploads(&session);
    let base_pub = session.0.borrow().base_publication_revision;
    let document = session
        .current_prepared_scene()
        .expect("published scene")
        .base
        .stamp()
        .document;
    let committed_batches = renderer_batch_count(&session);
    let base_batches = session.0.borrow().runtime.base_batches_for_test();
    let suffix_commits_before = session.overlay_suffix_commits();
    assert_ne!(
        committed_batches, base_batches,
        "this fixture must have a real overlay suffix, otherwise the check below is vacuous"
    );
    assert_eq!(
        session
            .render([800.0, 600.0], 1.0)
            .unwrap()
            .unwrap()
            .completeness,
        FrameCompleteness::CurrentScene
    );

    // Same base, but selecting every face makes the overlay suffix span several
    // chunked passes: the renderer still holds the stale previous suffix.
    let selection = SelectionSet::from_refs((0..FACES).map(|i| {
        let id = i as u128 + 1;
        SelectionRef {
            document,
            entity: EntityId(id),
            instance: InstancePath::default(),
            sub_element: Some(cad_domain::SubElementId {
                source_key: format!("face-{id}"),
                topology_revision: Revision(0),
            }),
        }
    }));
    assert!(session.set_selection(selection));
    session.prepare().unwrap();
    session.apply_ready_updates().unwrap();
    {
        let state = session.0.borrow();
        let ready = state.controller.ready.as_ref().unwrap();
        assert_eq!(state.runtime.applied_base_for_test(), Some(base_pub));
        assert!(
            !state
                .runtime
                .scene_committed(ready.revision, ready.base_revision),
            "the overlay suffix must still be uncommitted"
        );
        assert!(
            state.runtime.uploading(),
            "a real overlay upload is pending"
        );
    }
    let during = session
        .render([800.0, 600.0], 1.0)
        .unwrap()
        .expect("pending-overlay frame during the overlay upload");
    assert_eq!(
        during.completeness,
        FrameCompleteness::PendingOverlayInputs,
        "a stale overlay suffix must never be labeled CurrentScene"
    );
    assert_eq!(
        renderer_batch_count(&session),
        committed_batches,
        "the pending frame shows the stale suffix still resident, never a truncated base"
    );
    assert_eq!(
        session.overlay_suffix_commits(),
        suffix_commits_before,
        "a staged (uncommitted) suffix upload must not count as a suffix commit"
    );
    assert!(!session.current_drawing_presented());

    drive_uploads(&session);
    let restored = session
        .render([800.0, 600.0], 1.0)
        .unwrap()
        .expect("restored frame");
    assert_eq!(restored.completeness, FrameCompleteness::CurrentScene);
    assert!(session.current_drawing_presented());
    assert_eq!(
        session.overlay_suffix_commits(),
        suffix_commits_before + 1,
        "the pending upload commits exactly once"
    );
    assert!(renderer_batch_count(&session) > committed_batches);
}
