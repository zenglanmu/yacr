//! Dimension-family pure draw-tool state-machine tests (ADR 0017 decision C).
//!
//! Split out of `draw_tool/tests.rs` to keep that file under the code-size limit.
//! The linear/aligned pair captures three free points; the radial pair and
//! DIMCENTER start with an **entity pick** (`picked_step_count == 1`) — the radial
//! pair then takes a free location point, DIMCENTER is done after its pick.

use super::*;

#[test]
fn dimension_tools_capture_three_points_and_produce_their_intent() {
    for kind in [DrawToolKind::DimLinear, DrawToolKind::DimAligned] {
        let mut tool = DrawTool::new(kind, 0);
        assert_eq!(tool.remaining(), Some(3), "{kind:?}");
        assert!(!kind.requires_selection(), "{kind:?}");
        assert!(!kind.needs_picked_entities(), "{kind:?}");
        tool.push_point(p(0.0, 0.0)).unwrap();
        tool.push_point(p(10.0, 0.0)).unwrap();
        assert!(!tool.is_ready(), "{kind:?} still needs the location pick");
        tool.push_point(p(5.0, 4.0)).unwrap();
        assert!(tool.is_ready(), "{kind:?}");
        assert_eq!(tool.remaining(), Some(0));
        let expected = match kind {
            DrawToolKind::DimLinear => DrawIntent::DimLinear {
                first: p(0.0, 0.0),
                second: p(10.0, 0.0),
                location: p(5.0, 4.0),
            },
            _ => DrawIntent::DimAligned {
                first: p(0.0, 0.0),
                second: p(10.0, 0.0),
                location: p(5.0, 4.0),
            },
        };
        assert_eq!(tool.intent().unwrap(), expected);
    }
}

#[test]
fn radial_tools_start_with_an_entity_pick_then_take_the_location() {
    for kind in [DrawToolKind::DimRadius, DrawToolKind::DimDiameter] {
        let mut tool = DrawTool::new(kind, 0);
        assert_eq!(kind.arity(), PointArity::Exact(2), "{kind:?}");
        assert!(kind.needs_picked_entities(), "{kind:?}");
        assert_eq!(kind.picked_step_count(), 1, "{kind:?}");
        assert!(!kind.requires_selection(), "{kind:?}");
        // The first step is an entity pick: a free point is refused, and only a
        // resolved pick advances.
        assert!(tool.requires_entity_pick(), "{kind:?}");
        assert!(tool.push_point(p(1.0, 0.0)).is_err(), "{kind:?}");
        tool.push_pick(p(5.0, 0.0), pick(7)).unwrap();
        assert!(!tool.requires_entity_pick(), "{kind:?} pick captured");
        assert!(!tool.is_ready(), "{kind:?} still needs the location");
        assert_eq!(tool.remaining(), Some(1), "{kind:?}");
        // A second entity pick is refused: the pending step is a free point.
        assert!(tool.push_pick(p(0.0, 0.0), pick(8)).is_err(), "{kind:?}");
        tool.push_point(p(0.0, 6.0)).unwrap();
        assert!(tool.is_ready(), "{kind:?}");
        assert_eq!(tool.remaining(), Some(0), "{kind:?}");
        let expected = match kind {
            DrawToolKind::DimRadius => DrawIntent::DimRadius {
                target: pick(7),
                location: p(0.0, 6.0),
            },
            _ => DrawIntent::DimDiameter {
                target: pick(7),
                location: p(0.0, 6.0),
            },
        };
        assert_eq!(tool.intent().unwrap(), expected);
    }

    // DIMCENTER captures exactly one entity pick and nothing else.
    let kind = DrawToolKind::DimCenter;
    assert_eq!(kind.arity(), PointArity::Exact(1));
    assert!(kind.needs_picked_entities());
    assert_eq!(kind.picked_step_count(), 1);
    assert!(!kind.requires_selection());
    let mut center = DrawTool::new(kind, 0);
    assert!(center.push_point(p(0.0, 0.0)).is_err());
    center.push_pick(p(5.0, 0.0), pick(9)).unwrap();
    assert!(center.is_ready());
    // A second pick or point is refused once the complement is complete.
    assert!(center.push_pick(p(0.0, 0.0), pick(8)).is_err());
    assert_eq!(
        center.intent().unwrap(),
        DrawIntent::DimCenter { target: pick(9) }
    );
}

