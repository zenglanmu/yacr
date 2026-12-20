//! The additive `cad_status.dynamicInput` projection.
//!
//! Two contracts live here:
//!
//! * the **wire** — the block is omitted while no drawing capture is active, and
//!   a live capture projects the host's own field set, its `orthoPreviousPoint`
//!   base and the constraint-free delta with camelCase keys;
//! * the **volatility** — a cursor move changes only `delta`, so it is coalesced
//!   into the per-frame `cursor-changed` frame, while a step change (fields/base)
//!   is a semantic status change the chrome must receive.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::session::status::CadDynamicInput;

fn fresh_session() -> CadSession {
    session(Rc::new(FakeFiles {
        events: RefCell::new(Vec::new()),
    }))
}

fn point(x: f64, y: f64) -> Point3 {
    Point3 { x, y, z: 0.0 }
}

/// The projected field keys, in cycle order (the wire spelling).
fn keys(block: &CadDynamicInput) -> Vec<&'static str> {
    block.fields.iter().map(|kind| kind.key()).collect()
}

fn line_capture(session: &CadSession) {
    let mut controller = session.core.controller.borrow_mut();
    controller.set_snap_enabled(false);
    controller
        .begin_draw_tool(cad_app::DrawToolKind::Line)
        .expect("a LINE capture starts");
}

#[test]
pub(crate) fn an_idle_session_omits_the_dynamic_input_block() {
    let session = fresh_session();
    let status = session.snapshot(None, None, 0);
    assert!(status.dynamic_input.is_none());
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert!(
        wire.get("dynamicInput").is_none(),
        "an absent block is omitted, never serialized as null: {wire}"
    );
}

#[test]
pub(crate) fn a_live_capture_projects_the_fields_the_base_and_the_delta() {
    let session = fresh_session();
    line_capture(&session);
    // The first point entry: the planar pair, no base, no delta.
    let first = session
        .snapshot(None, None, 0)
        .dynamic_input
        .expect("projected");
    assert_eq!(keys(&first), vec!["x", "y"]);
    assert_eq!(first.base, None);
    assert_eq!(first.delta, None);
    assert!(!first.pick_only);

    {
        let mut controller = session.core.controller.borrow_mut();
        controller
            .capture_tool_point(point(2.0, 3.0))
            .expect("captured");
        controller
            .move_tool_cursor(point(5.0, 7.0))
            .expect("a live cursor");
    }
    let status = session.snapshot(None, None, 0);
    let block = status.dynamic_input.as_ref().expect("projected");
    assert_eq!(keys(block), vec!["distance", "angle"]);
    assert_eq!(block.base, Some([2.0, 3.0, 0.0]));
    let delta = block.delta.expect("a live cursor gives a real delta");
    assert!((delta.distance - 5.0).abs() < 1e-12);
    assert!((delta.angle_degrees - 53.130_102_354_155_98).abs() < 1e-9);

    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["dynamicInput"]["fields"][0], "distance");
    assert_eq!(wire["dynamicInput"]["fields"][1], "angle");
    assert_eq!(wire["dynamicInput"]["base"][0], 2.0);
    assert_eq!(wire["dynamicInput"]["base"][1], 3.0);
    assert_eq!(wire["dynamicInput"]["base"][2], 0.0);
    assert_eq!(wire["dynamicInput"]["delta"]["distance"], 5.0);
    assert_eq!(
        wire["dynamicInput"]["delta"]["angleDegrees"],
        53.13010235415598
    );
    assert_eq!(wire["dynamicInput"]["pickOnly"], false);
}

#[test]
pub(crate) fn a_pick_step_projects_pick_only_and_no_field() {
    let session = fresh_session();
    {
        let mut controller = session.core.controller.borrow_mut();
        controller.set_snap_enabled(false);
        controller
            .begin_draw_tool(cad_app::DrawToolKind::Trim)
            .expect("a TRIM capture starts");
        controller
            .move_tool_cursor(point(5.0, 5.0))
            .expect("a live cursor");
    }
    let status = session.snapshot(None, None, 0);
    let block = status.dynamic_input.as_ref().expect("projected");
    assert!(block.fields.is_empty());
    assert!(block.pick_only);
    assert_eq!(block.base, None);
    assert_eq!(block.delta, None);
    let wire = serde_json::to_value(&status).expect("the status serializes");
    assert_eq!(wire["dynamicInput"]["pickOnly"], true);
    assert_eq!(
        wire["dynamicInput"]["fields"].as_array().map(Vec::len),
        Some(0)
    );
}

