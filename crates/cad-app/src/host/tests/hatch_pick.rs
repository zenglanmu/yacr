//! HATCH *Pick points* host wiring: the `HatchPick` capture maps Enter to the
//! existing `HATCH` command with the `HatchPoints` payload.
//!
//! The capture state machine owns the points and the host owns the mapping, so a
//! unit-level mapping assertion is the honest contract here: no viewport
//! projection, no database discovery and no fabricated boundary. The capture is
//! open-ended with a **one-point** minimum ([`PointArity::AtLeast(1)`]), so the
//! cases below pin the minimum, the multi-point accumulation and the cancel.

use super::*;
use crate::{CommandId, CommandPayload, DrawIntent, PointArity};

use crate::command_id::hatch::{HatchPickOption, HatchPickOptions};
use crate::selection::model_ref;
use cad_domain::{DocumentId, EntityId};

fn refs(ids: &[u128]) -> Vec<cad_domain::SelectionRef> {
    ids.iter()
        .map(|id| model_ref(DocumentId(1), EntityId(*id)))
        .collect()
}

#[test]
fn hatchpick_confirm_maps_one_internal_point_to_the_hatch_command() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    controller
        .capture_tool_point(p(1.0, 2.0))
        .expect("the capture takes one point");
    assert_eq!(
        DrawToolKind::HatchPick.arity(),
        PointArity::AtLeast(1),
        "one point is the minimum of the open-ended capture"
    );
    assert!(
        controller
            .session
            .draw_preview()
            .expect("the capture is live")
            .can_confirm(),
        "one point makes the capture confirmable"
    );

    let intent = controller
        .session
        .draw_intent()
        .expect("one point is enough (AtLeast(1))");
    assert_eq!(
        intent,
        DrawIntent::HatchPoints {
            seeds: vec![p(1.0, 2.0)],
            options: crate::command_id::hatch::HatchPickOptions::default(),
        }
    );

    // `command_for_draw_intent` is exactly what Enter/`confirm_draw` executes.
    let command = controller
        .command_for_draw_intent(intent, &[])
        .expect("the HatchPoints intent maps");
    assert_eq!(command.id, CommandId::Hatch, "no new command id");
    assert_eq!(command.document, controller.document_id);
    match command.payload {
        CommandPayload::HatchPoints { seeds, options } => {
            assert_eq!(seeds, vec![p(1.0, 2.0)]);
            assert_eq!(
                options,
                crate::command_id::hatch::HatchPickOptions::default(),
                "the capture only collects points: creation-time options stay default"
            );
        }
        _ => panic!("expected the HatchPoints payload"),
    }
}

#[test]
fn hatchpick_accumulates_every_point_until_enter_applies_them_all() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    controller
        .capture_tool_point(p(1.0, 2.0))
        .expect("first internal point");
    // The capture stays live after the minimum: a second point is not refused.
    controller
        .capture_tool_point(p(5.0, 6.0))
        .expect("the open-ended capture takes a second point");
    controller
        .capture_tool_point(p(9.0, 10.0))
        .expect("the open-ended capture takes a third point");

    let intent = controller
        .session
        .draw_intent()
        .expect("three points describe the capture");
    assert_eq!(
        intent,
        DrawIntent::HatchPoints {
            seeds: vec![p(1.0, 2.0), p(5.0, 6.0), p(9.0, 10.0)],
            options: crate::command_id::hatch::HatchPickOptions::default(),
        },
        "every internal point travels in pick order"
    );
    let command = controller
        .command_for_draw_intent(intent, &[])
        .expect("the multi-seed intent maps");
    assert_eq!(command.id, CommandId::Hatch);
    match command.payload {
        CommandPayload::HatchPoints { seeds, .. } => assert_eq!(
            seeds,
            vec![p(1.0, 2.0), p(5.0, 6.0), p(9.0, 10.0)],
            "Enter applies the whole captured run as one payload"
        ),
        _ => panic!("expected the HatchPoints payload"),
    }
}