#[test]
fn dimangular_picks_two_lines_then_takes_the_arc_location() {
    let kind = DrawToolKind::DimAngular;
    assert_eq!(kind.arity(), PointArity::Exact(3));
    assert!(kind.needs_picked_entities());
    assert_eq!(kind.picked_step_count(), 2);
    assert!(kind.has_mixed_first_step());
    assert_eq!(kind.extended_point_count(), Some(4));
    assert!(!kind.requires_selection());
    let mut tool = DrawTool::new(kind, 0);
    // The first step is **mixed**: it also accepts a free point (the vertex of
    // the three-point form), but this test takes the two-line branch by picking.
    assert_eq!(tool.pending_step(), CaptureStep::PickOrPoint);
    assert!(tool.accepts_entity_pick());
    assert!(tool.accepts_free_point());
    assert!(
        !tool.requires_entity_pick(),
        "the first step is not pick-only"
    );
    tool.push_pick(p(5.0, 0.0), pick(21)).unwrap();
    // The form is now fixed: the second step is the second line, pick-only, so a
    // free point is the named mixed refusal (never reinterpreted as a vertex).
    assert_eq!(tool.pending_step(), CaptureStep::Pick);
    assert!(tool.requires_entity_pick());
    let mixed = match tool.push_point(p(0.0, 0.0)) {
        Err(CadError::InvalidInput(message)) => message,
        other => panic!("expected the mixed-capture refusal, got {other:?}"),
    };
    assert!(mixed.contains("dimangular.capture.mixed"), "{mixed}");
    assert_eq!(tool.points().len(), 1, "the refused point was not captured");
    tool.push_pick(p(0.0, 5.0), pick(22)).unwrap();
    assert!(!tool.requires_entity_pick());
    assert!(!tool.is_ready(), "the arc location is still needed");
    assert_eq!(tool.remaining(), Some(1));
    // A third pick is refused: the pending step is the free location point.
    assert!(tool.push_pick(p(0.0, 0.0), pick(23)).is_err());
    tool.push_point(p(4.0, 4.0)).unwrap();
    assert!(tool.is_ready());
    assert_eq!(tool.remaining(), Some(0));
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::DimAngular(AngularPicks::TwoLine {
            first: pick(21),
            second: pick(22),
            location: p(4.0, 4.0),
        })
    );
}

/// The three-point form is the mixed first step's other branch: the vertex, the
/// two side points and the arc location are all free points, and the intent is the
/// `ThreePoint` payload input.
#[test]
fn dimangular_three_free_points_produce_the_three_point_form() {
    let kind = DrawToolKind::DimAngular;
    let mut tool = DrawTool::new(kind, 0);
    assert_eq!(tool.remaining(), Some(3), "the shorter form is the minimum");
    // The first click is a point: the capture commits to the three-point form.
    tool.push_point(p(0.0, 0.0)).unwrap();
    assert_eq!(tool.pending_step(), CaptureStep::Point);
    assert!(!tool.requires_entity_pick());
    assert_eq!(
        tool.remaining(),
        Some(3),
        "the three-point form needs 4 captures, one more than the two-line form"
    );
    // A line pick from here is the named mixed refusal.
    let mixed = match tool.push_pick(p(5.0, 0.0), pick(41)) {
        Err(CadError::InvalidInput(message)) => message,
        other => panic!("expected the mixed-capture refusal, got {other:?}"),
    };
    assert!(mixed.contains("dimangular.capture.mixed"), "{mixed}");
    assert!(tool.picks().is_empty(), "no ref was captured");

    tool.push_point(p(10.0, 0.0)).unwrap();
    tool.push_point(p(0.0, 10.0)).unwrap();
    assert!(!tool.is_ready(), "the arc location is still needed");
    assert_eq!(tool.remaining(), Some(1));
    tool.push_point(p(1.0, 1.0)).unwrap();
    assert!(tool.is_ready());
    assert_eq!(tool.remaining(), Some(0));
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::DimAngular(AngularPicks::ThreePoint {
            vertex: p(0.0, 0.0),
            first: p(10.0, 0.0),
            second: p(0.0, 10.0),
            location: p(1.0, 1.0),
        })
    );
    // The three-point form has no refs at all, so an incomplete variant never
    // reports ready.
    let mut partial = DrawTool::new(kind, 0);
    partial.push_point(p(0.0, 0.0)).unwrap();
    partial.push_point(p(10.0, 0.0)).unwrap();
    partial.push_point(p(0.0, 10.0)).unwrap();
    assert!(!partial.is_ready());
    assert!(partial.intent().is_err());
}

