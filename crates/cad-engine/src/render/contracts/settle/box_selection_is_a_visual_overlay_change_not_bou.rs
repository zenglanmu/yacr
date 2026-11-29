#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn box_selection_is_a_visual_overlay_change_not_bounds_or_flags_only() {
    let session = session_with_published_base();
    session.set_grid_settle_timeout(NO_SETTLE);
    pan_step(&session, 80.0);
    assert!(session.grid_refresh_pending());
    let armed = session.diagnostics();
    let base_before = session
        .current_prepared_scene()
        .expect("published scene")
        .base
        .clone();

    // A box-only change: same camera/bounds, same entity flags, only the live
    // rubber band moves. Its fingerprint is a visual-overlay input, so it must
    // take the immediate `advance_input` path and never the bounds-only one.
    let mut overlays = session.overlays();
    overlays.selection_box = Some(cad_app::render_scene::BoxSelectionPreview {
        segments: vec![
            [p(0.0, 0.0), p(10.0, 0.0)],
            [p(10.0, 0.0), p(10.0, 10.0)],
            [p(10.0, 10.0), p(0.0, 10.0)],
            [p(0.0, 10.0), p(0.0, 0.0)],
        ],
        crossing: false,
    });
    assert!(session.set_overlays(overlays));
    let after = session.diagnostics();
    assert_eq!(
        after.input_revision,
        armed.input_revision + 1,
        "a box-only change is a visual (scene-identity) change, not flags-only"
    );
    assert_eq!(
        after.requested_token,
        armed.requested_token + 1,
        "a visual change schedules a preparation immediately"
    );
    assert!(
        !session.grid_refresh_pending(),
        "the immediate visual path clears the deferred refresh"
    );
    assert!(
        session.current_prepared_scene().is_none(),
        "the bounds-only path keeps the published scene current; a visual change must not"
    );

    // The rebuild touches only the overlay: the base `Arc` is reused and the box
    // is the new highlight batch at its own draw order.
    session.prepare().unwrap();
    let after_prepare = session.controller_ready().expect("prepared scene");
    assert!(base_before.same_as(&after_prepare.base));
    let box_batches: Vec<_> = after_prepare
        .highlight
        .added
        .iter()
        .filter(|batch| batch.draw_order == cad_app::render_scene::BOX_SELECT_DRAW_ORDER)
        .collect();
    assert_eq!(box_batches.len(), 1, "one box-selection batch");
    assert_eq!(
        box_batches[0].color,
        cad_app::render_scene::BOX_SELECT_WINDOW_COLOR
    );
}
#[test]
pub(crate) fn hover_after_submission_is_not_regressed_by_the_published_scene() {
    let session = session_with_published_base();
    // A live ref resolved from the published base, so the flags actually resolve.
    let reference = session
        .current_prepared_scene()
        .expect("published scene")
        .base
        .resident_batches()
        .expect("resident payload")
        .iter()
        .flat_map(|batch| batch.sources.iter())
        .find(|reference| reference.sub_element.is_none())
        .cloned()
        .expect("a resident whole-entity ref");

    // Submit a preparation, then move the hover before it lands (the worker
    // result carries the pre-hover flags).
    session.set_grid_settle_timeout(NO_SETTLE);
    pan_step(&session, 120.0);
    session.set_grid_settle_timeout(Duration::ZERO);
    session.poll_preparation().unwrap();
    let mut overlays = session.overlays();
    overlays.hovered = SelectionSet::from_refs([reference.clone()]);
    assert!(session.set_overlays(overlays));

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        session.poll_preparation().unwrap();
        let diagnostics = session.diagnostics();
        if diagnostics.prepared_token == Some(diagnostics.requested_token) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the publication after the hover change timed out"
        );
        std::thread::yield_now();
    }

    let ready = session.current_prepared_scene().expect("published scene");
    assert!(
        ready
            .entity_flags
            .iter()
            .any(|(flagged, bits)| { flagged.entity == reference.entity && *bits != 0 }),
        "the publication boundary must use the LATEST hover, not the submitted one"
    );
}
#[test]
pub(crate) fn document_switch_and_geometry_edits_are_immediate_and_clear_pending() {
    let session = session_with_published_base();
    session.set_grid_settle_timeout(NO_SETTLE);
    pan_step(&session, 90.0);
    assert!(session.grid_refresh_pending());
    let armed = session.diagnostics();

    // A geometry edit (a new drawing `Arc`, as an undo/edit produces) is immediate.
    let other = cad_app::host::HostController::with_demo_document([800.0, 600.0])
        .unwrap()
        .drawing()
        .unwrap();
    assert!(session.sync_drawing(Some(other)));
    assert!(
        !session.grid_refresh_pending(),
        "a geometry/document change clears the deferred refresh"
    );
    assert!(
        session.diagnostics().input_revision > armed.input_revision,
        "a geometry edit bumps the scene identity immediately"
    );

    // A document switch through the view snapshot is the same immediate path.
    pan_step(&session, 90.0);
    assert!(session.grid_refresh_pending());
    let armed = session.diagnostics();
    let mut switched = session.view_snapshot();
    switched.document = DocumentId(99);
    assert!(session.apply_view_snapshot(switched).unwrap());
    assert!(
        !session.grid_refresh_pending(),
        "a document switch clears the deferred refresh"
    );
    assert!(
        session.diagnostics().input_revision > armed.input_revision,
        "a document switch bumps the scene identity immediately"
    );
}
#[test]
pub(crate) fn settled_camera_refresh_publishes_the_final_viewport_bounds() {
    let session = session_with_published_base();
    session.set_grid_settle_timeout(NO_SETTLE);
    let before = session.current_prepared_scene().expect("published scene");

    for step in 1..=3 {
        pan_step(&session, 200.0 * step as f64);
    }
    let final_bounds = viewport_world_bounds(&session.view_snapshot());
    session.set_grid_settle_timeout(Duration::ZERO);

    let deadline = Instant::now() + Duration::from_secs(5);
    let refined = loop {
        session.poll_preparation().unwrap();
        let ready = session.current_prepared_scene().expect("ready scene");
        if ready.revision > before.revision {
            break ready;
        }
        assert!(
            Instant::now() < deadline,
            "the settled grid refinement timed out"
        );
        std::thread::yield_now();
    };

    assert_eq!(
        session.overlays().viewport_bounds,
        final_bounds,
        "the settle commit must use the FINAL viewport bounds, never an intermediate one"
    );
    assert_eq!(
        refined.base_revision, before.base_revision,
        "the settle must reuse the published base"
    );
    assert_ne!(
        refined.highlight.added, before.highlight.added,
        "the reference grid must reflect the settled viewport"
    );
    assert!(!session.grid_refresh_pending());
}
#[test]
pub(crate) fn settle_during_an_inflight_prepare_publishes_exactly_once_at_final_bounds() {
    let session = session_with_published_base();
    let base_before = session.diagnostics().ready_base_revision;
    let publications_before = session.diagnostics().scene_publication_revision;

    // Gesture 1: arm, then settle and start the preparation for token T1.
    session.set_grid_settle_timeout(NO_SETTLE);
    pan_step(&session, 120.0);
    session.set_grid_settle_timeout(Duration::ZERO);
    session.request_preparation().unwrap();

    // Gesture 2 lands *before polling*: re-arm and settle to token T2 while the T1
    // preparation is still in flight. The existing token check must drop the stale
    // completion, so only T2 is ever published.
    session.set_grid_settle_timeout(NO_SETTLE);
    pan_step(&session, 240.0);
    session.set_grid_settle_timeout(Duration::ZERO);
    let final_bounds = viewport_world_bounds(&session.view_snapshot());

    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        session.poll_preparation().unwrap();
        let diagnostics = session.diagnostics();
        if diagnostics.prepared_token == Some(diagnostics.requested_token) {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the overlapped settle never published the final input"
        );
        std::thread::yield_now();
    }

    let after = session.diagnostics();
    assert_eq!(
        after.scene_publication_revision,
        publications_before + 1,
        "an overlapped settle publishes exactly one scene (the final input)"
    );
    assert_eq!(
        session.overlays().viewport_bounds,
        final_bounds,
        "the single publication carries the final viewport bounds"
    );
    assert_eq!(
        after.ready_base_revision, base_before,
        "the base is reused across the overlapped settle"
    );
}
#[test]
pub(crate) fn grid_refresh_diagnostics_are_honest_and_never_fake_a_commit() {
    let session = session_with_published_base();
    assert!(!session.grid_refresh_pending());
    assert_eq!(session.grid_refresh_diagnostic(), "grid-refresh-idle");

    session.set_grid_settle_timeout(NO_SETTLE);
    let before = session.diagnostics();
    pan_step(&session, 45.0);

    assert!(session.grid_refresh_pending());
    assert_eq!(session.grid_refresh_diagnostic(), "grid-refresh-pending");
    // Honest: while the refresh is deferred, nothing claims the final grid is in.
    assert_eq!(
        session.diagnostics().requested_token,
        before.requested_token,
        "a pending refresh must not report a content advance"
    );
    assert_eq!(
        session.diagnostics().prepared_token,
        before.prepared_token,
        "a pending refresh must not report a publication"
    );

    settle_camera_refresh(&session);
    assert_eq!(session.grid_refresh_diagnostic(), "grid-refresh-idle");
    assert_eq!(
        session.diagnostics().requested_token,
        before.requested_token + 1,
        "the settle commit is the one that advances the content revision"
    );
}
#[test]
pub(crate) fn bounds_preserving_view_change_covers_a_pending_camera_refresh() {
    let session = session_with_published_base();
    session.set_grid_settle_timeout(NO_SETTLE);
    let before = session.diagnostics();

    pan_step(&session, 75.0);
    assert!(
        session.grid_refresh_pending(),
        "the pan arms the deferred refresh"
    );

    // A fit-on-resize: the canvas halves while the camera zooms in by 2x, so the
    // world extent is *identical* and `bounds_changed` is false, while
    // `canvas_size` differs so `camera_only` is false. The pending refresh covers
    // these very bounds and must not be dropped without a prepare.
    let mut view = session.view_snapshot();
    let scale = match view.camera.projection {
        cad_app::Projection::Orthographic { scale } => scale,
        _ => panic!("the 2D fixture must use an orthographic camera"),
    };
    view.camera.projection = cad_app::Projection::Orthographic { scale: scale * 2.0 };
    view.canvas_size = [view.canvas_size[0] * 0.5, view.canvas_size[1] * 0.5];
    assert!(session.apply_view_snapshot(view).unwrap());

    assert!(
        !session.grid_refresh_pending(),
        "the deferred bounds must be covered, never dropped"
    );
    assert_eq!(
        session.diagnostics().requested_token,
        before.requested_token + 1,
        "the pending refresh becomes exactly one content advance"
    );
    assert_eq!(
        session.diagnostics().input_revision,
        before.input_revision,
        "a bounds-preserving view change is still not an identity change"
    );
}
/// A publication whose base/overlay allocations are unchanged must still record
/// the input identity it was published for.
///
/// The flags-only fast path keeps the existing scene revision (no re-upload), but
/// it used to leave `prepared_identity` at the last **full** publication. When an
/// input identity advance produced a same-base prepare, the gate then compared
/// the stale identity with the live `input_revision` and reported `Preparing`
/// forever: the viewport stayed on the last presented frame while camera
/// gestures kept advancing `view_revision`. A 2D/3D switch happened to force a
/// full publish, which is exactly how the user recovered.
#[test]
pub(crate) fn a_same_base_flags_only_publication_records_the_current_input_identity() {
    let session = session_with_published_base();
    let before = session.diagnostics();
    assert_eq!(
        before.prepared_identity,
        Some(before.input_revision),
        "the fixture starts on a fully published identity"
    );
    let ready_before = session
        .current_prepared_scene()
        .expect("published scene")
        .clone();

    // Drive `publish_controller` directly with the *same* prepared controller
    // after an identity advance: the base/highlight allocations are unchanged,
    // so this is the flags-only publication branch. Building a real input that
    // reuses every allocation is timing-dependent (the preparation worker may
    // legitimately rebuild the base), while this pins the gate invariant itself.
    let mut state = session.0.borrow_mut();
    let controller = state.controller.clone();
    state.input_revision += 1;
    state.content_revision += 1;
    let token = state.content_revision;
    assert!(
        super::super::super::publish_controller(&mut state, controller, token),
        "the same-base publication must be accepted"
    );
    assert_eq!(
        state.prepared_identity,
        Some(state.input_revision),
        "the flags-only publication must stamp the live identity"
    );
    drop(state);

    let after = session.diagnostics();
    let ready_after = session
        .current_prepared_scene()
        .expect("a same-base publication is still the current scene");
    assert!(
        ready_before.base.same_as(&ready_after.base),
        "the scenario really reused the base allocation"
    );
    assert_ne!(
        after.gate,
        RenderGateReason::Preparing,
        "the gate must not wait forever on a stale prepared identity"
    );
}
