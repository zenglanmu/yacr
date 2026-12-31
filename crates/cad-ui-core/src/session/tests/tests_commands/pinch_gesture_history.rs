//! Bracketed pinch gestures and view-history segments.
//!
//! The frontend sends `probe_input` kind `pinch` with an optional `phase`
//! (`begin`/`update`/`end`). One gesture is one `VIEWBACK`/`VIEWFORWARD` step
//! whatever mix of midpoint pan and zoom it carried; an empty or unchanged
//! gesture records nothing; a no-`phase` pinch keeps the legacy stateless rule
//! (no history step); an unknown phase is refused by name; and pointer drags
//! (pan/orbit) close their own run at `pointer_up`/`pointer_cancel` so two drags
//! are two steps with no intervening command.

use super::super::super::*;
use super::super::test_support::*;
use crate::protocol::{InputTracker, ProbeInput, PINCH_UNKNOWN_PHASE};

fn demo_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

/// The active viewport's retained `ZOOM PREVIOUS` snapshot count.
fn history_len(session: &CadSession) -> usize {
    let c = session.core.controller.borrow();
    c.application.workspace.viewports[&c.viewport_id].zoom_history_len()
}

/// One pinch wire sample at the canvas centre, with the optional phase token.
fn pinch(phase: Option<&str>, dx: f32, dy: f32, scale: f32) -> ProbeInput {
    let mut input = probe(InputKind::Pinch);
    input.x = Some(400.0);
    input.y = Some(300.0);
    input.dx = Some(dx);
    input.dy = Some(dy);
    input.scale = Some(scale);
    input.phase = phase.map(|token| token.to_string());
    input
}