/// A circle pick derives the three-point form's centre and first endpoint; the
/// next two clicks are the second endpoint and the arc location. The intent stays
/// `AngularPicks::ThreePoint`, so no command-layer variant is added.
#[test]
fn dimangular_circle_curve_points_start_the_three_point_form() {
    let kind = DrawToolKind::DimAngular;
    let mut tool = DrawTool::new(kind, 0);
    tool.push_angular_curve_points(&[p(0.0, 0.0), p(10.0, 0.0)])
        .expect("2-point circle capture");
    assert_eq!(tool.points(), &[p(0.0, 0.0), p(10.0, 0.0)]);
    assert!(tool.picks().is_empty(), "a circle is not a line ref");
    assert_eq!(tool.pending_step(), CaptureStep::Point);
    assert_eq!(
        tool.remaining(),
        Some(2),
        "the second endpoint and the location are still pending"
    );
    tool.push_point(p(0.0, 10.0)).expect("second endpoint");
    assert_eq!(tool.remaining(), Some(1));
    tool.push_point(p(1.0, 1.0)).expect("arc location");
    assert!(tool.is_ready());
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::DimAngular(AngularPicks::ThreePoint {
            vertex: p(0.0, 0.0),
            first: p(10.0, 0.0),
            second: p(0.0, 10.0),
            location: p(1.0, 1.0),
        })
    );
}

/// An arc pick derives all three curve points (centre, start, end); only the arc
/// location is still pending afterwards.
#[test]
fn dimangular_arc_curve_points_need_only_the_location() {
    let kind = DrawToolKind::DimAngular;
    let mut tool = DrawTool::new(kind, 0);
    tool.push_angular_curve_points(&[p(0.0, 0.0), p(10.0, 0.0), p(0.0, 10.0)])
        .expect("3-point arc capture");
    assert_eq!(tool.points(), &[p(0.0, 0.0), p(10.0, 0.0), p(0.0, 10.0)]);
    assert!(tool.picks().is_empty(), "an arc is not a line ref");
    assert_eq!(tool.pending_step(), CaptureStep::Point);
    assert_eq!(tool.remaining(), Some(1), "the location is still pending");
    tool.push_point(p(1.0, 1.0)).expect("arc location");
    assert!(tool.is_ready());
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::DimAngular(AngularPicks::ThreePoint {
            vertex: p(0.0, 0.0),
            first: p(10.0, 0.0),
            second: p(0.0, 10.0),
            location: p(1.0, 1.0),
        })
    );
}

/// The curve entry point is DIMANGULAR-only, needs exactly 2/3 finite points, and
/// refuses **before** storing anything: a refusal never leaves a partial capture.
#[test]
fn dimangular_curve_capture_is_kind_checked_and_atomic() {
    // A wrong kind refuses by name and captures nothing.
    let mut linear = DrawTool::new(DrawToolKind::DimLinear, 0);
    let wrong = linear
        .push_angular_curve_points(&[p(0.0, 0.0), p(1.0, 0.0)])
        .unwrap_err();
    assert!(
        format!("{wrong:?}").contains("no curve-derived angular capture"),
        "{wrong:?}"
    );
    assert!(linear.points().is_empty());

    let kind = DrawToolKind::DimAngular;
    // A wrong arity is refused atomically.
    let mut tool = DrawTool::new(kind, 0);
    let arity = tool.push_angular_curve_points(&[p(0.0, 0.0)]).unwrap_err();
    assert!(
        format!("{arity:?}").contains("expected 2 points (circle) or 3 points (arc)"),
        "{arity:?}"
    );
    assert!(tool.points().is_empty());

    // One non-finite point poisons the whole set: none of the three is stored.
    let non_finite = tool
        .push_angular_curve_points(&[p(0.0, 0.0), p(1.0, 0.0), p(f64::NAN, 0.0)])
        .unwrap_err();
    assert!(
        format!("{non_finite:?}").contains("must be finite"),
        "{non_finite:?}"
    );
    assert!(tool.points().is_empty());
    assert!(tool.picks().is_empty());

    // Once any capture exists, a curve cannot start (or be mixed into) the form.
    tool.push_point(p(5.0, 5.0)).expect("vertex");
    let mixed = tool
        .push_angular_curve_points(&[p(0.0, 0.0), p(1.0, 0.0)])
        .unwrap_err();
    assert!(
        format!("{mixed:?}").contains("dimangular.capture.mixed"),
        "{mixed:?}"
    );
    assert_eq!(tool.points().len(), 1, "the existing capture is intact");
}

#[test]
fn dimordinate_captures_the_feature_point_and_leader_endpoint() {
    let kind = DrawToolKind::DimOrdinate;
    assert_eq!(kind.arity(), PointArity::Exact(2));
    assert!(!kind.needs_picked_entities());
    assert_eq!(kind.picked_step_count(), 0);
    assert!(!kind.requires_selection());
    let mut tool = DrawTool::new(kind, 0);
    assert_eq!(tool.remaining(), Some(2));
    tool.push_point(p(3.0, 4.0)).unwrap();
    assert!(!tool.is_ready());
    assert_eq!(tool.remaining(), Some(1));
    tool.push_point(p(3.0, 9.0)).unwrap();
    assert!(tool.is_ready());
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::DimOrdinate {
            feature: p(3.0, 4.0),
            leader: p(3.0, 9.0),
        }
    );
}

