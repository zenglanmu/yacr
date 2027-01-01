//! MLEADER pure draw-tool state-machine tests (ADR 0019 decision F.2, P7c;
//! open-ended multi-vertex capture R61).
//!
//! MLEADER is a text tool whose free-point run is **open-ended**: the first
//! point is the arrow, every further point up to the last adds a bend, and the
//! last captured point is the landing point. Submitting the terminal text
//! completes the capture. A two-click arrow→landing capture therefore still
//! produces exactly the legacy two-vertex intent (`bends` empty), and an empty
//! capture is never confirmable. These tests pin the kind metadata, the point
//! run, the intent shape, the capture undo and the tool-level refusals; the
//! command contract (geometry, budget, transaction, export) lives in
//! `crate::tests::drawing::mleader_create` and the host tests.

use super::*;

fn mleader_tool() -> DrawTool {
    DrawTool::new(DrawToolKind::MLeader, 0)
}

fn refusal_code(error: CadError) -> String {
    match error {
        CadError::InvalidInput(message) => message,
        other => panic!("expected an InvalidInput refusal, got {other:?}"),
    }
}

#[test]
fn the_mleader_kind_metadata_is_explicit() {
    assert_eq!(DrawToolKind::MLeader.key(), "mleader");
    assert_eq!(
        DrawToolKind::from_key("mleader"),
        Some(DrawToolKind::MLeader)
    );
    assert_eq!(
        DrawToolKind::from_label("MLEADER"),
        Some(DrawToolKind::MLeader)
    );
    assert_eq!(DrawToolKind::MLeader.label(), "MLEADER");
    // Arrow, any number of bends, landing: at least two, open-ended. The text
    // is the terminal typed step.
    assert_eq!(DrawToolKind::MLeader.arity(), PointArity::AtLeast(2));
    assert_eq!(DrawToolKind::MLeader.required_points(), 2);
    assert!(DrawToolKind::MLeader.arity().is_open_ended());
    // No entity picks: every step is a free point.
    assert_eq!(DrawToolKind::MLeader.picked_step_count(), 0);
    assert!(!DrawToolKind::MLeader.needs_picked_entities());
    assert!(!DrawToolKind::MLeader.requires_selection());
    assert!(DrawToolKind::MLeader.requires_text());
}

#[test]
fn awaiting_text_starts_only_after_two_points_and_blocks_confirm() {
    let mut tool = mleader_tool();
    assert!(!tool.awaiting_text(), "no point captured yet");
    tool.push_point(p(0.0, 0.0)).expect("the arrow position");
    assert!(
        !tool.awaiting_text(),
        "one point does not complete the minimum"
    );
    assert!(!tool.is_ready());
    // Text before the points are complete is refused by name.
    let error = refusal_code(tool.set_text("too early").expect_err("points incomplete"));
    assert!(error.contains("tool.text_points_incomplete"), "{error}");
    assert_eq!(tool.text(), None);

    tool.push_point(p(10.0, 2.0)).expect("the landing point");
    assert!(tool.awaiting_text());
    assert!(tool.is_ready(), "the two-point minimum is complete");
    // An open-ended capture has no fixed remaining count past its minimum.
    assert_eq!(tool.remaining(), None);
    assert_eq!(tool.preview().remaining_points(), None);
    // `Confirm` cannot complete the command through the back door.
    assert!(!tool.preview().can_confirm(), "text is terminal");
    let error = refusal_code(tool.intent().expect_err("text is missing"));
    assert!(error.contains("tool.text_required"), "{error}");
    let line = tool.preview().status_line();
    assert!(line.is_ascii(), "no CJK in the Rust fallback line: {line}");
    assert!(line.contains("type the text"), "{line}");
}