#[test]
fn hatchpick_and_hatchpoint_carry_the_same_seed_on_the_same_command_split_by_id() {
    // Same seed, two captures: the pick-points form keeps `CommandId::Hatch`
    // (with the multi-seed payload) while the one-shot selector keeps
    // `CommandId::HatchPoint`, so the two entry points can never be confused.
    let seed = p(3.0, 4.0);

    let mut pick = HostController::with_demo_document([800.0, 600.0]).unwrap();
    pick.set_snap_enabled(false);
    pick.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    pick.capture_tool_point(seed).expect("one internal point");
    let pick_command = pick
        .command_for_draw_intent(pick.session.draw_intent().unwrap(), &[])
        .expect("the HatchPoints intent maps");

    let mut point = HostController::with_demo_document([800.0, 600.0]).unwrap();
    point.set_snap_enabled(false);
    point.begin_draw_tool(DrawToolKind::HatchPoint).unwrap();
    point.capture_tool_point(seed).expect("one internal point");
    let point_command = point
        .command_for_draw_intent(point.session.draw_intent().unwrap(), &[])
        .expect("the HatchPoint intent maps");

    assert_eq!(pick_command.id, CommandId::Hatch);
    assert_eq!(point_command.id, CommandId::HatchPoint);
    match (pick_command.payload, point_command.payload) {
        (
            CommandPayload::HatchPoints { seeds, .. },
            CommandPayload::HatchPoint { seed: point_seed },
        ) => {
            assert_eq!(seeds, vec![seed], "one seed, same point");
            assert_eq!(point_seed, seed, "the same seed on both payloads");
        }
        _ => panic!("expected HatchPoints and HatchPoint payloads"),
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

#[test]
fn hatchpick_undo_drops_the_last_seed_and_the_remaining_run_is_the_payload() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    let revision = controller.drawing().unwrap().revision();
    controller.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    controller
        .capture_tool_point(p(1.0, 2.0))
        .expect("first internal point");
    controller
        .capture_tool_point(p(5.0, 6.0))
        .expect("second internal point");
    controller
        .capture_tool_point(p(9.0, 10.0))
        .expect("third internal point");

    // The prompt's `U`/`Undo` option is the host's capture-state drop.
    controller
        .undo_draw_point()
        .expect("the last internal point is removed");
    assert_eq!(
        controller
            .session
            .draw_preview()
            .expect("capture live")
            .points,
        vec![p(1.0, 2.0), p(5.0, 6.0)],
        "exactly the last seed is dropped, in pick order"
    );
    assert_eq!(
        controller.drawing().unwrap().revision(),
        revision,
        "undoing a capture point writes nothing"
    );

    let intent = controller
        .session
        .draw_intent()
        .expect("two seeds still describe the capture");
    assert_eq!(
        intent,
        DrawIntent::HatchPoints {
            seeds: vec![p(1.0, 2.0), p(5.0, 6.0)],
            options: crate::command_id::hatch::HatchPickOptions::default(),
        }
    );
    let command = controller
        .command_for_draw_intent(intent, &[])
        .expect("the remaining seeds map to HATCH");
    assert_eq!(command.id, CommandId::Hatch, "no new command id");
    match command.payload {
        CommandPayload::HatchPoints { seeds, .. } => assert_eq!(
            seeds,
            vec![p(1.0, 2.0), p(5.0, 6.0)],
            "Enter applies the remaining run, never the removed point"
        ),
        _ => panic!("expected the HatchPoints payload"),
    }
}

#[test]
fn hatchpick_undo_to_empty_leaves_enter_refusing_and_esc_cancelling() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    let revision = controller.drawing().unwrap().revision();
    controller.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    controller
        .capture_tool_point(p(1.0, 2.0))
        .expect("one internal point");
    controller
        .undo_draw_point()
        .expect("the only captured point may be removed");
    let preview = controller.session.draw_preview().expect("capture live");
    assert!(preview.points.is_empty());
    assert!(!preview.can_confirm(), "0 captured points cannot apply");

    // Enter is refused by name and the capture stays live (nothing is written).
    let refused = controller.confirm_draw();
    assert!(refused.is_err(), "Enter on 0 points must refuse");
    assert_eq!(
        controller.session.draw_kind(),
        Some(DrawToolKind::HatchPick),
        "a refused Enter keeps the capture"
    );
    assert_eq!(controller.drawing().unwrap().revision(), revision);

    // Nothing is left to remove, and Esc still drops the whole capture.
    assert!(
        controller.undo_draw_point().is_err(),
        "undo on an empty capture refuses by name"
    );
    controller.cancel_tool().expect("Esc cancels the capture");
    assert_eq!(controller.session.draw_kind(), None);
    assert_eq!(controller.drawing().unwrap().revision(), revision);
}