#[test]
fn pinch_begin_update_end_records_one_step_per_gesture_and_viewback_viewforward_round_trip() {
    let session = demo_session();
    let base = history_len(&session);
    let start = viewport_camera(&session);

    // Gesture 1: a pan sample (begin), a pan+zoom sample (update), then end.
    session
        .handle_input(&pinch(Some("begin"), 20.0, 0.0, 1.0))
        .unwrap();
    let after_begin = viewport_camera(&session);
    assert_ne!(after_begin, start, "the begin sample really pans");
    assert_eq!(history_len(&session), base + 1, "begin opens one step");

    session
        .handle_input(&pinch(Some("update"), 10.0, 0.0, 1.25))
        .unwrap();
    let after_update = viewport_camera(&session);
    assert_ne!(
        after_update, after_begin,
        "the update sample pans and zooms"
    );
    assert_eq!(
        history_len(&session),
        base + 1,
        "update merges into the open step"
    );

    session
        .handle_input(&pinch(Some("end"), 0.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(
        viewport_camera(&session),
        after_update,
        "an end frame never moves the camera"
    );
    assert_eq!(history_len(&session), base + 1, "end records no history");

    // Gesture 2 starts a fresh segment with no intervening command.
    session
        .handle_input(&pinch(Some("begin"), 0.0, 10.0, 1.0))
        .unwrap();
    let after_second = viewport_camera(&session);
    assert_eq!(
        history_len(&session),
        base + 2,
        "a second begin opens a second segment"
    );
    session
        .handle_input(&pinch(Some("end"), 0.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(history_len(&session), base + 2);

    // VIEWBACK walks back gesture by gesture.
    session.command("VIEWBACK").expect("VIEWBACK is admitted");
    assert_eq!(
        viewport_camera(&session),
        after_update,
        "the first back restores the view before gesture 2"
    );
    session.command("VIEWBACK").expect("VIEWBACK is admitted");
    assert_eq!(
        viewport_camera(&session),
        start,
        "the second back restores the very start view"
    );

    // VIEWFORWARD is the exact reverse: gesture 1's end state, then gesture 2's.
    session
        .command("VIEWFORWARD")
        .expect("VIEWFORWARD is admitted");
    assert_eq!(viewport_camera(&session), after_update);
    session
        .command("VIEWFORWARD")
        .expect("VIEWFORWARD is admitted");
    assert_eq!(viewport_camera(&session), after_second);
}

#[test]
fn a_pure_zoom_pinch_records_one_step_and_viewback_restores_the_pre_gesture_view() {
    let session = demo_session();
    let base = history_len(&session);
    let start = viewport_camera(&session);

    session
        .handle_input(&pinch(Some("begin"), 0.0, 0.0, 1.25))
        .unwrap();
    let zoomed = viewport_camera(&session);
    assert_ne!(zoomed, start, "the begin sample really zooms");
    assert_eq!(
        history_len(&session),
        base + 1,
        "a pure zoom pinch records its pre-gesture view"
    );
    session
        .handle_input(&pinch(Some("update"), 0.0, 0.0, 1.1))
        .unwrap();
    assert_eq!(
        history_len(&session),
        base + 1,
        "later zoom samples merge into the same step"
    );
    session
        .handle_input(&pinch(Some("end"), 0.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(history_len(&session), base + 1);

    session.command("VIEWBACK").expect("VIEWBACK is admitted");
    assert_eq!(
        viewport_camera(&session),
        start,
        "VIEWBACK restores the view the pinch started from"
    );
}

#[test]
fn an_empty_or_unchanged_pinch_gesture_records_nothing() {
    let session = demo_session();
    let base = history_len(&session);
    let before = viewport_camera(&session);

    session
        .handle_input(&pinch(Some("begin"), 0.0, 0.0, 1.0))
        .unwrap();
    session
        .handle_input(&pinch(Some("update"), 0.0, 0.0, 1.0))
        .unwrap();
    session
        .handle_input(&pinch(Some("end"), 0.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(history_len(&session), base, "no camera change, no step");
    assert_eq!(viewport_camera(&session), before);

    // An end without an open gesture is an idempotent no-op.
    session
        .handle_input(&pinch(Some("end"), 0.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(history_len(&session), base);
    assert_eq!(viewport_camera(&session), before);
}

#[test]
fn a_pinch_without_phase_keeps_the_legacy_stateless_no_history_rule() {
    let session = demo_session();
    let base = history_len(&session);
    let before = viewport_camera(&session);

    session.handle_input(&pinch(None, 20.0, 0.0, 1.0)).unwrap();
    session.handle_input(&pinch(None, 10.0, 0.0, 1.25)).unwrap();
    assert_ne!(
        viewport_camera(&session),
        before,
        "the legacy pinch still pans and zooms"
    );
    assert_eq!(
        history_len(&session),
        base,
        "an unbracketed pinch records no ZOOM PREVIOUS step"
    );

    // A following bracketed pinch is its own one-step segment.
    session
        .handle_input(&pinch(Some("begin"), 5.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(
        history_len(&session),
        base + 1,
        "the bracketed gesture starts cleanly after a legacy pinch"
    );
    session
        .handle_input(&pinch(Some("end"), 0.0, 0.0, 1.0))
        .unwrap();
}

#[test]
fn an_update_without_a_begin_still_opens_one_segment() {
    let session = demo_session();
    let base = history_len(&session);

    // A lost `begin` must not silently stop recording: the first update opens the
    // gesture, and its continuation merges.
    session
        .handle_input(&pinch(Some("update"), 20.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(history_len(&session), base + 1);
    session
        .handle_input(&pinch(Some("update"), 10.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(history_len(&session), base + 1);
    session
        .handle_input(&pinch(Some("end"), 0.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(history_len(&session), base + 1);
}

#[test]
fn an_unknown_pinch_phase_is_refused_by_name_and_changes_nothing() {
    let session = demo_session();
    let base = history_len(&session);
    let before = viewport_camera(&session);

    let error = session
        .handle_input(&pinch(Some("bogus"), 20.0, 0.0, 1.0))
        .unwrap_err();
    assert_eq!(error, PINCH_UNKNOWN_PHASE);
    assert_eq!(
        error,
        "pinch.unknown_phase: pinch phase must be begin, update or end"
    );
    assert_eq!(history_len(&session), base);
    assert_eq!(viewport_camera(&session), before);

    // The probe tracker refuses the same token by name before the session.
    let mut tracker = InputTracker::new();
    let ack = tracker.apply(&pinch(Some("bogus"), 20.0, 0.0, 1.0));
    assert!(!ack.accepted);
    assert_eq!(ack.reason.as_deref(), Some(PINCH_UNKNOWN_PHASE));
}

#[test]
fn a_cancel_ends_the_open_pinch_segment_and_keeps_its_history() {
    let session = demo_session();
    let base = history_len(&session);
    let start = viewport_camera(&session);

    session
        .handle_input(&pinch(Some("begin"), 20.0, 0.0, 1.0))
        .unwrap();
    let after = viewport_camera(&session);
    assert_eq!(history_len(&session), base + 1);

    // A blur/cancel frame (what pointercancel and lost pointer capture send)
    // ends the run: the effective view and the recorded segment both survive.
    session.handle_input(&probe(InputKind::Blur)).unwrap();
    assert_eq!(
        viewport_camera(&session),
        after,
        "cancel keeps the view that is already in effect"
    );
    assert_eq!(
        history_len(&session),
        base + 1,
        "cancel never drops the recorded history"
    );

    // The next bracketed gesture is a fresh segment, not a merge.
    session
        .handle_input(&pinch(Some("begin"), 10.0, 0.0, 1.0))
        .unwrap();
    assert_eq!(
        history_len(&session),
        base + 2,
        "a post-cancel gesture does not merge into the cancelled one"
    );
    session
        .handle_input(&pinch(Some("end"), 0.0, 0.0, 1.0))
        .unwrap();

    session.command("VIEWBACK").expect("VIEWBACK is admitted");
    assert_eq!(viewport_camera(&session), after);
    session.command("VIEWBACK").expect("VIEWBACK is admitted");
    assert_eq!(viewport_camera(&session), start);
}

#[test]
fn pointer_pan_drags_close_at_pointer_up_and_two_drags_are_two_steps() {
    let session = demo_session();
    let base = history_len(&session);
    let start = viewport_camera(&session);
    let drag = |sequence: u64, dx: f64| {
        session
            .handle_input(&pointer_at(
                InputKind::PointerDown,
                sequence,
                [100.0, 100.0],
                Some(BUTTON_MIDDLE),
            ))
            .unwrap();
        session
            .handle_input(&pointer_at(
                InputKind::PointerMove,
                sequence + 1,
                [100.0 + dx, 100.0],
                None,
            ))
            .unwrap();
        session
            .handle_input(&pointer_at(
                InputKind::PointerUp,
                sequence + 2,
                [100.0 + dx, 100.0],
                Some(BUTTON_MIDDLE),
            ))
            .unwrap();
    };

    drag(1, 40.0);
    let after_first = viewport_camera(&session);
    assert_ne!(after_first, start, "the middle drag pans");
    assert_eq!(
        history_len(&session),
        base + 1,
        "one drag records one pre-drag view"
    );

    drag(4, 40.0);
    let after_second = viewport_camera(&session);
    assert_ne!(after_second, after_first);
    assert_eq!(
        history_len(&session),
        base + 2,
        "pointer up closed the first run: the second drag is its own step"
    );

    session.command("VIEWBACK").expect("VIEWBACK is admitted");
    assert_eq!(viewport_camera(&session), after_first);
    session.command("VIEWBACK").expect("VIEWBACK is admitted");
    assert_eq!(viewport_camera(&session), start);
}

#[test]
fn pointer_orbit_drags_close_at_pointer_up_and_viewback_walks_them() {
    let session = demo_session();
    session
        .command("SWITCH2D3D")
        .expect("SWITCH2D3D is admitted");
    let base = history_len(&session);
    let start = viewport_camera(&session);
    let drag = |sequence: u64, from: [f64; 2], to: [f64; 2]| {
        session
            .handle_input(&pointer_at(
                InputKind::PointerDown,
                sequence,
                from,
                Some(BUTTON_PRIMARY),
            ))
            .unwrap();
        session
            .handle_input(&pointer_at(InputKind::PointerMove, sequence + 1, to, None))
            .unwrap();
        session
            .handle_input(&pointer_at(
                InputKind::PointerUp,
                sequence + 2,
                to,
                Some(BUTTON_PRIMARY),
            ))
            .unwrap();
    };

    drag(1, [300.0, 300.0], [340.0, 320.0]);
    let after_first = viewport_camera(&session);
    assert_ne!(after_first, start, "the 3D primary drag orbits");
    assert_eq!(
        history_len(&session),
        base + 1,
        "one orbit drag is one step"
    );

    drag(4, [300.0, 300.0], [340.0, 320.0]);
    assert_eq!(
        history_len(&session),
        base + 2,
        "pointer up closed the first orbit run"
    );

    session.command("VIEWBACK").expect("VIEWBACK is admitted");
    assert_eq!(viewport_camera(&session), after_first);
    session.command("VIEWBACK").expect("VIEWBACK is admitted");
    assert_eq!(viewport_camera(&session), start);
}
