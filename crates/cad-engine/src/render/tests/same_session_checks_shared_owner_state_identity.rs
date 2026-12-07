#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn same_session_checks_shared_owner_state_identity() {
    let first = RenderSessionHandle::new(BackendPreference::Auto);
    let clone = first.clone();
    let other = RenderSessionHandle::new(BackendPreference::Auto);
    assert!(first.same_session(&clone));
    assert!(!first.same_session(&other));
}
#[test]
pub(crate) fn session_is_ui_independent_and_identical_view_does_not_dirty() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let view = ViewSnapshot::default();
    assert!(!session.apply_view_snapshot(view).unwrap());
    assert_eq!(session.frames_rendered(), 0);
    assert!(matches!(session.lifecycle(), RenderLifecycle::Detached));
}
#[test]
pub(crate) fn a_render_neutral_document_publish_keeps_the_published_scene() {
    let mut controller = cad_app::host::HostController::with_demo_document([800.0, 600.0]).unwrap();
    let before = controller.drawing().unwrap();
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.sync_drawing(Some(before.clone()));
    session.prepare().unwrap();
    let (input_before, content_before, prepared_before, base_before) = {
        let state = session.0.borrow();
        (
            state.input_revision,
            state.content_revision,
            state.prepared_identity,
            state.published_base_identity.clone(),
        )
    };

    controller.set_application_domain("bim").unwrap();
    assert!(
        Arc::ptr_eq(&before, &controller.drawing().unwrap()),
        "A3 keeps the drawing Arc across a domain write"
    );
    // The preserve-scene publish remains an engine capability for a future
    // metadata-only replacement; simulate it with a content-identical clone.
    let after = Arc::new((*before).clone());
    assert!(!Arc::ptr_eq(&before, &after));
    assert!(session.sync_drawing_preserving_scene(after.clone()));

    let state = session.0.borrow();
    assert_eq!(
        state.input_revision, input_before,
        "scene identity must not advance"
    );
    assert_eq!(state.content_revision, content_before, "no re-prepare");
    assert_eq!(state.prepared_identity, prepared_before);
    assert_eq!(state.published_base_identity, base_before);
    assert!(
        Arc::ptr_eq(state.incoming.borrow().as_ref().unwrap(), &after),
        "the newest document is visible to flags/validation"
    );
    assert!(
        Arc::ptr_eq(state.scene_drawing.borrow().as_ref().unwrap(), &before),
        "the published scene keeps the allocation it was built from"
    );
}