#[test]
fn hatchpick_boundary_options_ride_the_intent_into_the_hatchpoints_payload() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    controller.set_snap_enabled(false);
    controller.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    assert_eq!(
        controller
            .session
            .hatch_pick_options()
            .expect("a HatchPick capture owns options")
            .counts(),
        crate::command_id::hatch::HatchPickOptionCounts::default(),
        "no option applied: whole-drawing discovery, nothing removed or added"
    );

    // Boundary set: the real current selection (lines 1..=4 of the demo room).
    controller.set_selection(refs(&[1, 2, 3, 4])).unwrap();
    controller
        .session
        .apply_hatch_pick_option(HatchPickOption::BoundarySet)
        .expect("Boundary Set applies the current selection");
    // Remove: the real current selection (the inner circle id 5).
    controller.set_selection(refs(&[5])).unwrap();
    controller
        .session
        .apply_hatch_pick_option(HatchPickOption::RemoveBoundaries)
        .expect("Remove Boundaries applies the current selection");
    // Add: the real current selection (one more demo entity).
    controller.set_selection(refs(&[6])).unwrap();
    controller
        .session
        .apply_hatch_pick_option(HatchPickOption::AddBoundaries)
        .expect("Add Boundaries applies the current selection");
    controller
        .capture_tool_point(p(100.0, 100.0))
        .expect("one internal point");

    let options = HatchPickOptions {
        boundary_set: Some(refs(&[1, 2, 3, 4])),
        excluded: refs(&[5]),
        additions: refs(&[6]),
    };
    let intent = controller
        .session
        .draw_intent()
        .expect("the capture describes its intent");
    assert_eq!(
        intent,
        DrawIntent::HatchPoints {
            seeds: vec![p(100.0, 100.0)],
            options: options.clone(),
        },
        "the confirmed intent carries the capture's accumulated options"
    );
    let command = controller
        .command_for_draw_intent(intent, &[])
        .expect("the HatchPoints intent maps");
    assert_eq!(command.id, CommandId::Hatch, "still the one HATCH command");
    match command.payload {
        CommandPayload::HatchPoints {
            seeds,
            options: payload,
        } => {
            assert_eq!(seeds, vec![p(100.0, 100.0)]);
            assert_eq!(
                payload, options,
                "the payload carries exactly the capture's options (boundary set / Remove / Add)"
            );
        }
        _ => panic!("expected the HatchPoints payload"),
    }
}

#[test]
fn hatchpick_boundary_options_are_refused_by_name_and_cleared_with_the_capture() {
    let mut controller = HostController::with_demo_document([800.0, 600.0]).unwrap();
    // No capture: a named refusal, no state change.
    let error = controller
        .session
        .apply_hatch_pick_option(HatchPickOption::BoundarySet)
        .expect_err("no capture");
    assert!(
        format!("{error:?}").contains("hatch.pick_not_active"),
        "{error:?}"
    );
    // Another active tool is refused by the same name.
    controller.begin_draw_tool(DrawToolKind::Line).unwrap();
    let error = controller
        .session
        .apply_hatch_pick_option(HatchPickOption::RemoveBoundaries)
        .expect_err("LINE is not HatchPick");
    assert!(
        format!("{error:?}").contains("hatch.pick_not_active"),
        "{error:?}"
    );

    // A HatchPick with an empty selection refuses each option by its own name.
    controller.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    controller.set_selection(Vec::new()).unwrap();
    for (option, code) in [
        (HatchPickOption::BoundarySet, "hatch.set_empty"),
        (HatchPickOption::RemoveBoundaries, "hatch.remove_empty"),
        (HatchPickOption::AddBoundaries, "hatch.add_empty"),
    ] {
        let error = controller
            .session
            .apply_hatch_pick_option(option)
            .expect_err("empty selection refuses");
        assert!(format!("{error:?}").contains(code), "{error:?}");
        assert_eq!(
            controller.session.hatch_pick_options().unwrap().counts(),
            crate::command_id::hatch::HatchPickOptionCounts::default(),
            "a refusal leaves the capture options untouched"
        );
    }

    // Apply one option, then cancel: the options die with the capture.
    controller.set_selection(refs(&[1, 2])).unwrap();
    controller
        .session
        .apply_hatch_pick_option(HatchPickOption::BoundarySet)
        .unwrap();
    controller.cancel_tool().unwrap();
    assert_eq!(controller.session.draw_kind(), None);
    assert!(controller.session.hatch_pick_options().is_none());
    controller.begin_draw_tool(DrawToolKind::HatchPick).unwrap();
    assert_eq!(
        controller.session.hatch_pick_options().unwrap().counts(),
        crate::command_id::hatch::HatchPickOptionCounts::default(),
        "a fresh capture never inherits the cancelled capture's options"
    );
}
