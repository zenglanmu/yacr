#![allow(unused_imports, unused_macros)]
use super::*;
use cad_app::interaction::{PinchPhase, PointerPhase};

/// One bracketed (or legacy, `None`) pinch request anchored at the canvas centre.
fn pinch_request_with_phase(
    core: &HostCore,
    phase: Option<PinchPhase>,
    delta: [f64; 2],
    scale: f64,
) -> InteractionRequest {
    InteractionRequest::Pinch {
        position: PointInput::CanvasLocal {
            logical_position: [200.0, 150.0],
            metrics_revision: core.request_context().metrics_revision.unwrap(),
        },
        delta_logical: delta,
        scale,
        phase,
    }
}

fn dispatch_pinch(
    core: &HostCore,
    phase: Option<PinchPhase>,
    delta: [f64; 2],
    scale: f64,
) -> RequestResult {
    EngineClient::dispatch(
        core,
        EngineRequest::Interaction(pinch_request_with_phase(core, phase, delta, scale)),
    )
    .unwrap()
}

fn dispatch_scroll(core: &HostCore, delta: [f64; 2]) {
    EngineClient::dispatch(
        core,
        EngineRequest::Interaction(InteractionRequest::Scroll {
            delta_logical: delta,
            position: PointInput::CanvasLocal {
                logical_position: [200.0, 150.0],
                metrics_revision: core.request_context().metrics_revision.unwrap(),
            },
            modifiers: cad_app::interaction::Modifiers::default(),
        }),
    )
    .unwrap();
}

fn zoom_steps(core: &HostCore) -> usize {
    let c = core.controller.borrow();
    c.application.workspace.viewports[&c.viewport_id].zoom_history_len()
}

fn camera(core: &HostCore) -> cad_app::Camera {
    let c = core.controller.borrow();
    c.application.workspace.viewports[&c.viewport_id].camera
}

fn view_back(core: &HostCore) {
    core.command(CommandId::ViewBack, CommandPayload::None)
        .expect("VIEWBACK is never an error");
}

/// A middle-button mouse drag: one pan gesture through the real pointer path.
fn middle_drag(core: &HostCore, from: [f64; 2], to: [f64; 2]) {
    let revision = core.request_context().metrics_revision.unwrap();
    let pointer = |phase, position| InteractionRequest::Pointer {
        id: PointerId(1),
        kind: cad_app::interaction::PointerKind::Mouse,
        phase,
        button: Some(PointerButton::Middle),
        position: PointInput::CanvasLocal {
            logical_position: position,
            metrics_revision: revision,
        },
        modifiers: cad_app::interaction::Modifiers::default(),
    };
    dispatch_pointer(core, pointer(PointerPhase::Down, from));
    dispatch_pointer(core, pointer(PointerPhase::Move, to));
    dispatch_pointer(core, pointer(PointerPhase::Up, to));
}

#[test]
pub(crate) fn a_bracketed_pinch_records_one_history_step_and_end_closes_it() {
    let core = core();
    let base = zoom_steps(&core);
    let start = camera(&core);

    let outcome = dispatch_pinch(&core, Some(PinchPhase::Begin), [20.0, 0.0], 1.0);
    assert!(matches!(
        outcome,
        RequestResult::Interaction(InteractionOutcome::PinchObserved)
    ));
    let after_begin = camera(&core);
    assert_ne!(after_begin, start, "the begin sample pans");
    assert_eq!(zoom_steps(&core), base + 1, "begin opened one step");

    dispatch_pinch(&core, Some(PinchPhase::Update), [10.0, 0.0], 1.25);
    let after_update = camera(&core);
    assert_ne!(
        after_update, after_begin,
        "the update sample pans and zooms"
    );
    assert_eq!(
        zoom_steps(&core),
        base + 1,
        "update merged into the same step"
    );

    // An end frame never touches the camera even with nonzero delta/scale.
    dispatch_pinch(&core, Some(PinchPhase::End), [999.0, 999.0], 4.0);
    assert_eq!(camera(&core), after_update, "an end frame never moves");
    assert_eq!(zoom_steps(&core), base + 1, "end records no history");

    // Two consecutive bracketed gestures are two steps with no command between.
    dispatch_pinch(&core, Some(PinchPhase::Begin), [0.0, 10.0], 1.0);
    assert_eq!(zoom_steps(&core), base + 2);
    dispatch_pinch(&core, Some(PinchPhase::End), [0.0, 0.0], 1.0);
    assert_eq!(zoom_steps(&core), base + 2);

    // VIEWBACK restores the pre-gesture-2 view, then the start view.
    view_back(&core);
    assert_eq!(camera(&core), after_update);
    view_back(&core);
    assert_eq!(camera(&core), start);
}