#[test]
pub(crate) fn an_edit_receipt_survives_overlay_syncs_and_clears_only_on_a_new_drawing() {
    let mut controller = cad_app::host::HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    let before = controller.drawing().unwrap();
    controller
        .begin_draw_tool(cad_app::DrawToolKind::Line)
        .unwrap();
    controller
        .capture_tool_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        })
        .unwrap();
    controller
        .capture_tool_point(Point3 {
            x: 10.0,
            y: 0.0,
            z: 0.0,
        })
        .unwrap();
    let (traced, receipt) = controller.confirm_draw_traced_with_edit().unwrap();
    assert!(traced.result.is_ok(), "the LINE command must succeed");
    let receipt = receipt.expect("LINE confirm binds a receipt");
    let after = controller.drawing().unwrap();

    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.sync_drawing(Some(before));
    session.prepare().unwrap();

    // A new drawing plus its receipt are atomic; then an overlay-only input
    // supersedes the mailbox without consuming the receipt.
    session.sync_drawing_with_edit(Some(after.clone()), Some(&receipt));
    let mut overlays = session.overlays();
    overlays.visibility.axes = false;
    assert!(session.set_overlays(overlays));
    assert!(
        session.0.borrow().latest_edit.is_some(),
        "an overlay-superseding preparation must retain the edit receipt"
    );
    session.prepare().unwrap();
    let prepared = session.controller_ready().expect("prepared scene");
    assert!(
        prepared.base_append.is_some(),
        "the receipt turns the new base into an append proof for the runtime"
    );
    // A same-Arc sync without a receipt must not erase it either.
    session.sync_drawing_with_edit(Some(after), None);
    assert!(
        session.0.borrow().latest_edit.is_some(),
        "a same-Arc post-commit sync preserves the receipt"
    );

    let unrelated = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    session.sync_drawing(Some(unrelated));
    assert!(
        session.0.borrow().latest_edit.is_none(),
        "a new/unrelated drawing clears the receipt"
    );
}
#[test]
pub(crate) fn an_edit_receipt_added_after_a_same_arc_publish_reschedules_preparation() {
    let mut controller = cad_app::host::HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller
        .begin_draw_tool(cad_app::DrawToolKind::Line)
        .unwrap();
    controller
        .capture_tool_point(Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        })
        .unwrap();
    controller
        .capture_tool_point(Point3 {
            x: 5.0,
            y: 0.0,
            z: 0.0,
        })
        .unwrap();
    let (_, receipt) = controller.confirm_draw_traced_with_edit().unwrap();
    let receipt = receipt.expect("receipt");
    let after = controller.drawing().unwrap();

    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.sync_drawing(Some(after.clone()));
    let content_before = session.0.borrow().content_revision;
    // Same drawing, receipt arrives late: only the preparation token advances,
    // so the append hint cannot be silently dropped.
    session.sync_drawing_with_edit(Some(after), Some(&receipt));
    let state = session.0.borrow();
    assert!(
        state.content_revision > content_before,
        "a late receipt schedules a preparation"
    );
    assert!(state.latest_edit.is_some());
}
#[test]
pub(crate) fn overlay_preparation_reuses_base_while_resource_replacement_invalidates_it() {
    let drawing = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.sync_drawing(Some(drawing));
    session.prepare().unwrap();
    let first = session.controller_ready().unwrap();
    let base = first.base.clone();
    let mut overlays = session.overlays();
    overlays.visibility.axes = false;
    assert!(session.set_overlays(overlays));
    session.prepare().unwrap();
    let overlay_scene = session.controller_ready().unwrap();
    assert!(base.same_as(&overlay_scene.base));
    assert_eq!(overlay_scene.base_revision, first.base_revision);
    let base_revision = overlay_scene.base_revision;
    assert!(session.set_images(Some(Arc::new(DecodedImageCache::new()))));
    session.prepare().unwrap();
    assert!(session.controller_ready().unwrap().base_revision > base_revision);
}
#[test]
pub(crate) fn dirty_frame_errors_and_lost_lifecycle_never_mark_clean_or_retry() {
    let mut dirty = runtime::FrameInvalidation::default();
    assert!(dirty.dirty());
    dirty.complete();
    assert!(!dirty.dirty());
    dirty.invalidate();
    assert!(dirty.dirty());
    let failed_render: Result<(), &str> = Err("synthetic render failure");
    if failed_render.is_ok() {
        dirty.complete();
    }
    assert!(dirty.dirty(), "failed rendering must leave the frame dirty");
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.fail_device("lost", true);
    assert!(matches!(session.lifecycle(), RenderLifecycle::Lost { .. }));
    assert!(session.render([0.0, 0.0], 1.0).unwrap().is_none());
    session.detach_device();
    assert_eq!(session.lifecycle(), RenderLifecycle::Detached);
}
#[test]
pub(crate) fn a_clear_colour_change_is_a_live_render_input() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let view = ViewSnapshot::default();
    assert_eq!(view.clear_color, [0.0, 0.0, 0.0, 1.0]);
    assert!(!session.apply_view_snapshot(view).unwrap());

    // A background-only change is a real view change: it round-trips through the
    // session's frame input (the value the renderer is handed) and marks the
    // frame dirty so the next frame repaints without any other input.
    let recoloured = ViewSnapshot {
        clear_color: [1.0, 0.0, 0.0, 1.0],
        ..ViewSnapshot::default()
    };
    session.apply_view_snapshot(recoloured.clone()).unwrap();
    assert_eq!(session.view_snapshot().clear_color, [1.0, 0.0, 0.0, 1.0]);
    assert!(session.cad_frame_dirty(), "the frame must repaint");
}
#[test]
pub(crate) fn a_cast_shadow_toggle_is_a_live_view_input_without_a_scene_rebuild() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let view = ViewSnapshot::default();
    assert!(!view.cast_shadows, "cast shadows are off by default");
    assert!(!session.apply_view_snapshot(view).unwrap());

    // Cast shadows are per-frame render input, not scene identity: a toggle
    // must repaint through the ordinary snapshot path and keep the base.
    let input_before = session.input_revision();
    let cast = ViewSnapshot {
        cast_shadows: true,
        sun: Some([0.0, 0.0, 1.0]),
        mode: ProjectionKind::ThreeD,
        ..ViewSnapshot::default()
    };
    session.apply_view_snapshot(cast.clone()).unwrap();
    assert!(session.view_snapshot().cast_shadows);
    assert!(session.cad_frame_dirty(), "the frame must repaint");
    assert_eq!(
        session.input_revision(),
        input_before,
        "a cast-shadow toggle is a view change, never a scene-identity rebuild"
    );

    // Turning it off is the same live input and returns to the default pixels.
    session
        .apply_view_snapshot(ViewSnapshot::default())
        .unwrap();
    assert!(!session.view_snapshot().cast_shadows);
}

