#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn a_caller_that_omits_device_still_decodes_and_means_mouse() {
    // A pre-existing JS caller sends no `device` member at all; the wire
    // decodes and the session maps the absent field to `mouse`.
    let omitted = decode(vec![
        ("sequence", Wire::U64(1)),
        ("kind", Wire::Text("pointer_down")),
        ("x", Wire::I32(24)),
        ("y", Wire::I32(12)),
    ])
    .expect("an input without `device` decodes");
    assert_eq!(
        omitted.device, None,
        "an absent device stays absent on the wire; `mouse` is the session default"
    );

    // An explicit `null` behaves like the absent member.
    let null = decode(vec![
        ("sequence", Wire::U64(2)),
        ("kind", Wire::Text("pointer_up")),
        ("device", Wire::Null),
    ])
    .expect("a null device decodes");
    assert_eq!(null.device, None);
}
#[test]
pub(crate) fn device_round_trips_the_three_wire_spellings_and_refuses_anything_else() {
    for (wire, expected) in [
        ("mouse", ProbeDevice::Mouse),
        ("touch", ProbeDevice::Touch),
        ("pen", ProbeDevice::Pen),
    ] {
        let input = decode(vec![
            ("sequence", Wire::U64(1)),
            ("kind", Wire::Text("pointer_down")),
            ("device", Wire::Text(wire)),
        ])
        .unwrap_or_else(|error| panic!("device {wire} must decode: {error}"));
        assert_eq!(input.device, Some(expected));
        assert_eq!(expected.as_str(), wire, "as_str is the wire spelling");
    }

    // An unknown device string is refused by the decoder — never silently
    // mapped to `mouse` (that would hide a frontend bug).
    for wire in ["trackpad", "stylus", "", "Mouse"] {
        assert!(
            decode(vec![
                ("sequence", Wire::U64(1)),
                ("kind", Wire::Text("pointer_down")),
                ("device", Wire::Text(wire)),
            ])
            .is_err(),
            "the unknown device {wire:?} must be refused"
        );
    }
}

// --- the continuous `pinch` event ----------------------------------------
#[test]
pub(crate) fn pinch_round_trips_with_midpoint_delta_and_scale() {
    let input = decode(vec![
        ("sequence", Wire::U64(1)),
        ("kind", Wire::Text("pinch")),
        ("x", Wire::I32(100)),
        ("y", Wire::I32(50)),
        ("dx", Wire::I32(-3)),
        ("dy", Wire::I32(4)),
        ("scale", Wire::F64(1.25)),
    ])
    .expect("pinch decodes");
    assert_eq!(input.kind, InputKind::Pinch);
    assert_eq!(input.kind.as_str(), "pinch");
    assert_eq!(input.x, Some(100.0));
    assert_eq!(input.y, Some(50.0));
    assert_eq!(input.dx, Some(-3.0));
    assert_eq!(input.dy, Some(4.0));
    assert_eq!(input.scale, Some(1.25));
    assert!(
        !input.kind.is_terminal(),
        "pinch is continuous: the session ends it with `pointer_cancel`"
    );
}
#[test]
pub(crate) fn pinch_scale_must_be_finite_and_strictly_positive() {
    for bad in [0.0f32, -1.0, f32::NEG_INFINITY, f32::NAN] {
        let mut pinch = input(1, InputKind::Pinch);
        pinch.x = Some(10.0);
        pinch.y = Some(10.0);
        pinch.scale = Some(bad);
        let ack = InputTracker::new().apply(&pinch);
        assert!(!ack.accepted, "scale {bad} must be refused");
        let reason = ack.reason.as_deref().unwrap_or_default();
        if bad.is_finite() {
            assert_eq!(reason, "invalid_pinch_scale");
        } else {
            assert_eq!(reason, "non_finite_parameter");
        }
    }

    // A refusal never consumes the sequence number: the corrected event is
    // still admissible.
    let mut tracker = InputTracker::new();
    let mut bad = input(1, InputKind::Pinch);
    bad.scale = Some(0.0);
    assert!(!tracker.apply(&bad).accepted);
    let mut good = input(1, InputKind::Pinch);
    good.scale = Some(1.0);
    assert!(tracker.apply(&good).accepted);
}
#[test]
pub(crate) fn a_pinch_is_continuous_and_leaves_the_press_state_alone() {
    let mut tracker = InputTracker::new();
    let mut down = input(1, InputKind::PointerDown);
    down.x = Some(25.0);
    down.width = Some(100.0);
    assert!(tracker.apply(&down).accepted);
    assert!(tracker.is_active());
    assert!(tracker.take_dirty());

    let mut pinch = input(2, InputKind::Pinch);
    pinch.x = Some(75.0);
    pinch.y = Some(40.0);
    pinch.width = Some(100.0);
    pinch.dx = Some(4.0);
    pinch.dy = Some(-2.0);
    pinch.scale = Some(1.5);
    let ack = tracker.apply(&pinch);
    assert!(ack.accepted);
    assert!(!ack.terminal, "a pinch event is not terminal");
    assert!(
        (ack.marker_offset - 0.75).abs() < 1e-6,
        "the marker follows the pinch midpoint"
    );
    assert!(tracker.is_active(), "a pinch ends no press");
    assert!(tracker.take_dirty(), "the midpoint moved the marker");
}
