#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn stretch_regression_line_polyline_and_circle_behaviour_is_unchanged() {
    // LINE: only the in-window endpoint moves.
    let (mut app, mut session) = build(vec![ent(
        1,
        SemanticGeometry::Line {
            start: point(0.0, 0.0),
            end: point(10.0, 0.0),
        },
        0,
    )]);
    stretch(
        &mut app,
        &mut session,
        window(point(-1.0, -1.0), point(2.0, 1.0)),
        point(0.0, 0.0),
        point(0.0, 5.0),
    )
    .unwrap();
    let (start, end) = linear_of(&app, 1);
    assert_eq!(start, point(0.0, 5.0));
    assert_eq!(end, point(10.0, 0.0), "the outside endpoint is put");

    // Bulge POLYLINE: in-window vertices move, the stored bulges are preserved.
    let (mut app, mut session) = build(vec![ent(
        1,
        SemanticGeometry::Polyline {
            points: vec![point(0.0, 3.0), point(4.0, 3.0), point(8.0, 0.0)],
            bulges: vec![0.5, 0.0, 0.0],
            closed: false,
            width: 0.0,
        },
        0,
    )]);
    stretch(
        &mut app,
        &mut session,
        window(point(-1.0, 2.0), point(5.0, 4.0)),
        point(0.0, 0.0),
        point(0.0, -3.0),
    )
    .unwrap();
    let (points, bulges, closed) = polyline_of(&app, 1);
    assert_eq!(
        points,
        vec![point(0.0, 0.0), point(4.0, 0.0), point(8.0, 0.0)]
    );
    assert_eq!(bulges, vec![0.5, 0.0, 0.0]);
    assert!(!closed);

    // CIRCLE: still move-only. Here the window crosses the circle but its centre
    // is outside, so nothing is written and the named reason is reported.
    let circle = SemanticGeometry::Circle {
        center: point(5.0, 5.0),
        normal: p3(0.0, 0.0, 1.0),
        radius: 3.0,
    };
    let (mut app, mut session) = build(vec![ent(1, circle.clone(), 0)]);
    let before = revision(&app);
    let outcome = stretch(
        &mut app,
        &mut session,
        window(point(0.0, 0.0), point(4.0, 4.0)),
        point(0.0, 0.0),
        point(1.0, 1.0),
    )
    .unwrap();
    assert!(outcome.changes.is_none());
    assert_eq!(revision(&app), before);
    let (center, radius) = circle_of(&app, 1);
    assert_eq!(center, point(5.0, 5.0));
    assert_eq!(radius, 3.0);
    assert_eq!(geometry_of(&app, 1), circle);
    assert!(
        has_code(&outcome, "drawing.stretch.circle_center_outside"),
        "{:?}",
        outcome.diagnostics
    );
}