#[test]
fn baseline_and_continue_pick_the_base_then_take_open_ended_points() {
    for kind in [DrawToolKind::DimBaseline, DrawToolKind::DimContinue] {
        // The base pick is a captured step, so the arity minimum is the pick
        // **plus one measured point**: a base pick alone must never be
        // confirmable (ADR 0017 decision C, P5f).
        assert_eq!(kind.arity(), PointArity::AtLeast(2), "{kind:?}");
        assert!(kind.needs_picked_entities(), "{kind:?}");
        assert_eq!(kind.picked_step_count(), 1, "{kind:?}");
        assert!(!kind.requires_selection(), "{kind:?}");
        assert!(!kind.requires_text(), "{kind:?}");
        assert_eq!(kind.required_points(), 2, "{kind:?}");

        let mut tool = DrawTool::new(kind, 0);
        assert!(tool.requires_entity_pick(), "{kind:?}");
        // The base step is an entity pick: a blind free point is refused.
        assert!(tool.push_point(p(5.0, -10.0)).is_err(), "{kind:?}");
        assert!(tool.points().is_empty(), "{kind:?}");
        // An incomplete capture refuses to produce an intent.
        assert!(tool.intent().is_err(), "{kind:?}");

        tool.push_pick(p(5.0, -10.0), pick(31)).unwrap();
        assert!(!tool.requires_entity_pick(), "{kind:?}");
        assert!(
            !tool.is_ready(),
            "{kind:?} needs at least one measured point"
        );
        assert_eq!(tool.remaining(), Some(1), "{kind:?}");
        assert!(
            tool.preview().status_line().contains("after the base"),
            "{}",
            tool.preview().status_line()
        );
        // A second entity pick is refused: the pending step is a free point.
        assert!(tool.push_pick(p(0.0, 0.0), pick(32)).is_err(), "{kind:?}");

        tool.push_point(p(10.0, 0.0)).unwrap();
        assert!(tool.is_ready(), "{kind:?}");
        assert!(tool.preview().is_open_ended(), "{kind:?}");
        assert_eq!(tool.preview().remaining_points(), None, "{kind:?}");
        // More points are accepted; the capture is finished with Enter.
        tool.push_point(p(20.0, 0.0)).unwrap();
        assert!(tool.is_ready(), "{kind:?}");

        let points = vec![p(10.0, 0.0), p(20.0, 0.0)];
        let expected = if kind == DrawToolKind::DimBaseline {
            DrawIntent::DimBaseline {
                base: pick(31),
                points,
            }
        } else {
            DrawIntent::DimContinue {
                base: pick(31),
                points,
            }
        };
        assert_eq!(tool.intent().unwrap(), expected, "{kind:?}");
        // A non-finite measured point is refused without disturbing the capture.
        assert!(tool.push_point(p(f64::NAN, 0.0)).is_err(), "{kind:?}");
        assert_eq!(tool.points().len(), 3, "{kind:?}");
    }

    // Without the base pick there is no intent at all: the base is required, and
    // it is never carried over from a previous command.
    for kind in [DrawToolKind::DimBaseline, DrawToolKind::DimContinue] {
        let mut bare = DrawTool::new(kind, 0);
        assert!(bare.push_point(p(10.0, 0.0)).is_err(), "{kind:?}");
        assert!(bare.intent().is_err(), "{kind:?}");
    }
}

#[test]
fn dimrotated_captures_the_same_three_points_as_dimlinear() {
    let kind = DrawToolKind::DimRotated;
    assert_eq!(kind.arity(), PointArity::Exact(3));
    assert!(!kind.requires_selection());
    assert!(!kind.needs_picked_entities());
    assert_eq!(kind.picked_step_count(), 0);
    assert!(!kind.requires_text());
    assert_eq!(kind.key(), "dimrotated");
    let mut tool = DrawTool::new(kind, 0);
    assert_eq!(tool.remaining(), Some(3));
    tool.push_point(p(0.0, 0.0)).unwrap();
    tool.push_point(p(10.0, 0.0)).unwrap();
    assert!(
        !tool.is_ready(),
        "the dimension-line location is still needed"
    );
    tool.push_point(p(5.0, 4.0)).unwrap();
    assert!(tool.is_ready());
    assert_eq!(
        tool.intent().unwrap(),
        DrawIntent::DimRotated {
            first: p(0.0, 0.0),
            second: p(10.0, 0.0),
            location: p(5.0, 4.0),
        }
    );
    // A fourth point is refused once the complement is complete.
    assert!(tool.push_point(p(1.0, 1.0)).is_err());
}
