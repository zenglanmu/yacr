//! HATCH *Pick points* host wiring: the `HatchPick` capture's Enter maps to the
//! existing `HATCH` command with the new `HatchPoints` payload.
//!
//! The capture state machine owns the points and the host owns the mapping, so a
//! unit-level mapping assertion is the honest contract here: no viewport
//! projection, no database discovery and no fabricated boundary.

use super::*;
use crate::{CommandId, CommandPayload, DrawIntent};

#[test]
fn hatchpick_confirm_maps_one_internal_point_to_the_hatch_command() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    controller
        .capture_tool_point(p(1.0, 2.0))
        .expect("the capture takes one point");
    assert!(
        controller
            .session
            .draw_preview()
            .expect("the capture is live")
            .can_confirm(),
        "one point makes the P0 capture confirmable"
    );

    let intent = controller
        .session
        .draw_intent()
        .expect("one point is enough (P0 Exact(1))");
    assert_eq!(
        intent,
        DrawIntent::HatchPoints {
            seeds: vec![p(1.0, 2.0)]
        }
    );

    // `command_for_draw_intent` is exactly what Enter/`confirm_draw` executes.
    let command = controller
        .command_for_draw_intent(intent, &[])
        .expect("the HatchPoints intent maps");
    assert_eq!(command.id, CommandId::Hatch, "no new command id");
    assert_eq!(command.document, controller.document_id);
    match command.payload {
        CommandPayload::HatchPoints { seeds } => assert_eq!(seeds, vec![p(1.0, 2.0)]),
        _ => panic!("expected the HatchPoints payload"),
    }
}

#[test]
fn hatchpick_cancel_discards_the_capture_without_writing() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    let revision = controller.drawing().unwrap().revision();
    controller.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    controller
        .capture_tool_point(p(1.0, 2.0))
        .expect("the capture takes one point");

    controller.cancel_tool().expect("Esc cancels the capture");
    assert_eq!(controller.session.draw_kind(), None, "the capture is gone");
    assert_eq!(
        controller.drawing().unwrap().revision(),
        revision,
        "cancelling writes nothing"
    );
}
