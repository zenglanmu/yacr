#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn camera_gesture_defers_the_grid_refresh_and_commits_once_on_settle() {
    let session = session_with_published_base();
    session.set_grid_settle_timeout(NO_SETTLE);
    let before = session.diagnostics();
    let scene_before = session.current_prepared_scene().expect("published scene");
    let suffix_before = session.overlay_suffix_commits();
    let view_before = session.view_revision();

    // A pan + zoom gesture: several camera-only steps, all deferred.
    for step in 1..=4 {
        pan_step(&session, 60.0 * step as f64);
        assert!(
            session.grid_refresh_pending(),
            "pan step {step} arms the deferred refresh"
        );
        zoom_step(&session, 1.0 / 1.1);
    }

    assert!(
        session.diagnostics().requested_token == before.requested_token,
        "0 in-gesture content advances"
    );
    assert_eq!(
        session.diagnostics().input_revision,
        before.input_revision,
        "camera-only navigation must not bump the scene identity"
    );
    assert_eq!(
        session.overlay_suffix_commits(),
        suffix_before,
        "no overlay-suffix churn during the deferred gesture"
    );
    assert!(
        session.view_revision() > view_before,
        "every camera step still advances the view"
    );
    assert!(
        session.preparation_current(),
        "the published scene keeps its grid extent while deferred"
    );
    assert_eq!(
        session.current_prepared_scene().expect("ready").revision,
        scene_before.revision,
        "nothing is republished during the gesture"
    );

    settle_camera_refresh(&session);
    assert_eq!(
        session.diagnostics().requested_token,
        before.requested_token + 1,
        "settling advances the content revision exactly once"
    );
    assert_eq!(
        session.diagnostics().input_revision,
        before.input_revision,
        "still camera-only: the identity never moved"
    );
}
#[test]
pub(crate) fn single_camera_change_still_commits_within_the_settle_timeout() {
    let session = session_with_published_base();
    let timeout = Duration::from_millis(20);
    session.set_grid_settle_timeout(timeout);
    assert_eq!(
        session.grid_settle_timeout(),
        timeout,
        "the settle timeout is the one that was set"
    );
    let before = session.diagnostics();

    pan_step(&session, 25.0);
    assert!(session.grid_refresh_pending());

    let deadline = Instant::now() + Duration::from_secs(5);
    while session.grid_refresh_pending() {
        assert!(
            Instant::now() < deadline,
            "a single camera change must commit once the timeout elapses"
        );
        session.poll_preparation().unwrap();
        std::thread::yield_now();
    }
    assert_eq!(
        session.diagnostics().requested_token,
        before.requested_token + 1,
        "a single camera change commits exactly once"
    );
    assert!(!session.grid_refresh_pending());
}
#[test]
pub(crate) fn zero_settle_timeout_is_the_kill_switch_for_the_immediate_path() {
    let session = session_with_published_base();
    session.set_grid_settle_timeout(Duration::ZERO);
    let before = session.diagnostics();

    pan_step(&session, 30.0);
    assert!(
        !session.grid_refresh_pending(),
        "the zero timeout disables deferral entirely"
    );
    assert_eq!(
        session.diagnostics().requested_token,
        before.requested_token + 1,
        "the kill-switch keeps today's immediate content advance"
    );
}
/// A wheel zoom changes the camera-derived `view_scale` as well as the bounds.
/// The host sends both through `set_overlays` in the same `sync_render`; that
/// derived field must not preempt the settle the camera snapshot just armed.
#[test]
pub(crate) fn zoom_view_scale_overlay_update_keeps_the_deferred_camera_refresh_pending() {
    let session = session_with_published_base();
    session.set_grid_settle_timeout(NO_SETTLE);
    let before = session.diagnostics();

    zoom_step(&session, 1.3);
    assert!(session.grid_refresh_pending(), "the zoom arms the settle");

    let mut overlays = session.overlays();
    overlays.view_scale = Some(overlays.view_scale.unwrap_or(1.0) * 1.3);
    assert!(session.set_overlays(overlays), "the overlay update applies");
    assert!(
        session.grid_refresh_pending(),
        "a zoom's view_scale update must keep the deferred refresh pending"
    );
    assert_eq!(
        session.diagnostics().requested_token,
        before.requested_token,
        "the deferred zoom must not schedule a worker preparation"
    );
}
/// Without an armed camera settle, a standalone bounds-only overlay change still
/// takes today's immediate content path (the deferral must not swallow it).
#[test]
pub(crate) fn standalone_bounds_only_overlay_change_keeps_the_immediate_path() {
    let session = session_with_published_base();
    let before = session.diagnostics();
    assert!(!session.grid_refresh_pending());

    let mut overlays = session.overlays();
    overlays.view_scale = Some(overlays.view_scale.unwrap_or(1.0) * 1.3);
    assert!(session.set_overlays(overlays), "the overlay update applies");
    assert_eq!(
        session.diagnostics().requested_token,
        before.requested_token + 1,
        "no armed camera settle => the immediate content advance"
    );
}
#[test]
pub(crate) fn resize_takes_the_immediate_path_and_clears_the_pending_refresh() {
    let session = session_with_published_base();
    session.set_grid_settle_timeout(NO_SETTLE);
    pan_step(&session, 100.0);
    assert!(session.grid_refresh_pending());
    let armed = session.diagnostics();

    let mut resized = session.view_snapshot();
    resized.canvas_size = [resized.canvas_size[0] * 0.5, resized.canvas_size[1] * 0.5];
    session.apply_view_snapshot(resized).unwrap();

    assert!(
        !session.grid_refresh_pending(),
        "a resize must clear the deferred refresh, never swallow it"
    );
    assert_eq!(
        session.diagnostics().requested_token,
        armed.requested_token + 1,
        "a resize advances the content revision immediately"
    );
    assert_eq!(
        session.diagnostics().input_revision,
        armed.input_revision,
        "a resize does not invalidate the published base identity"
    );
    assert_eq!(
        session.diagnostics().ready_base_revision,
        armed.ready_base_revision,
        "the published base is untouched by a resize"
    );
}
/// The navigation pause is armed by a camera-only step, survives the host's
/// same-sync `view_scale` overlay update, and schedules no preparation itself.
#[test]
pub(crate) fn navigation_pause_survives_the_zoom_view_scale_update() {
    let session = session_with_published_base();
    session.set_navigation_settle_timeout(NO_SETTLE);
    let before = session.diagnostics();
    assert!(!session.navigation_pause_pending());

    zoom_step(&session, 1.3);
    assert!(session.navigation_pause_pending(), "a zoom arms the pause");

    let mut overlays = session.overlays();
    overlays.view_scale = Some(overlays.view_scale.unwrap_or(1.0) * 1.3);
    assert!(session.set_overlays(overlays));
    assert!(
        session.navigation_pause_pending(),
        "the derived view_scale update must not clear the pause"
    );
    assert_eq!(
        session.diagnostics().requested_token,
        before.requested_token,
        "the pause itself schedules no preparation"
    );
}
/// A quiet camera resumes the paused walk after the navigation timeout; zero is
/// the kill-switch.
#[test]
pub(crate) fn navigation_pause_settles_after_the_timeout_and_zero_disables_it() {
    let session = session_with_published_base();
    let timeout = Duration::from_millis(20);
    session.set_navigation_settle_timeout(timeout);
    assert_eq!(session.navigation_settle_timeout(), timeout);
    pan_step(&session, 25.0);
    assert!(session.navigation_pause_pending());

    let deadline = Instant::now() + Duration::from_secs(5);
    while session.navigation_pause_pending() {
        assert!(
            Instant::now() < deadline,
            "a quiet camera must resume the paused progressive walk"
        );
        session.poll_preparation().unwrap();
        std::thread::yield_now();
    }
    assert!(!session.navigation_pause_pending());

    session.set_navigation_settle_timeout(Duration::ZERO);
    pan_step(&session, 25.0);
    assert!(
        !session.navigation_pause_pending(),
        "the zero timeout is the immediate-continuation kill-switch"
    );
}
#[test]
pub(crate) fn non_camera_inputs_clear_the_navigation_pause_immediately() {
    let session = session_with_published_base();
    session.set_navigation_settle_timeout(NO_SETTLE);
    pan_step(&session, 10.0);
    assert!(session.navigation_pause_pending());

    let mut resized = session.view_snapshot();
    resized.canvas_size = [resized.canvas_size[0] * 0.5, resized.canvas_size[1] * 0.5];
    session.apply_view_snapshot(resized).unwrap();
    assert!(
        !session.navigation_pause_pending(),
        "a resize must clear the paused walk, never freeze it"
    );
}
/// A whole-entity ref used for flags-only assertions (works on wasm too, unlike
/// the GPU-only `model_entity`).
pub(crate) fn flags_ref(id: u128) -> SelectionRef {
    SelectionRef {
        document: DocumentId(0),
        entity: EntityId(id),
        instance: InstancePath::default(),
        sub_element: None,
    }
}
#[test]
pub(crate) fn flags_only_selection_hover_and_hidden_never_defer_or_invalidate() {
    let session = session_with_published_base();
    session.set_grid_settle_timeout(NO_SETTLE);
    pan_step(&session, 80.0);
    assert!(session.grid_refresh_pending());
    let armed = session.diagnostics();
    let scene_before = session.current_prepared_scene().expect("published scene");
    let suffix_before = session.overlay_suffix_commits();
    assert!(
        session.preparation_current(),
        "an armed camera settle keeps the published scene current"
    );

    // Whole-entity selection is the flags path: it changes no overlay batch, so
    // it must not advance the scene identity or the preparation token, must not
    // drop the pending camera settle, and must not touch the published scene.
    assert!(session.set_selection(SelectionSet::from_refs([flags_ref(1)])));
    let after_selection = session.diagnostics();
    assert_eq!(
        after_selection.input_revision, armed.input_revision,
        "a flags-only selection must not bump the scene identity"
    );
    assert_eq!(
        after_selection.requested_token, armed.requested_token,
        "a flags-only selection must not schedule a worker preparation"
    );
    assert_eq!(
        after_selection.view_revision, armed.view_revision,
        "a flags-only selection does not touch the view"
    );
    assert!(
        session.grid_refresh_pending(),
        "a flags-only selection must not drop a pending camera settle"
    );
    assert_eq!(
        session.current_prepared_scene().expect("scene").revision,
        scene_before.revision,
        "a flags-only selection must not republish the scene"
    );
    assert!(
        Arc::ptr_eq(
            &scene_before.highlight,
            &session.current_prepared_scene().expect("scene").highlight
        ),
        "a flags-only selection must reuse the published overlay geometry, not rebuild it"
    );
    assert_eq!(
        session.overlay_suffix_commits(),
        suffix_before,
        "a flags-only selection must not truncate the overlay suffix"
    );

    // Hover and hidden are the same flags-only path.
    let mut hovered = session.overlays();
    hovered.hovered = SelectionSet::from_refs([flags_ref(2)]);
    assert!(session.set_overlays(hovered));
    assert_eq!(session.diagnostics().input_revision, armed.input_revision);
    assert_eq!(session.diagnostics().requested_token, armed.requested_token);
    assert!(session.grid_refresh_pending());
    let mut hidden = session.overlays();
    hidden.hidden = SelectionSet::from_refs([flags_ref(3)]);
    assert!(session.set_overlays(hidden));
    assert_eq!(session.diagnostics().input_revision, armed.input_revision);
    assert_eq!(session.diagnostics().requested_token, armed.requested_token);
    assert!(session.grid_refresh_pending());

    // A visible reference-grid toggle is a real overlay-batch change: today's
    // immediate path, which clears the deferred refresh.
    let mut grid = session.overlays();
    grid.visibility.grid = !grid.visibility.grid;
    assert!(session.set_overlays(grid));
    assert!(
        !session.grid_refresh_pending(),
        "a visibility change clears the deferred refresh"
    );
    assert_eq!(
        session.diagnostics().input_revision,
        armed.input_revision + 1,
        "a visibility change bumps the scene identity immediately"
    );
    assert_eq!(
        session.diagnostics().requested_token,
        armed.requested_token + 1,
        "a visibility change schedules a preparation immediately"
    );
}