#[test]
fn a_submitted_text_completes_the_two_point_capture_with_the_legacy_intent() {
    let mut tool = mleader_tool();
    tool.push_point(p(0.0, 0.0)).unwrap();
    tool.push_point(p(10.0, 2.0)).unwrap();
    tool.set_text("Note").expect("the annotation text");
    assert!(!tool.awaiting_text(), "the prompt is closed");
    assert!(tool.preview().can_confirm());
    assert_eq!(
        tool.intent().expect("the commit intent"),
        DrawIntent::MLeader {
            arrow: p(0.0, 0.0),
            bends: Vec::new(),
            landing: p(10.0, 2.0),
            text: "Note".to_string(),
        }
    );
    // A second submission is refused: the text is terminal, not accumulating.
    let error = refusal_code(tool.set_text("again").expect_err("already has text"));
    assert!(error.contains("tool.text_not_awaiting"), "{error}");
    assert_eq!(tool.text(), Some("Note"));
    // The terminal text closes the open-ended point run too: a stray click is a
    // named refusal, never an extra vertex on a completed capture.
    let error = refusal_code(tool.push_point(p(1.0, 1.0)).expect_err("text is terminal"));
    assert!(error.contains("already has its text"), "{error}");
    assert_eq!(tool.points().len(), 2);
}

#[test]
fn a_third_and_fourth_click_add_bends_and_the_last_point_is_the_landing() {
    // Three clicks: arrow, one bend, landing.
    let mut tool = mleader_tool();
    tool.push_point(p(0.0, 0.0)).unwrap();
    tool.push_point(p(3.0, 4.0)).unwrap();
    // Past the minimum the capture is awaiting text but still accepts points.
    assert!(tool.awaiting_text());
    assert_eq!(tool.preview().remaining_points(), None);
    tool.push_point(p(10.0, 2.0))
        .expect("the third point is a bend");
    assert_eq!(tool.points().len(), 3);
    assert!(tool.awaiting_text(), "the text prompt stays open");
    tool.set_text("Three").unwrap();
    assert_eq!(
        tool.intent().expect("the three-point commit intent"),
        DrawIntent::MLeader {
            arrow: p(0.0, 0.0),
            bends: vec![p(3.0, 4.0)],
            landing: p(10.0, 2.0),
            text: "Three".to_string(),
        }
    );

    // Four clicks: arrow, two bends, landing.
    let mut tool = mleader_tool();
    for point in [p(0.0, 0.0), p(3.0, 4.0), p(6.0, 4.0), p(10.0, 2.0)] {
        tool.push_point(point).expect("a leader point");
    }
    tool.set_text("Four").unwrap();
    assert_eq!(
        tool.intent().expect("the four-point commit intent"),
        DrawIntent::MLeader {
            arrow: p(0.0, 0.0),
            bends: vec![p(3.0, 4.0), p(6.0, 4.0)],
            landing: p(10.0, 2.0),
            text: "Four".to_string(),
        }
    );
    // The points are stored exactly as clicked; the capture never invents a
    // dogleg start or reorders a bend.
    assert_eq!(tool.points().len(), 4);
}

#[test]
fn undo_drops_the_latest_leader_point_and_keeps_the_arrow() {
    let mut tool = mleader_tool();
    for point in [p(0.0, 0.0), p(3.0, 4.0), p(10.0, 2.0)] {
        tool.push_point(point).unwrap();
    }
    tool.set_text("Note").unwrap();
    // The submitted text closes the capture: no point undo after it.
    let error = refusal_code(tool.undo_last_point().expect_err("text is terminal"));
    assert!(error.contains("already has its text"), "{error}");
    assert_eq!(tool.points().len(), 3);

    // A fresh capture: undo drops the landing first, so the previous bend
    // becomes the new landing; a second undo leaves only the arrow.
    let mut tool = mleader_tool();
    for point in [p(0.0, 0.0), p(3.0, 4.0), p(10.0, 2.0)] {
        tool.push_point(point).unwrap();
    }
    tool.undo_last_point().expect("drop the landing");
    assert_eq!(tool.points(), &[p(0.0, 0.0), p(3.0, 4.0)]);
    tool.set_text("Note").unwrap();
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::MLeader {
            arrow: p(0.0, 0.0),
            bends: Vec::new(),
            landing: p(3.0, 4.0),
            text: "Note".to_string(),
        },
        "the remaining last point is re-read as the landing point"
    );
    let mut tool = mleader_tool();
    tool.push_point(p(0.0, 0.0)).unwrap();
    tool.push_point(p(10.0, 2.0)).unwrap();
    tool.undo_last_point().expect("drop the landing");
    assert_eq!(tool.points().len(), 1);
    assert!(!tool.awaiting_text(), "one point is below the minimum");
    let error = refusal_code(tool.undo_last_point().expect_err("the arrow is kept"));
    assert!(
        error.contains("no leader point beyond the arrow"),
        "{error}"
    );
    assert_eq!(tool.points(), &[p(0.0, 0.0)]);
}