#[test]
pub(crate) fn a_legacy_pinch_without_phase_and_an_empty_gesture_record_nothing() {
    let core = core();
    let base = zoom_steps(&core);
    let start = camera(&core);

    // No `phase`: the old stateless pinch still navigates and records nothing.
    dispatch_pinch(&core, None, [20.0, 0.0], 1.0);
    dispatch_pinch(&core, None, [10.0, 0.0], 1.25);
    let after_legacy = camera(&core);
    assert_ne!(after_legacy, start, "the legacy pinch pans and zooms");
    assert_eq!(
        zoom_steps(&core),
        base,
        "an unbracketed pinch keeps the legacy no-history rule"
    );

    // A bracketed gesture with no camera change records nothing either.
    dispatch_pinch(&core, Some(PinchPhase::Begin), [0.0, 0.0], 1.0);
    dispatch_pinch(&core, Some(PinchPhase::Update), [0.0, 0.0], 1.0);
    dispatch_pinch(&core, Some(PinchPhase::End), [0.0, 0.0], 1.0);
    assert_eq!(zoom_steps(&core), base);
    assert_eq!(camera(&core), after_legacy);

    // An end without an open run is an idempotent no-op.
    dispatch_pinch(&core, Some(PinchPhase::End), [0.0, 0.0], 1.0);
    assert_eq!(zoom_steps(&core), base);
    assert_eq!(camera(&core), after_legacy);
}

#[test]
pub(crate) fn a_pure_zoom_pinch_records_its_pre_gesture_view_and_cancel_keeps_it() {
    let core = core();
    let base = zoom_steps(&core);
    let start = camera(&core);

    // Pure zoom (no midpoint pan): the first change is the zoom half, and it
    // still records the gesture's pre-gesture view once.
    dispatch_pinch(&core, Some(PinchPhase::Begin), [0.0, 0.0], 1.25);
    let after_update = camera(&core);
    assert_ne!(after_update, start, "the pure zoom really zooms");
    assert_eq!(
        zoom_steps(&core),
        base + 1,
        "a pure zoom pinch records one step"
    );
    dispatch_pinch(&core, Some(PinchPhase::Update), [0.0, 0.0], 1.1);
    assert_eq!(zoom_steps(&core), base + 1, "later zoom samples merge");

    // A pointer cancel (blur / lost pointer capture path) ends the run without
    // dropping the segment or rolling the camera back.
    dispatch_pointer(
        &core,
        touch_primary(&core, 1, PointerPhase::Cancel, [200.0, 150.0]),
    );
    assert_eq!(
        zoom_steps(&core),
        base + 1,
        "cancel keeps the recorded history"
    );
    assert_eq!(
        camera(&core),
        after_update,
        "cancel keeps the effective view"
    );

    // The next begin is a fresh segment.
    dispatch_pinch(&core, Some(PinchPhase::Begin), [5.0, 0.0], 1.0);
    assert_eq!(
        zoom_steps(&core),
        base + 2,
        "post-cancel begin opens a fresh step"
    );
    dispatch_pinch(&core, Some(PinchPhase::End), [0.0, 0.0], 1.0);

    view_back(&core);
    assert_eq!(camera(&core), after_update);
    view_back(&core);
    assert_eq!(camera(&core), start);
}

#[test]
pub(crate) fn two_middle_drags_are_two_steps_after_pointer_up_closes_the_run() {
    let core = core();
    let base = zoom_steps(&core);
    let start = camera(&core);

    middle_drag(&core, [300.0, 300.0], [360.0, 330.0]);
    let after_first = camera(&core);
    assert_ne!(after_first, start, "the middle drag pans");
    assert_eq!(
        zoom_steps(&core),
        base + 1,
        "one drag records one pre-drag view"
    );

    middle_drag(&core, [300.0, 300.0], [360.0, 330.0]);
    assert_eq!(
        zoom_steps(&core),
        base + 2,
        "pointer up closed the first run: the second drag is its own step"
    );

    view_back(&core);
    assert_eq!(camera(&core), after_first);
    view_back(&core);
    assert_eq!(camera(&core), start);
}

#[test]
pub(crate) fn a_wheel_notch_closes_a_dangling_pinch_bracket_and_still_records_nothing() {
    let core = core();
    let base = zoom_steps(&core);
    let start = camera(&core);

    dispatch_pinch(&core, Some(PinchPhase::Begin), [20.0, 0.0], 1.0);
    let after_pinch = camera(&core);
    assert_eq!(zoom_steps(&core), base + 1);

    // A wheel notch is its own continuous zoom: it closes the dangling bracket
    // instead of merging into the pinch segment, and records no step itself.
    dispatch_scroll(&core, [0.0, 120.0]);
    let after_wheel = camera(&core);
    assert_ne!(after_wheel, after_pinch, "the wheel really zooms");
    assert_eq!(
        zoom_steps(&core),
        base + 1,
        "a wheel notch records no history"
    );
    // The dangling end is now a no-op, and the next bracket is a fresh segment.
    dispatch_pinch(&core, Some(PinchPhase::End), [0.0, 0.0], 1.0);
    assert_eq!(zoom_steps(&core), base + 1);
    dispatch_pinch(&core, Some(PinchPhase::Begin), [5.0, 0.0], 1.0);
    assert_eq!(
        zoom_steps(&core),
        base + 2,
        "the next gesture starts a fresh step"
    );
    dispatch_pinch(&core, Some(PinchPhase::End), [0.0, 0.0], 1.0);

    view_back(&core);
    assert_eq!(camera(&core), after_wheel);
    view_back(&core);
    assert_eq!(camera(&core), start);
}
