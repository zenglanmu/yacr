//! CHAMFEREDGE/FILLETEDGE multi-edge capture (Round 61).
//!
//! These pin the pure state machine: every step is an entity pick, the minimum
//! is one, the capture stays open until Enter, the ordered seed list is what the
//! intent carries, the shared 32-edge budget refuses the 33rd pick by name, and
//! the per-step undo drops the last edge. No document, modeler or kernel is
//! involved.

use super::*;

fn q(x: f64, y: f64, z: f64) -> Point3 {
    Point3 { x, y, z }
}

#[test]
fn edge_kinds_are_open_ended_entity_picks_whose_intent_keeps_the_seed_order() {
    for kind in [DrawToolKind::ChamferEdge, DrawToolKind::FilletEdge] {
        let mut tool = DrawTool::new(kind, 1);
        assert_eq!(tool.remaining(), Some(1), "{kind:?}");
        assert!(!tool.is_ready(), "{kind:?}");
        // Every step is an entity pick: a free point is refused by name.
        assert!(tool.push_point(q(0.0, 0.0, 0.0)).is_err(), "{kind:?}");
        assert!(tool.points().is_empty(), "{kind:?}");
        assert!(tool.requires_entity_pick(), "{kind:?}");
        assert!(tool.accepts_entity_pick(), "{kind:?}");

        let first = q(0.5, 0.0, 1.0);
        let second = q(0.5, 1.0, 0.0);
        tool.push_pick(first, pick(10)).unwrap();
        assert_eq!(tool.points().len(), 1, "{kind:?}");
        assert_eq!(tool.picks().len(), 1, "{kind:?}");
        assert!(tool.is_ready(), "one pick is the minimum: {kind:?}");
        assert_eq!(tool.remaining(), None, "{kind:?}");
        assert!(tool.preview().is_open_ended(), "{kind:?}");
        assert!(
            tool.accepts_entity_pick(),
            "the capture keeps picking edges after the first: {kind:?}"
        );

        tool.push_pick(second, pick(10)).unwrap();
        assert_eq!(tool.points().len(), 2, "{kind:?}");
        assert_eq!(tool.picks().len(), 2, "{kind:?}");
        assert!(tool.accepts_entity_pick(), "{kind:?}");

        let intent = tool.intent().expect("two picks are a complete capture");
        match (kind, intent) {
            (DrawToolKind::ChamferEdge, DrawIntent::ChamferEdge { body, seeds }) => {
                assert_eq!(body.entity, EntityId(10));
                assert_eq!(seeds, vec![first, second], "pick order is kept");
            }
            (DrawToolKind::FilletEdge, DrawIntent::FilletEdge { body, seeds }) => {
                assert_eq!(body.entity, EntityId(10));
                assert_eq!(seeds, vec![first, second], "pick order is kept");
            }
            (_, other) => panic!("{kind:?} produced the wrong intent: {other:?}"),
        }

        // A fresh one-pick capture still produces a one-element list.
        let mut single = DrawTool::new(kind, 1);
        single.push_pick(first, pick(10)).unwrap();
        match (kind, single.intent().unwrap()) {
            (DrawToolKind::ChamferEdge, DrawIntent::ChamferEdge { seeds, .. })
            | (DrawToolKind::FilletEdge, DrawIntent::FilletEdge { seeds, .. }) => {
                assert_eq!(seeds, vec![first], "{kind:?}");
            }
            (_, other) => panic!("{kind:?} produced the wrong intent: {other:?}"),
        }
    }
}

#[test]
fn the_33rd_edge_pick_is_refused_by_name_and_the_capture_keeps_32() {
    for kind in [DrawToolKind::ChamferEdge, DrawToolKind::FilletEdge] {
        let mut tool = DrawTool::new(kind, 1);
        for index in 0..crate::app_chamfer_edge::MAX_SOLID_EDGE_PICKS {
            tool.push_pick(q(index as f64, 0.0, 0.0), pick(10))
                .unwrap_or_else(|error| panic!("{kind:?} pick {index}: {error:?}"));
        }
        assert_eq!(
            tool.points().len(),
            crate::app_chamfer_edge::MAX_SOLID_EDGE_PICKS
        );
        assert!(tool.is_ready());
        assert!(tool.accepts_entity_pick());
        let error = tool
            .push_pick(q(99.0, 0.0, 0.0), pick(10))
            .expect_err("the 33rd edge is over the budget");
        let CadError::InvalidInput(text) = error else {
            panic!("expected a named InvalidInput, got {error:?}");
        };
        assert!(
            text.contains("maximum of 32 edge picks"),
            "the refusal names the 32-edge budget: {text}"
        );
        assert_eq!(
            tool.points().len(),
            crate::app_chamfer_edge::MAX_SOLID_EDGE_PICKS,
            "the refused pick is not stored"
        );
    }
}

#[test]
fn undo_drops_the_last_edge_pick_and_the_minimum_is_restored() {
    for kind in [DrawToolKind::ChamferEdge, DrawToolKind::FilletEdge] {
        let mut tool = DrawTool::new(kind, 1);
        tool.push_pick(q(0.0, 0.0, 0.0), pick(10)).unwrap();
        tool.push_pick(q(1.0, 0.0, 0.0), pick(10)).unwrap();
        tool.undo_last_point().unwrap();
        assert_eq!(tool.points().len(), 1, "{kind:?}");
        assert_eq!(tool.picks().len(), 1, "{kind:?}");
        assert!(tool.accepts_entity_pick(), "{kind:?}");
        tool.undo_last_point().unwrap();
        assert!(tool.points().is_empty(), "{kind:?}");
        assert!(tool.picks().is_empty(), "{kind:?}");
        assert_eq!(tool.remaining(), Some(1), "{kind:?}");
        assert!(!tool.is_ready(), "{kind:?}");
        assert!(
            tool.intent().is_err(),
            "an emptied capture must not commit: {kind:?}"
        );
        let error = tool.undo_last_point().expect_err("nothing left to undo");
        let CadError::InvalidInput(text) = error else {
            panic!("expected a named InvalidInput, got {error:?}");
        };
        assert!(text.starts_with("draw.undo:"), "{text}");
        // The capture is still armed and accepts a fresh pick.
        tool.push_pick(q(2.0, 0.0, 0.0), pick(10)).unwrap();
        assert!(tool.is_ready(), "{kind:?}");
    }
}

#[test]
fn a_fresh_edge_capture_is_not_confirmable_until_one_pick_lands() {
    for kind in [DrawToolKind::ChamferEdge, DrawToolKind::FilletEdge] {
        let tool = DrawTool::new(kind, 1);
        assert!(!tool.is_ready(), "{kind:?}");
        let error = tool.intent().expect_err("no edge picked yet");
        let CadError::InvalidInput(text) = error else {
            panic!("expected a named InvalidInput, got {error:?}");
        };
        assert!(text.contains("needs at least 1 point(s)"), "{text}");
    }
}
