#![allow(unused_imports, unused_macros)]
use super::*;

/// `FILLETEDGE`'s capture is a **multi-pick** run (Round 61): after the first
/// edge pick the capture stays a pick step, every further click on the selected
/// body appends its `PickHit.point` seed in order, and Enter keeps the whole
/// ordered list in the intent. A click on another body in between is refused by
/// name and consumes nothing.
#[test]
pub(crate) fn a_second_edge_pick_is_captured_in_order_and_a_foreign_body_is_still_refused() {
    let core = core();
    install_bodies(&core, vec![box_body(BODY_A, 0.0), box_body(BODY_B, 30.0)]);
    top_view(&core);
    inject_fake_modeler(&core);
    select_body(&core, BODY_A, None);
    start_fillet_edge(&core);

    // Two distinct points on the visible top face of the selected box. Each
    // click is a real pixel pick; the captured seed is the pick hit point and
    // the kernel resolves the nearest edge at execute time.
    let first = p3(2.0, 7.0, 10.0);
    let second = p3(8.0, 3.0, 10.0);
    click_logical(&core, screen_of(&core, first)).expect("the first edge pick is captured");
    assert_eq!(captured_points(&core).len(), 1);

    // A click on the other body is refused by name and consumes no capture step.
    let error = click_logical(&core, screen_of(&core, p3(35.0, 5.0, 10.0)))
        .expect_err("that is the other body");
    let CadError::InvalidInput(text) = error else {
        panic!("expected an InvalidInput refusal, got {error:?}");
    };
    assert!(
        text.starts_with("filletedge.pick_not_selected_body:"),
        "{text}"
    );
    assert_eq!(
        captured_points(&core).len(),
        1,
        "the refused pick leaves the existing seed list untouched"
    );

    // The capture is still an entity pick after the first edge.
    let keeps_picking = core.controller.borrow().session.draw_accepts_entity_pick();
    assert!(
        keeps_picking,
        "FILLETEDGE must accept further edge picks after the first"
    );

    click_logical(&core, screen_of(&core, second)).expect("the second edge pick is captured");
    let points = captured_points(&core);
    assert_eq!(points.len(), 2, "both picks are kept in capture order");
    for (got, want, ordinal) in [(points[0], first, "first"), (points[1], second, "second")] {
        for (axis, got, want) in [
            ("x", got.x, want.x),
            ("y", got.y, want.y),
            ("z", got.z, want.z),
        ] {
            assert!(
                (got - want).abs() < 1e-6,
                "the {ordinal} seed {axis} must be its pixel hit point ({want}), got {got}"
            );
        }
    }

    let ready = core
        .controller
        .borrow()
        .session
        .draw_preview()
        .expect("the capture is still active")
        .ready;
    assert!(ready, "one or more edge picks make the capture confirmable");

    let intent = core
        .controller
        .borrow()
        .session
        .draw_intent()
        .expect("the capture produces its intent");
    match intent {
        DrawIntent::FilletEdge { body, seeds } => {
            assert_eq!(body.entity, EntityId(BODY_A));
            assert_eq!(seeds, points, "Enter keeps the ordered seed list");
        }
        other => panic!("expected the FILLETEDGE body+seeds intent, got {other:?}"),
    }
}