#[test]
fn non_finite_points_and_the_open_capture_cap_are_refused() {
    let mut tool = mleader_tool();
    tool.push_point(p(0.0, 0.0)).unwrap();
    for bad in [
        Point3 {
            x: f64::NAN,
            y: 0.0,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: f64::INFINITY,
            z: 0.0,
        },
        Point3 {
            x: 0.0,
            y: 0.0,
            z: f64::NEG_INFINITY,
        },
    ] {
        let error = refusal_code(tool.push_point(bad).expect_err("non-finite"));
        assert!(error.contains("draw point must be finite"), "{error}");
    }
    assert_eq!(tool.points().len(), 1, "a refused point is not stored");

    // The shared open-ended hard cap still bounds the capture: 1024 points are
    // accepted, the 1025th is a named refusal (never a silent drop). The
    // creation budget of 64 leader points is the command layer's refusal, so the
    // capture itself may hold more and the commit reports mleader.point_budget.
    let mut tool = mleader_tool();
    for index in 0..MAX_OPEN_CAPTURE_POINTS {
        tool.push_point(p(index as f64, 0.0))
            .expect("within the open capture cap");
    }
    assert_eq!(tool.points().len(), MAX_OPEN_CAPTURE_POINTS);
    let error = refusal_code(tool.push_point(p(0.0, 1.0)).expect_err("over the cap"));
    assert!(
        error.contains("maximum of 1024 points"),
        "unexpected refusal: {error}"
    );
    assert_eq!(tool.points().len(), MAX_OPEN_CAPTURE_POINTS);
}

#[test]
fn empty_and_over_long_text_is_refused_and_leaves_the_prompt_open() {
    for text in ["", " ", "\t\n"] {
        let mut tool = mleader_tool();
        tool.push_point(p(0.0, 0.0)).unwrap();
        tool.push_point(p(10.0, 2.0)).unwrap();
        let error = refusal_code(tool.set_text(text).expect_err("empty text"));
        assert!(error.contains("tool.text_empty"), "{text:?}: {error}");
        assert_eq!(tool.text(), None, "{text:?} must not be stored");
        assert!(tool.awaiting_text(), "{text:?} leaves the prompt open");
    }
    // The 1024 bound is counted in characters, not bytes.
    let mut tool = mleader_tool();
    tool.push_point(p(0.0, 0.0)).unwrap();
    tool.push_point(p(10.0, 2.0)).unwrap();
    let too_long = "a".repeat(MAX_TOOL_TEXT_CHARS + 1);
    let error = refusal_code(tool.set_text(&too_long).expect_err("one over the bound"));
    assert!(error.contains("tool.text_too_long"), "{error}");
    assert_eq!(tool.text(), None);
}

#[test]
fn set_text_before_the_points_is_refused_by_the_points_reason() {
    let mut tool = mleader_tool();
    let error = refusal_code(tool.set_text("hello").expect_err("no points yet"));
    assert!(error.contains("tool.text_points_incomplete"), "{error}");
    assert!(!tool.awaiting_text());
}