#[test]
pub(crate) fn the_delta_is_volatile_and_the_fields_and_base_are_not() {
    use crate::session::events::same_status_ignoring_volatile;

    let session = fresh_session();
    line_capture(&session);
    {
        let mut controller = session.core.controller.borrow_mut();
        controller
            .capture_tool_point(point(0.0, 0.0))
            .expect("captured");
        controller
            .move_tool_cursor(point(6.0, 8.0))
            .expect("a live cursor");
    }
    let before = session.snapshot(None, None, 0);

    // A cursor move only moves the readout: the two snapshots are the same status
    // for the event bus, so the move travels on the per-frame `cursor-changed`
    // frame instead of a full `status-changed`.
    session
        .core
        .controller
        .borrow_mut()
        .move_tool_cursor(point(3.0, 4.0))
        .expect("a live cursor");
    let moved = session.snapshot(None, None, 0);
    assert_ne!(
        before.dynamic_input.as_ref().and_then(|block| block.delta),
        moved.dynamic_input.as_ref().and_then(|block| block.delta),
        "the delta really changed"
    );
    assert!(same_status_ignoring_volatile(&before, &moved));

    // A captured point changes the base, which is semantic: the chrome must see it.
    session
        .core
        .controller
        .borrow_mut()
        .capture_tool_point(point(3.0, 4.0))
        .expect("captured");
    let stepped = session.snapshot(None, None, 0);
    assert_ne!(
        moved.dynamic_input.as_ref().map(|block| block.base),
        stepped.dynamic_input.as_ref().map(|block| block.base)
    );
    assert!(!same_status_ignoring_volatile(&moved, &stepped));
}

#[test]
pub(crate) fn a_host_lock_projects_additively_and_clears_cleanly() {
    use crate::session::events::same_status_ignoring_volatile;
    use cad_app::{ToolParameter, ToolValue};

    let session = fresh_session();
    line_capture(&session);
    {
        let mut controller = session.core.controller.borrow_mut();
        controller
            .capture_tool_point(point(2.0, 3.0))
            .expect("captured");
        controller
            .move_tool_cursor(point(5.0, 7.0))
            .expect("a live cursor");
    }
    let unlocked = session.snapshot(None, None, 0);
    let wire = serde_json::to_value(&unlocked).expect("serializes");
    assert!(
        wire["dynamicInput"].get("locked").is_none(),
        "an unlocked step omits the additive array: {wire}"
    );

    // A distance lock on the dimensional pair: the host reports the value it
    // constrains the preview/commit by.
    session
        .set_tool_parameter(ToolParameter::DynLockDistance, ToolValue::Number(5.0))
        .expect("the lock is accepted on the live dimensional step");
    let locked = session.snapshot(None, None, 0);
    let block = locked.dynamic_input.as_ref().expect("projected");
    assert_eq!(block.locked.len(), 1);
    assert_eq!(block.locked[0].field.key(), "distance");
    assert_eq!(block.locked[0].value, 5.0);
    let wire = serde_json::to_value(&locked).expect("serializes");
    assert_eq!(wire["dynamicInput"]["locked"][0]["field"], "distance");
    assert_eq!(wire["dynamicInput"]["locked"][0]["value"], 5.0);
    // A lock is a semantic status change, not a volatile cursor readout.
    assert!(!same_status_ignoring_volatile(&unlocked, &locked));

    // `dynLockClear` drops it and the wire returns to the unlocked shape.
    session
        .set_tool_parameter(ToolParameter::DynLockClear, ToolValue::Flag(true))
        .expect("clear accepted");
    let cleared = session.snapshot(None, None, 0);
    assert!(cleared
        .dynamic_input
        .as_ref()
        .expect("projected")
        .locked
        .is_empty());
    let wire = serde_json::to_value(&cleared).expect("serializes");
    assert!(wire["dynamicInput"].get("locked").is_none());
}

#[test]
pub(crate) fn a_capture_step_clears_the_projected_lock() {
    use cad_app::{ToolParameter, ToolValue};

    let session = fresh_session();
    line_capture(&session);
    // First point: pointer pair `[x, y]`, no base. Lock X to its absolute value.
    session
        .set_tool_parameter(ToolParameter::DynLockX, ToolValue::Number(5.0))
        .expect("the first-point X lock is accepted");
    let locked = session.snapshot(None, None, 0);
    {
        let block = locked.dynamic_input.as_ref().expect("projected");
        assert_eq!(block.locked.len(), 1);
        assert_eq!(block.locked[0].field.key(), "x");
        assert_eq!(block.locked[0].value, 5.0);
    }
    // Capturing a point advances the step, so the previous step's lock is gone
    // and the new `[distance, angle]` step starts unlocked.
    {
        let mut controller = session.core.controller.borrow_mut();
        controller
            .capture_tool_point(point(5.0, 7.0))
            .expect("captured");
    }
    let next = session.snapshot(None, None, 0);
    let block = next.dynamic_input.as_ref().expect("projected");
    assert_eq!(keys(block), vec!["distance", "angle"]);
    assert!(block.locked.is_empty());
    let wire = serde_json::to_value(&next).expect("serializes");
    assert!(wire["dynamicInput"].get("locked").is_none());
}
