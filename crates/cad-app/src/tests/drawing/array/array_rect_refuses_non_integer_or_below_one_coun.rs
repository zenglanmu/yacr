#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn array_rect_refuses_non_integer_or_below_one_counts_at_the_channel() {
    // The channel is the authority for the integer >= 1 rule (the command's own
    // check mirrors it but is unreachable through a validated store).
    for refused in [0.0, 0.5, -1.0] {
        assert!(
            session_refuses(ToolParameter::ArrayRows, ToolValue::Number(refused)),
            "ArrayRows = {refused} must be refused"
        );
        assert!(
            session_refuses(ToolParameter::ArrayColumns, ToolValue::Number(refused)),
            "ArrayColumns = {refused} must be refused"
        );
        assert!(
            session_refuses(ToolParameter::ArrayItems, ToolValue::Number(refused)),
            "ArrayItems = {refused} must be refused"
        );
    }
}
/// Whether a fresh session refuses a tool-parameter set.
pub(crate) fn session_refuses(parameter: ToolParameter, value: ToolValue) -> bool {
    let mut session = SessionState::new(DocumentId(1), AppMode::Work);
    session.set_tool_parameter(parameter, value).is_err()
}
#[test]
pub(crate) fn array_polar_without_item_rotation_follows_the_declared_placement_rule() {
    // Base point is the selection bounding-box lower-left (0,0); the centre is
    // (0,-10), so the base direction is +y and the radius is 10. With the
    // full-circle default (360) and 4 items, item i sits at 90 + i*90 degrees:
    // (0,0), (-10,-10), (0,-20), (10,-10). The grid total counts the source, so
    // item 0 (the source's own direction) is skipped and 4 - 1 = 3 copies are
    // **translated only** (orientation unchanged).
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayItems, 4.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(0.0, -10.0)),
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 3, "items - 1 = three copies");
    assert_eq!(undo_depth(&app), 1, "one undo step");

    let expected = {
        let mut lines = vec![
            line_at(point(0.0, 0.0), point(2.0, 0.0)), // retained source (item 0)
            line_at(point(-10.0, -10.0), point(-8.0, -10.0)), // item 1
            line_at(point(0.0, -20.0), point(2.0, -20.0)), // item 2
            line_at(point(10.0, -10.0), point(12.0, -10.0)), // item 3
        ];
        lines.sort_by(|a, b| {
            (a.0.x, a.0.y, a.1.x, a.1.y)
                .partial_cmp(&(b.0.x, b.0.y, b.1.x, b.1.y))
                .unwrap()
        });
        lines
    };
    assert!(
        lines_near(&all_lines(&app), &expected),
        "translate-only polar placement (orientation unchanged): {:?}",
        all_lines(&app)
    );
}
#[test]
pub(crate) fn array_polar_with_item_rotation_rotates_each_copy_about_the_centre() {
    // Same centre/base as above, but with rotateItems = true: each copy is rotated
    // about the centre. Item 1 (90 degrees) turns the horizontal line into a
    // **vertical** line at x = -10 from (-10,-10) to (-10,-8).
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayItems, 4.0);
    session
        .set_tool_parameter(ToolParameter::ArrayRotateItems, ToolValue::Flag(true))
        .expect("the rotate flag is admitted");
    execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(0.0, -10.0)),
    )
    .unwrap();
    assert_eq!(entity_count(&app), 4, "source + three copies (4 - 1)");

    let lines = all_lines(&app);
    let vertical = |a: Point3, b: Point3| (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() > 1e-9;
    // The rotated copies at items 1 and 3 are vertical (item 0 is skipped).
    let vertical_copies: Vec<&(Point3, Point3)> =
        lines.iter().filter(|(a, b)| vertical(*a, *b)).collect();
    assert_eq!(vertical_copies.len(), 2, "items 1 and 3 are vertical");
    for (a, b) in vertical_copies {
        assert!((a.x - b.x).abs() < 1e-9, "vertical copy keeps one x");
    }
    assert!(
        lines.iter().any(|(a, b)| {
            (a.x + 10.0).abs() < 1e-9
                && (b.x + 10.0).abs() < 1e-9
                && (((a.y + 10.0).abs() < 1e-9 && (b.y + 8.0).abs() < 1e-9)
                    || ((a.y + 8.0).abs() < 1e-9 && (b.y + 10.0).abs() < 1e-9))
        }),
        "item 1 is the line (-10,-10)-(-10,-8): {lines:?}"
    );
}
/// The ARRAYPOLAR fill/items rule (2026-11-11 completion): the fill angle spans the
/// first and the last item, so the step is `fillAngle / (items - 1)` over a partial
/// fill and `fillAngle / items` over a **full turn** (which closes on itself and
/// must not duplicate the source's own position).
///
/// This replaces the earlier declared rule (`fill / items` for every fill), which
/// diverged from AutoCAD on a partial fill: `180° / 3 items` was `0°/60°/120°` and
/// is now the documented `0°/90°/180°`.
#[test]
pub(crate) fn array_polar_fill_angle_spans_the_first_and_last_item() {
    // Base point = bounding-box lower-left (0,0); centre (-10,0) => base direction
    // +x, radius 10. The copies are translate-only (rotateItems defaults off).
    //
    // items = 3, fillAngle = 180: step = 180 / (3 - 1) = 90 => 0°, 90°, 180°.
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayItems, 3.0);
    set_number(&mut session, ToolParameter::ArrayFillAngle, 180.0);
    execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(-10.0, 0.0)),
    )
    .unwrap();

    // A translate-only copy at `degrees` from +x: its start is the target point and
    // its end is the same shifted by the source's (2,0) extent.
    let copy = |degrees: f64| {
        let angle = degrees.to_radians();
        let start = point(-10.0 + 10.0 * angle.cos(), 10.0 * angle.sin());
        line_at(start, point(start.x + 2.0, start.y))
    };
    let expected = {
        let mut lines = vec![
            line_at(point(0.0, 0.0), point(2.0, 0.0)), // retained source (item 0)
            copy(90.0),                                // item 1: 1 * 180 / 2
            copy(180.0),                               // item 2: 2 * 180 / 2
        ];
        lines.sort_by(|a, b| {
            (a.0.x, a.0.y, a.1.x, a.1.y)
                .partial_cmp(&(b.0.x, b.0.y, b.1.x, b.1.y))
                .unwrap()
        });
        lines
    };
    assert!(
        lines_near(&all_lines(&app), &expected),
        "a partial fill spans first-to-last (0°/90°/180°): {:?}",
        all_lines(&app)
    );
    // The last item lands at the fill angle: no copy sits at 60° (the old rule) and
    // no copy is missing at 90°.
    assert!(
        all_lines(&app)
            .iter()
            .any(|(s, _)| (s.x + 10.0).abs() < 1e-9 && (s.y - 10.0).abs() < 1e-9),
        "an item sits at 90° (the fill is divided by items - 1)"
    );
    assert!(
        !all_lines(&app)
            .iter()
            .any(|(s, _)| (s.x + 5.0).abs() < 1e-6 && (s.y - 8.660_254).abs() < 1e-6),
        "no copy sits at 60°"
    );

    // Full circle (the declared default): fillAngle = 360, items = 4 =>
    // 0°, 90°, 180°, 270° (360 / 4, because a full turn closes on itself).
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayItems, 4.0);
    set_number(&mut session, ToolParameter::ArrayFillAngle, 360.0);
    execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(-10.0, 0.0)),
    )
    .unwrap();
    let expected = {
        let mut lines = vec![
            line_at(point(0.0, 0.0), point(2.0, 0.0)), // item 0
            copy(90.0),
            copy(180.0),
            copy(270.0),
        ];
        lines.sort_by(|a, b| {
            (a.0.x, a.0.y, a.1.x, a.1.y)
                .partial_cmp(&(b.0.x, b.0.y, b.1.x, b.1.y))
                .unwrap()
        });
        lines
    };
    assert!(
        lines_near(&all_lines(&app), &expected),
        "full circle: 0°/90°/180°/270° (360/4): {:?}",
        all_lines(&app)
    );
}
#[test]
pub(crate) fn array_polar_two_item_partial_fill_places_the_second_item_on_the_fill_angle() {
    // items = 2 over a 90° fill: the single copy sits exactly on the fill angle
    // (90 / (2 - 1) = 90°), which is the clearest witness of the first-to-last rule.
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayItems, 2.0);
    set_number(&mut session, ToolParameter::ArrayFillAngle, 90.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(-10.0, 0.0)),
    )
    .unwrap();
    assert_eq!(outcome.objects.len(), 1, "items - 1 = one copy");
    let expected = {
        let mut lines = vec![
            line_at(point(0.0, 0.0), point(2.0, 0.0)),
            line_at(point(-10.0, 10.0), point(-8.0, 10.0)),
        ];
        lines.sort_by(|a, b| {
            (a.0.x, a.0.y, a.1.x, a.1.y)
                .partial_cmp(&(b.0.x, b.0.y, b.1.x, b.1.y))
                .unwrap()
        });
        lines
    };
    assert!(
        lines_near(&all_lines(&app), &expected),
        "the second of two items sits on the fill angle: {:?}",
        all_lines(&app)
    );
}
#[test]
pub(crate) fn array_polar_negative_fill_angle_walks_the_other_way_with_the_same_step() {
    // -90° over 2 items: one copy at -90° (below the base direction), same
    // first-to-last step, mirrored direction.
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayItems, 2.0);
    set_number(&mut session, ToolParameter::ArrayFillAngle, -90.0);
    execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(-10.0, 0.0)),
    )
    .unwrap();
    assert!(
        all_lines(&app).iter().any(|(s, e)| {
            (s.x + 10.0).abs() < 1e-9
                && (s.y + 10.0).abs() < 1e-9
                && (e.x + 8.0).abs() < 1e-9
                && (e.y + 10.0).abs() < 1e-9
        }),
        "the copy sits at -90°: {:?}",
        all_lines(&app)
    );
    assert_eq!(entity_count(&app), 2, "source + one copy");
}
#[test]
pub(crate) fn array_polar_single_item_produces_no_copies_with_an_explicit_diagnostic() {
    // `items` counts the source object, so a 1-item array inserts nothing and
    // leaves the source in place. 0 is a result, reported explicitly.
    let (mut app, mut session) = one_line_app();
    // ArrayItems defaults to 1.
    let before = revision(&app);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(0.0, -10.0)),
    )
    .unwrap();
    assert_eq!(
        outcome.objects.len(),
        0,
        "a 1-item array produces no copies"
    );
    assert!(outcome.changes.is_none(), "no transaction is opened");
    assert_eq!(revision(&app), before, "nothing is written");
    assert_eq!(entity_count(&app), 1, "the source is retained");
    assert_eq!(undo_depth(&app), 0, "no history entry");
    let diagnostic = outcome
        .diagnostics
        .iter()
        .find(|diagnostic| diagnostic.code == "drawing.arraypolar")
        .expect("a no-copy array reports a diagnostic");
    assert!(
        diagnostic.message.contains("0 copies"),
        "{}",
        diagnostic.message
    );
}
#[test]
pub(crate) fn array_polar_refuses_a_degenerate_centre() {
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayItems, 4.0);
    let before = revision(&app);
    // A centre coincident with the base point (0,0) has no direction.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(0.0, 0.0)),
    )
    .expect_err("a degenerate centre is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 1);
    assert_eq!(undo_depth(&app), 0);

    // A non-finite centre is refused too.
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(f64::NAN, 0.0)),
    )
    .expect_err("a non-finite centre is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");
}
#[test]
pub(crate) fn array_polar_refuses_an_empty_selection_and_an_untransformable_source() {
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayItems, 3.0);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(Vec::new(), point(0.0, -10.0)),
    )
    .expect_err("an empty selection is refused");
    assert!(matches!(error, CadError::InvalidInput(_)), "{error:?}");

    // Opaque cannot be rotated about the centre.
    let (mut app, mut session) = line_and_opaque_app();
    set_number(&mut session, ToolParameter::ArrayItems, 3.0);
    session
        .set_tool_parameter(ToolParameter::ArrayRotateItems, ToolValue::Flag(true))
        .expect("the rotate flag is admitted");
    let before = revision(&app);
    let error = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1), ref_of(2)], point(0.0, -10.0)),
    )
    .expect_err("an untransformable source refuses the whole command");
    assert!(matches!(error, CadError::Unsupported(_)), "{error:?}");
    assert_eq!(revision(&app), before);
    assert_eq!(entity_count(&app), 2);
}
#[test]
pub(crate) fn array_polar_fill_angle_and_item_refusals_are_the_channel_contract() {
    // The channel accepts `0 < |angle| <= 360` (so the full-circle default 360 is
    // re-settable) and refuses 0, anything beyond a single turn, and a fractional
    // item count.
    for refused in [0.0, 360.5, 720.0, -720.0, -360.5] {
        assert!(
            session_refuses(ToolParameter::ArrayFillAngle, ToolValue::Number(refused)),
            "ArrayFillAngle = {refused} must be refused by the channel"
        );
    }
    for accepted in [360.0, -360.0, 180.0] {
        assert!(
            !session_refuses(ToolParameter::ArrayFillAngle, ToolValue::Number(accepted)),
            "ArrayFillAngle = {accepted} must be accepted (0 < |angle| <= 360)"
        );
    }
    for refused in [0.0, 0.5, -1.0] {
        assert!(
            session_refuses(ToolParameter::ArrayItems, ToolValue::Number(refused)),
            "ArrayItems = {refused} must be refused"
        );
    }
    // The default 360 (full circle) is accepted by the command; 4 items produce
    // 4 - 1 = 3 copies.
    let (mut app, mut session) = one_line_app();
    set_number(&mut session, ToolParameter::ArrayItems, 4.0);
    let outcome = execute(
        &mut app,
        &mut session,
        CommandId::ArrayPolar,
        array_polar_payload(vec![ref_of(1)], point(0.0, -10.0)),
    )
    .expect("the full-circle default is a valid ARRAYPOLAR");
    assert_eq!(outcome.objects.len(), 3);
}