#[test]
pub(crate) fn an_ibl_toggle_is_a_live_render_input_without_a_scene_rebuild() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let view = ViewSnapshot::default();
    assert!(!view.ibl_enabled, "the legacy lighting is the default");
    assert!(!session.apply_view_snapshot(view).unwrap());

    // ADR-0044: the flag is per-frame uniform data, so a toggle must repaint
    // through the ordinary snapshot inequality/`view_revision` path — and must
    // not be treated as a scene-identity change (that would rebuild the base).
    let before = session.input_revision();
    let enabled = ViewSnapshot {
        ibl_enabled: true,
        ..ViewSnapshot::default()
    };
    session.apply_view_snapshot(enabled.clone()).unwrap();
    assert!(session.view_snapshot().ibl_enabled);
    assert!(session.cad_frame_dirty(), "the frame must repaint");
    assert_eq!(
        session.input_revision(),
        before,
        "an IBL toggle is a view change, never a scene-identity rebuild"
    );

    // Round-trips back to the legacy lighting.
    session
        .apply_view_snapshot(ViewSnapshot::default())
        .unwrap();
    assert!(!session.view_snapshot().ibl_enabled);
}
#[test]
pub(crate) fn an_msaa_sample_request_is_a_live_view_input_and_only_1_2_4_are_accepted() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let view = ViewSnapshot::default();
    assert_eq!(
        view.msaa_samples, 1,
        "a direct/test renderer caller defaults to no MSAA"
    );
    assert!(!session.apply_view_snapshot(view.clone()).unwrap());

    // A sample-count-only change is a real view change: the snapshot inequality
    // covers the field, so it bumps `view_revision` and dirties the frame — and,
    // like the other frame uniform inputs, it must not invalidate the scene.
    let before = session.view_revision();
    let input_before = session.input_revision();
    let multisampled = ViewSnapshot {
        msaa_samples: 4,
        ..ViewSnapshot::default()
    };
    assert_ne!(view, multisampled, "the field participates in equality");
    session.apply_view_snapshot(multisampled.clone()).unwrap();
    assert_eq!(session.view_snapshot().msaa_samples, 4);
    assert!(
        session.view_revision() > before,
        "a sample-count change must advance the view revision"
    );
    assert!(session.cad_frame_dirty(), "the frame must repaint");
    assert_eq!(
        session.input_revision(),
        input_before,
        "MSAA is a view change, never a scene-identity rebuild"
    );

    // An unchanged request is a no-op.
    assert!(!session.apply_view_snapshot(multisampled).unwrap());

    // 3 is not one of the three supported levels: refused by name, never
    // rounded to 2 or 4, and the accepted view is left untouched.
    let invalid = ViewSnapshot {
        msaa_samples: 3,
        ..ViewSnapshot::default()
    };
    let error = session.apply_view_snapshot(invalid).unwrap_err();
    assert!(
        error.to_string().contains("msaa samples must be 1, 2 or 4"),
        "{error:?}"
    );
    assert_eq!(session.view_snapshot().msaa_samples, 4);
}
#[test]
pub(crate) fn drawing_replacement_and_equal_view_are_ui_free_inputs() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let drawing = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing();
    assert!(session.sync_drawing(drawing.clone()));
    assert!(!session.sync_drawing(drawing));
    let mut changed = ViewSnapshot::default();
    changed.camera.target.x += 1.0;
    assert!(session.apply_view_snapshot(changed.clone()).unwrap());
    let dirty = session.cad_frame_dirty();
    assert!(!session.apply_view_snapshot(changed).unwrap());
    assert_eq!(session.cad_frame_dirty(), dirty);
    assert_eq!(session.redraw_requests(), 0);
}
#[test]
pub(crate) fn sync_then_native_async_publication_uses_session_global_revisions() {
    use std::time::{Duration, Instant};

    let first = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    let second = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.sync_drawing(Some(first));
    session.prepare().unwrap();
    let sync_ready = session.current_prepared_scene().unwrap();
    assert_eq!((sync_ready.revision, sync_ready.base_revision), (1, 1));

    session.sync_drawing(Some(second));
    assert!(!session.preparation_current());
    session.request_preparation().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !session.preparation_current() {
        session.poll_preparation().unwrap();
        assert!(Instant::now() < deadline, "native preparation timed out");
        std::thread::yield_now();
    }
    let async_ready = session.current_prepared_scene().unwrap();
    assert!(async_ready.revision > sync_ready.revision);
    assert!(async_ready.base_revision > sync_ready.base_revision);
}
#[test]
pub(crate) fn input_mutation_invalidates_current_scene_until_reprepared() {
    let drawing = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.sync_drawing(Some(drawing));
    session.prepare().unwrap();
    let previous = session.controller_ready().unwrap();
    assert!(session.preparation_current());

    let images = Arc::new(DecodedImageCache::new());
    assert!(session.set_images(Some(images)));
    assert!(!session.preparation_current());
    assert!(session.current_prepared_scene().is_none());
    assert_eq!(
        session.controller_ready().unwrap().revision,
        previous.revision
    );
    session.apply_ready_updates().unwrap();

    assert!(session.set_overlay_visibility(OverlayVisibility {
        axes: false,
        ..OverlayVisibility::default()
    }));
    assert!(!session.preparation_current());
    assert!(session.current_prepared_scene().is_none());
    session.apply_ready_updates().unwrap();
}
#[test]
pub(crate) fn invalid_space_snapshot_is_rejected_atomically() {
    use cad_domain::LayoutId;

    let drawing = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    session.sync_drawing(Some(drawing));
    let before = session.view_snapshot();
    let input_revision = session.input_revision();
    let dirty = session.cad_frame_dirty();
    let invalid = ViewSnapshot {
        space: SpaceSelection::Paper(LayoutId(999_999)),
        ..before.clone()
    };
    assert!(session.apply_view_snapshot(invalid).is_err());
    assert_eq!(session.view_snapshot(), before);
    assert_eq!(session.input_revision(), input_revision);
    assert_eq!(session.cad_frame_dirty(), dirty);
}
#[test]
pub(crate) fn repeated_equal_setters_keep_input_token_stable() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let images = Arc::new(DecodedImageCache::new());
    assert!(session.set_images(Some(images.clone())));
    let token = session.input_revision();
    assert!(!session.set_images(Some(images)));
    assert!(!session.set_fonts(None));
    assert!(!session.set_layers(LayerOverrideSet::new()));
    assert!(!session.set_wipeout_frames(false));
    assert!(!session.set_selection(SelectionSet::new()));
    assert!(!session.set_overlay_visibility(OverlayVisibility::default()));
    assert_eq!(session.input_revision(), token);
}
/// `WIPEOUTFRAME` changes the base geometry, so the toggle must advance the
/// input token exactly once; an unchanged value stays a no-op.
#[test]
pub(crate) fn wipeout_frames_toggle_advances_the_input_and_unchanged_is_a_no_op() {
    let session = RenderSessionHandle::new(BackendPreference::Auto);
    let token = session.input_revision();
    assert!(session.set_wipeout_frames(true));
    assert!(
        session.input_revision() > token,
        "a frame toggle must invalidate the published base"
    );
    let toggled = session.input_revision();
    assert!(!session.set_wipeout_frames(true));
    assert_eq!(
        session.input_revision(),
        toggled,
        "an unchanged frame state must not churn the base"
    );
}
