#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn grip_hit_planar_tie_goes_to_the_first_candidate_in_input_order() {
    let left = ent(11, SemanticGeometry::Point(p3(-2.0, 0.0, 0.0)));
    let right = ent(12, SemanticGeometry::Point(p3(2.0, 0.0, 0.0)));
    let hit = grip_hit_planar([left.clone(), right.clone()].iter(), p3(0.0, 0.0, 0.0), 5.0)
        .expect("a hit");
    assert_eq!(hit.id, grip_id(11, GripKind::Point, 0), "first entity wins");
    let hit = grip_hit_planar([right, left].iter(), p3(0.0, 0.0, 0.0), 5.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(12, GripKind::Point, 0),
        "input order decides, not entity id"
    );

    // Within one LINE the candidates are `start` (0), `end` (1) and the midpoint
    // (2). At a quarter of the line the query is exactly equidistant from
    // `start` and the midpoint: the earlier grip of the list (index 0) wins,
    // exactly like the 3D rule.
    let line = ent(13, line(0.0, 0.0, 2.0, 0.0));
    let hit = grip_hit_planar([line.clone()].iter(), p3(0.5, 0.0, 0.0), 5.0).expect("a hit");
    assert_eq!(
        hit.id,
        grip_id(13, GripKind::Endpoint, 0),
        "start wins the exact tie with the midpoint (lower index)"
    );
    // At the exact midpoint the midpoint grip is strictly closer.
    let hit = grip_hit_planar([line].iter(), p3(1.0, 0.0, 0.0), 5.0).expect("a hit");
    assert_eq!(hit.id, grip_id(13, GripKind::Midpoint, 2));
}

