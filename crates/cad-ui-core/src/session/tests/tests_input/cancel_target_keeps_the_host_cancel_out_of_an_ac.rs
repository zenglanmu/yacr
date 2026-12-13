#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn cancel_target_keeps_the_host_cancel_out_of_an_active_capture() {
    // A capture owns the cancel: the host's import/open cancel must not also
    // fire, or an Esc inside a tool would abort an unrelated running import.
    assert_eq!(cancel_target(true), CancelTarget::Tool);
    // With no capture the selector keeps both meanings.
    assert_eq!(cancel_target(false), CancelTarget::ToolAndHost);
}
#[test]
pub(crate) fn plan_input_classifies_a_click_and_tags_it_with_the_current_revision() {
    let down = pointer_at(InputKind::PointerDown, 1, [10.0, 20.0], None);
    let (requests, press) = plan_input(None, &down, 7, ClickIntent::SelectReplace).unwrap();
    assert_eq!(requests.len(), 1);
    match &requests[0] {
        InteractionRequest::Pointer {
            phase: PointerPhase::Down,
            button: Some(PointerButton::Primary),
            position:
                PointInput::CanvasLocal {
                    logical_position,
                    metrics_revision,
                },
            ..
        } => {
            assert_eq!(*logical_position, [10.0, 20.0]);
            assert_eq!(*metrics_revision, 7);
        }
        other => panic!("unexpected request: {other:?}"),
    }
    let press = press.expect("a press is retained until its release");
    assert_eq!(press.button, PointerButton::Primary);
    assert!(!press.dragged);

    // A release with no movement is a click: the ordinary release (which
    // closes the host's gesture life) plus a replace-selection at the
    // release position tagged with the current metrics revision.
    let up = pointer_at(InputKind::PointerUp, 2, [10.75, 20.0], None);
    let (requests, next) = plan_input(Some(press), &up, 7, ClickIntent::SelectReplace).unwrap();
    assert!(next.is_none(), "a release ends the press");
    assert_eq!(requests.len(), 2, "release then select: {requests:?}");
    assert!(matches!(
        requests[0],
        InteractionRequest::Pointer {
            phase: PointerPhase::Up,
            ..
        }
    ));
    match &requests[1] {
        InteractionRequest::SelectAt {
            point:
                PointInput::CanvasLocal {
                    logical_position,
                    metrics_revision,
                },
            mode: SelectionMode::Replace,
        } => {
            assert_eq!(*logical_position, [10.75, 20.0]);
            assert_eq!(
                *metrics_revision, 7,
                "the click must carry the current revision, never a fabricated one"
            );
        }
        other => panic!("expected a SelectAt replace-selection: {other:?}"),
    }
}
#[test]
pub(crate) fn plan_input_shift_click_adds_to_the_selection() {
    // Shift+click is additive, the same meaning Shift+box drag already has: a
    // vendor-backed opaque entity and an ordinary entity must be selectable
    // together through the one shared click path.
    let press = primary_press([10.0, 20.0]);
    let mut up = pointer_at(InputKind::PointerUp, 2, [10.75, 20.0], None);
    up.shift = Some(true);
    let (requests, next) = plan_input(Some(press), &up, 7, ClickIntent::SelectReplace).unwrap();
    assert!(next.is_none(), "a release ends the press");
    assert_eq!(requests.len(), 2, "release then select: {requests:?}");
    assert!(matches!(
        requests[0],
        InteractionRequest::Pointer {
            phase: PointerPhase::Up,
            modifiers: Modifiers { shift: true, .. },
            ..
        }
    ));
    match &requests[1] {
        InteractionRequest::SelectAt {
            point: PointInput::CanvasLocal {
                logical_position, ..
            },
            mode: SelectionMode::Add,
        } => assert_eq!(*logical_position, [10.75, 20.0]),
        other => panic!("expected an additive SelectAt: {other:?}"),
    }

    // Only a **held** Shift is additive: absent and explicitly-false still
    // replace, so nothing about the plain click changed.
    for shift in [None, Some(false)] {
        let mut up = pointer_at(InputKind::PointerUp, 2, [10.0, 20.0], None);
        up.shift = shift;
        let (requests, _) = plan_input(
            Some(primary_press([10.0, 20.0])),
            &up,
            7,
            ClickIntent::SelectReplace,
        )
        .unwrap();
        match &requests[1] {
            InteractionRequest::SelectAt {
                mode: SelectionMode::Replace,
                ..
            } => {}
            other => panic!("shift {shift:?} must still replace: {other:?}"),
        }
    }
}
#[test]
pub(crate) fn plan_input_carries_the_shift_modifier_and_defaults_to_not_held() {
    // The wire's optional shift is decoded into the typed pointer request; a
    // plain click sends Replace and a Shift click sends Add (ADR 0014 B.4).
    let mut down = pointer_at(InputKind::PointerDown, 1, [1.0, 2.0], None);
    down.shift = Some(true);
    let (requests, _) = plan_input(None, &down, 0, ClickIntent::SelectReplace).unwrap();
    match &requests[0] {
        InteractionRequest::Pointer { modifiers, .. } => {
            assert!(modifiers.shift, "a held Shift reaches the pointer request");
            assert!(!modifiers.control && !modifiers.alt && !modifiers.meta);
        }
        other => panic!("unexpected request: {other:?}"),
    }

    // An absent or explicitly-false field never invents a held modifier.
    for shift in [None, Some(false)] {
        let mut plain = pointer_at(InputKind::PointerUp, 2, [1.0, 2.0], None);
        plain.shift = shift;
        let (requests, _) = plan_input(None, &plain, 0, ClickIntent::SelectReplace).unwrap();
        match &requests[0] {
            InteractionRequest::Pointer { modifiers, .. } => assert!(
                !modifiers.shift,
                "shift {shift:?} must not be treated as held"
            ),
            other => panic!("unexpected request: {other:?}"),
        }
    }

    // A wheel carries no shift this round: only pointer phases decode it.
    let mut wheel = probe(InputKind::Wheel);
    wheel.x = Some(1.0);
    wheel.y = Some(2.0);
    wheel.dy = Some(1.0);
    wheel.shift = Some(true);
    let (requests, _) = plan_input(None, &wheel, 0, ClickIntent::SelectReplace).unwrap();
    assert!(matches!(
        &requests[0],
        InteractionRequest::Scroll { modifiers, .. } if !modifiers.shift
    ));
}
#[test]
pub(crate) fn plan_input_keeps_a_drag_on_the_navigation_path() {
    let press = primary_press([10.0, 20.0]);
    // A move past the drag threshold marks the gesture as a drag.
    let moved = pointer_at(
        InputKind::PointerMove,
        2,
        [10.0 + DRAG_THRESHOLD_LOGICAL_PX, 20.0],
        None,
    );
    let (requests, press) = plan_input(Some(press), &moved, 7, ClickIntent::SelectReplace).unwrap();
    assert!(matches!(
        requests.as_slice(),
        [InteractionRequest::Pointer {
            phase: PointerPhase::Move,
            ..
        }]
    ));
    let press = press.expect("the press continues");
    assert!(press.dragged);

    // Releasing back at the press position is still a drag, not a click: a
    // round trip never fabricates a selection.
    let back = pointer_at(InputKind::PointerUp, 3, [10.0, 20.0], None);
    let (requests, next) = plan_input(Some(press), &back, 7, ClickIntent::SelectReplace).unwrap();
    assert!(next.is_none());
    assert_eq!(
        requests.len(),
        1,
        "a dragged release must not select: {requests:?}"
    );
    assert!(matches!(
        requests[0],
        InteractionRequest::Pointer {
            phase: PointerPhase::Up,
            ..
        }
    ));

    // A release whose total displacement exceeds the threshold is not a
    // click either, even when no move event reported the drag.
    let far = pointer_at(
        InputKind::PointerUp,
        4,
        [10.0 + DRAG_THRESHOLD_LOGICAL_PX, 20.0],
        None,
    );
    let (requests, _) = plan_input(
        Some(primary_press([10.0, 20.0])),
        &far,
        7,
        ClickIntent::SelectReplace,
    )
    .unwrap();
    assert_eq!(
        requests.len(),
        1,
        "an end-to-end jump is a drag: {requests:?}"
    );
}
#[test]
pub(crate) fn plan_input_carries_the_pressed_button_through_a_gesture() {
    // The middle button is the pan gesture: the press button owns the move
    // even when the move reports no button change (the DOM's convention).
    let down = pointer_at(InputKind::PointerDown, 1, [0.0, 0.0], Some(BUTTON_MIDDLE));
    let (requests, press) = plan_input(None, &down, 3, ClickIntent::SelectReplace).unwrap();
    assert!(matches!(
        requests[0],
        InteractionRequest::Pointer {
            button: Some(PointerButton::Middle),
            ..
        }
    ));
    let press = press.expect("the middle press is retained");
    assert_eq!(press.button, PointerButton::Middle);

    let moved = pointer_at(InputKind::PointerMove, 2, [30.0, 10.0], None);
    let (requests, press) = plan_input(Some(press), &moved, 3, ClickIntent::SelectReplace).unwrap();
    assert!(
        matches!(
            requests[0],
            InteractionRequest::Pointer {
                button: Some(PointerButton::Middle),
                ..
            }
        ),
        "the press button owns the gesture: {requests:?}"
    );
    assert!(press.expect("still pressed").dragged);

    // A middle release is never a click: no selection is invented from a
    // pan gesture.
    let up = pointer_at(InputKind::PointerUp, 3, [0.0, 0.0], Some(BUTTON_MIDDLE));
    let (requests, next) = plan_input(press, &up, 3, ClickIntent::SelectReplace).unwrap();
    assert_eq!(requests.len(), 1, "a middle click must not select");
    assert!(next.is_none());

    // The secondary button likewise never selects.
    let down = pointer_at(
        InputKind::PointerDown,
        4,
        [0.0, 0.0],
        Some(BUTTON_SECONDARY),
    );
    let (requests, press) = plan_input(None, &down, 3, ClickIntent::SelectReplace).unwrap();
    assert!(matches!(
        requests[0],
        InteractionRequest::Pointer {
            button: Some(PointerButton::Secondary),
            ..
        }
    ));
    let up = pointer_at(InputKind::PointerUp, 5, [0.0, 0.0], Some(BUTTON_SECONDARY));
    let (requests, _) = plan_input(press, &up, 3, ClickIntent::SelectReplace).unwrap();
    assert_eq!(requests.len(), 1, "a secondary release must not select");

    // A release that names a different button than the press does not select.
    let up = pointer_at(InputKind::PointerUp, 6, [0.0, 0.0], Some(BUTTON_SECONDARY));
    let (requests, _) = plan_input(
        Some(primary_press([0.0, 0.0])),
        &up,
        3,
        ClickIntent::SelectReplace,
    )
    .unwrap();
    assert_eq!(
        requests.len(),
        1,
        "a mismatched release button must not select: {requests:?}"
    );
}
#[test]
pub(crate) fn plan_input_refuses_an_undefined_button_instead_of_treating_it_as_primary() {
    assert_eq!(pointer_button(None), Ok(PointerButton::Primary));
    assert_eq!(
        pointer_button(Some(BUTTON_PRIMARY)),
        Ok(PointerButton::Primary)
    );
    assert_eq!(
        pointer_button(Some(BUTTON_MIDDLE)),
        Ok(PointerButton::Middle)
    );
    assert_eq!(
        pointer_button(Some(BUTTON_SECONDARY)),
        Ok(PointerButton::Secondary)
    );
    for undefined in [-1, 3, 4, 99] {
        let error = pointer_button(Some(undefined)).unwrap_err();
        assert!(
            error.contains(&undefined.to_string()),
            "the refusal names the value: {error}"
        );
        assert!(
            error.contains("unsupported pointer button"),
            "the refusal is stable: {error}"
        );
    }

    // Every pointer phase refuses it, and a refused press leaves no state.
    for kind in [
        InputKind::PointerDown,
        InputKind::PointerMove,
        InputKind::PointerUp,
    ] {
        let input = pointer_at(kind, 1, [1.0, 2.0], Some(-1));
        let error = plan_input(None, &input, 0, ClickIntent::SelectReplace).unwrap_err();
        assert!(error.contains("unsupported pointer button"), "{error}");
    }
    // The stateless mapping refuses it too (no silent primary fallback).
    assert!(interaction_request(
        &pointer_at(InputKind::PointerDown, 1, [1.0, 2.0], Some(9)),
        0
    )
    .is_err());
}
#[test]
pub(crate) fn plan_input_ends_the_press_on_cancel_and_keeps_it_across_a_wheel() {
    let cancel = pointer_at(InputKind::PointerCancel, 2, [1.0, 2.0], None);
    let (requests, next) = plan_input(
        Some(primary_press([0.0, 0.0])),
        &cancel,
        0,
        ClickIntent::SelectReplace,
    )
    .unwrap();
    assert!(next.is_none(), "a cancel ends the press");
    assert!(matches!(
        requests[0],
        InteractionRequest::Pointer {
            phase: PointerPhase::Cancel,
            button: None,
            ..
        }
    ));

    let blur = probe(InputKind::Blur);
    let (_, next) = plan_input(
        Some(primary_press([0.0, 0.0])),
        &blur,
        0,
        ClickIntent::SelectReplace,
    )
    .unwrap();
    assert!(next.is_none(), "a blur ends the press");

    let mut wheel = probe(InputKind::Wheel);
    wheel.x = Some(1.0);
    wheel.y = Some(2.0);
    wheel.dy = Some(-3.0);
    let press = primary_press([0.0, 0.0]);
    let (requests, next) = plan_input(Some(press), &wheel, 0, ClickIntent::SelectReplace).unwrap();
    assert!(matches!(
        requests[0],
        InteractionRequest::Scroll { delta_logical, .. } if delta_logical == [0.0, 3.0]
    ));
    assert_eq!(next, Some(press), "a wheel never disturbs the press");

    // Resize stays an explicit refusal (it goes through set_canvas_metrics).
    assert!(plan_input(
        None,
        &probe(InputKind::Resize),
        0,
        ClickIntent::SelectReplace
    )
    .is_err());
}