// ---------------------------------------------------------------------------
// 4. Applying a drag
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn apply_grip_moves_only_the_dragged_line_endpoint() {
    let original = line(1.0, 2.0, 10.0, 20.0);
    let (start, end) = (p3(1.0, 2.0, 0.0), p3(10.0, 20.0, 0.0));

    let dragged = apply_grip(
        &original,
        &grip_id(7, GripKind::Endpoint, 0),
        p3(-5.5, 7.25, 3.0),
    )
    .expect("dragging the start endpoint is supported");
    match dragged {
        SemanticGeometry::Line {
            start: new_start,
            end: new_end,
        } => {
            assert_bits_eq(new_start, p3(-5.5, 7.25, 3.0), "the dragged endpoint");
            assert_bits_eq(new_end, end, "the other endpoint");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }

    let dragged = apply_grip(
        &original,
        &grip_id(7, GripKind::Endpoint, 1),
        p3(40.0, -1.0, 2.5),
    )
    .expect("dragging the end endpoint is supported");
    match dragged {
        SemanticGeometry::Line {
            start: new_start,
            end: new_end,
        } => {
            assert_bits_eq(new_start, start, "the other endpoint");
            assert_bits_eq(new_end, p3(40.0, -1.0, 2.5), "the dragged endpoint");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
}
#[test]
pub(crate) fn apply_grip_translates_the_whole_line_from_its_midpoint() {
    // Exact binary literals, so "moved by exactly the delta", "same length" and
    // "still parallel" are exact comparisons rather than tolerances.
    let original = line(0.0, 0.0, 10.0, 0.0);
    let dragged = apply_grip(
        &original,
        &grip_id(7, GripKind::Midpoint, 2),
        p3(6.0, 3.0, 0.0),
    )
    .expect("dragging the midpoint translates the line");
    match dragged {
        SemanticGeometry::Line { start, end } => {
            // The midpoint was (5, 0, 0), so delta = (1, 3, 0) for BOTH ends.
            assert_bits_eq(start, p3(1.0, 3.0, 0.0), "start moves by the delta");
            assert_bits_eq(end, p3(11.0, 3.0, 0.0), "end moves by the same delta");
            assert_bits_eq(
                midpoint_of(start, end),
                p3(6.0, 3.0, 0.0),
                "the new midpoint is exactly the drag target",
            );
            assert_eq!(len3(sub3(end, start)), 10.0, "length unchanged");
            assert_eq!(end.y - start.y, 0.0, "still parallel to the x axis");
            assert_eq!(end.z - start.z, 0.0, "still planar in z");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_midpoint_drag_keeps_a_diagonal_line_parallel_and_the_same_length() {
    // Values that survive no decimal round-trip, dragged by a delta that is not
    // axis-aligned: the direction vector and the length must be preserved.
    let start = p3(1.0 / 3.0, -2.0 / 7.0, 0.25);
    let end = p3(11.0 / 7.0, 5.0 / 3.0, -1.5);
    let original = SemanticGeometry::Line { start, end };
    let from = midpoint_of(start, end);
    let to = p3(from.x + 7.5, from.y - 4.25, from.z + 2.0);

    let dragged = apply_grip(&original, &grip_id(7, GripKind::Midpoint, 2), to)
        .expect("a midpoint drag translates the line");
    match dragged {
        SemanticGeometry::Line {
            start: new_start,
            end: new_end,
        } => {
            let close = |actual: Point3, expected: Point3, what: &str| {
                for (axis, (a, e)) in [
                    ("x", (actual.x, expected.x)),
                    ("y", (actual.y, expected.y)),
                    ("z", (actual.z, expected.z)),
                ] {
                    assert!(
                        (a - e).abs() < 1e-12,
                        "{what}: {axis} is {a} but expected {e}"
                    );
                }
            };
            close(
                midpoint_of(new_start, new_end),
                to,
                "the translated midpoint follows the target",
            );
            let before = sub3(end, start);
            let after = sub3(new_end, new_start);
            close(after, before, "the direction vector is unchanged");
            assert!(
                (len3(after) - len3(before)).abs() < 1e-12,
                "the length is unchanged: {} vs {}",
                len3(after),
                len3(before)
            );
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
}
#[test]
pub(crate) fn apply_grip_moves_the_point_position() {
    let original = SemanticGeometry::Point(p3(1.0, 2.0, 3.0));
    let dragged = apply_grip(
        &original,
        &grip_id(9, GripKind::Point, 0),
        p3(4.0, 5.0, 6.0),
    )
    .expect("dragging a POINT is supported");
    match dragged {
        SemanticGeometry::Point(position) => {
            assert_bits_eq(position, p3(4.0, 5.0, 6.0), "position")
        }
        other => panic!("expected a POINT, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// 5. Refusals, each with its documented reason
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn apply_grip_refuses_a_point_grip_on_a_line() {
    // The id kind does not match the geometry's grip model: stale, not a
    // silent reinterpretation as `start`.
    let error = apply_grip(
        &line(0.0, 0.0, 10.0, 0.0),
        &grip_id(7, GripKind::Point, 0),
        p3(1.0, 1.0, 0.0),
    )
    .expect_err("a LINE has no Point grip");
    assert_reason(error, REASON_STALE_HANDLE);
}
#[test]
pub(crate) fn apply_grip_refuses_an_endpoint_grip_on_a_point_entity() {
    let error = apply_grip(
        &SemanticGeometry::Point(p3(1.0, 2.0, 0.0)),
        &grip_id(9, GripKind::Endpoint, 0),
        p3(4.0, 5.0, 0.0),
    )
    .expect_err("a POINT has no Endpoint grip");
    assert_reason(error, REASON_STALE_HANDLE);
}
#[test]
pub(crate) fn apply_grip_refuses_an_out_of_range_index() {
    // LINE: only 0 and 1 exist for endpoints (`2` is the midpoint's index, but
    // it belongs to a different kind, so an `Endpoint` at 2 is still stale).
    for index in [2u8, 7, u8::MAX] {
        let error = apply_grip(
            &line(0.0, 0.0, 10.0, 0.0),
            &grip_id(7, GripKind::Endpoint, index),
            p3(1.0, 1.0, 0.0),
        )
        .expect_err("a LINE endpoint index above 1 does not exist");
        assert_reason(error, REASON_STALE_HANDLE);
    }
    // LINE midpoint: exactly index 2.
    for index in [0u8, 1, 3, u8::MAX] {
        let error = apply_grip(
            &line(0.0, 0.0, 10.0, 0.0),
            &grip_id(7, GripKind::Midpoint, index),
            p3(1.0, 1.0, 0.0),
        )
        .expect_err("a LINE has exactly one midpoint grip, at index 2");
        assert_reason(error, REASON_STALE_HANDLE);
    }
    // POINT: only 0 exists.
    let error = apply_grip(
        &SemanticGeometry::Point(p3(1.0, 2.0, 0.0)),
        &grip_id(9, GripKind::Point, 1),
        p3(4.0, 5.0, 0.0),
    )
    .expect_err("a POINT index above 0 does not exist");
    assert_reason(error, REASON_STALE_HANDLE);
}
#[test]
pub(crate) fn apply_grip_refuses_zero_displacement() {
    // The target equals the current handle position exactly → nothing to write,
    // so the command must skip the transaction (no empty undo entry).
    let error = apply_grip(
        &line(0.0, 0.0, 10.0, 0.0),
        &grip_id(7, GripKind::Endpoint, 0),
        p3(0.0, 0.0, 0.0),
    )
    .expect_err("a zero displacement is refused, not an Ok no-op");
    assert_reason(error, REASON_ZERO_DISPLACEMENT);

    // The same for the line midpoint, whose handle is the computed midpoint.
    let error = apply_grip(
        &line(0.0, 0.0, 10.0, 0.0),
        &grip_id(7, GripKind::Midpoint, 2),
        p3(5.0, 0.0, 0.0),
    )
    .expect_err("a midpoint drag onto its own handle is nothing to write");
    assert_reason(error, REASON_ZERO_DISPLACEMENT);

    let error = apply_grip(
        &SemanticGeometry::Point(p3(1.0, 2.0, 3.0)),
        &grip_id(9, GripKind::Point, 0),
        p3(1.0, 2.0, 3.0),
    )
    .expect_err("a zero displacement is refused for a POINT too");
    assert_reason(error, REASON_ZERO_DISPLACEMENT);
}
#[test]
pub(crate) fn apply_grip_refuses_a_kind_with_no_grip_model() {
    // A MULTILEADER exposes no handle at all (its annotation text is not addressed
    // through a text insertion-point handle here), so any id naming one is the kind
    // refusal — even though the kind/index would also be "stale" against it.
    // (`SPLINE` used to be this fixture, then `INSERT`; both now have handles.)
    let error = apply_grip(
        &multi_leader(),
        &grip_id(1, GripKind::Endpoint, 0),
        p3(6.0, 0.0, 0.0),
    )
    .expect_err("a MULTILEADER exposes no grip model");
    assert_reason(error.clone(), REASON_UNSUPPORTED_KIND);
    assert!(
        reason(error).contains("AcDbMultiLeader"),
        "the refusal names the DXF class"
    );
}
#[test]
pub(crate) fn apply_grip_refuses_a_non_finite_target() {
    for target in [
        p3(f64::NAN, 0.0, 0.0),
        p3(0.0, f64::INFINITY, 0.0),
        p3(0.0, 0.0, f64::NEG_INFINITY),
    ] {
        let error = apply_grip(
            &line(0.0, 0.0, 10.0, 0.0),
            &grip_id(7, GripKind::Endpoint, 1),
            target,
        )
        .expect_err("a non-finite target is refused instead of stored");
        assert_reason(error, REASON_NON_FINITE_TARGET);
    }
}

// ---------------------------------------------------------------------------
// 6. Reported positions are the geometry's own values (no rounding drift)
// ---------------------------------------------------------------------------
#[test]
pub(crate) fn grip_positions_match_the_geometry_without_rounding_drift() {
    // Values that no decimal round-trip would preserve.
    let start = p3(1.0 / 3.0, -2.0 / 7.0, 0.1);
    let end = p3(1e-9, 123_456.789_012_345, -0.0);
    let entity = ent(21, SemanticGeometry::Line { start, end });
    let grips = grips_for_entity(&entity);
    assert_eq!(grips.len(), 3);
    assert_bits_eq(grips[0].position, start, "grip 0 position");
    assert_bits_eq(grips[1].position, end, "grip 1 position");
    assert_bits_eq(
        grips[2].position,
        midpoint_of(start, end),
        "grip 2 is the exact midpoint of the stored endpoints",
    );

    // A drag of one endpoint reports the untouched handle at exactly the other
    // grip's stored position.
    let dragged = apply_grip(&entity.geometry, &grips[1].id, p3(7.5, 8.5, 9.5)).expect("drag");
    match dragged {
        SemanticGeometry::Line {
            start: new_start, ..
        } => assert_bits_eq(new_start, grips[0].position, "untouched endpoint"),
        other => panic!("expected a LINE, got {other:?}"),
    }

    // The same for a POINT whose coordinates survive no round-trip.
    let position = p3(0.300_000_000_000_000_04, -1.0 / 9.0, 2.0 / 3.0);
    let point = ent(22, SemanticGeometry::Point(position));
    let point_grips = grips_for_entity(&point);
    assert_bits_eq(point_grips[0].position, position, "the POINT grip position");
}
