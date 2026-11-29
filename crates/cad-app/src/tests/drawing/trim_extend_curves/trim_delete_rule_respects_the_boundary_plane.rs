#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn trim_delete_rule_respects_the_boundary_plane() {
    // A closed square lifted 45 degrees about +x. Its XY projection is the
    // rectangle 0..10 x 0..7.07, so a flat XY ray cast would believe a line at
    // z = 0 / y = 2 is inside; it is 1.41 world units off the boundary plane and
    // never touches it, so it must be refused instead of deleted.
    let tilted = || SemanticGeometry::Polyline {
        points: vec![
            p3(0.0, 0.0, 0.0),
            p3(10.0, 0.0, 0.0),
            p3(10.0, 7.071_067_8, 7.071_067_8),
            p3(0.0, 7.071_067_8, 7.071_067_8),
        ],
        bulges: vec![0.0, 0.0, 0.0, 0.0],
        closed: true,
        width: 0.0,
    };

    let mut app = app_of(vec![
        line(1, p3(3.0, 2.0, 0.0), p3(4.0, 2.0, 0.0), 0),
        ent(2, tilted(), 1),
    ]);
    let before = snapshot(&app);
    let err = trim(&mut app, 1, &[2], p3(3.5, 2.0, 0.0)).unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert!(err.to_string().contains("no intersection"), "{err:?}");
    assert_eq!(
        snapshot(&app),
        before,
        "the off-plane target must not be deleted"
    );

    // In the boundary's own plane (y = z) the same projected position *is* inside,
    // so the delete rule still fires: the test is the plane, not a blanket refusal
    // of tilted boundaries.
    let mut app = app_of(vec![
        line(1, p3(3.0, 2.0, 2.0), p3(4.0, 2.0, 2.0), 0),
        ent(2, tilted(), 1),
    ]);
    trim(&mut app, 1, &[2], p3(3.5, 2.0, 2.0)).unwrap();
    assert!(
        app.workspace.documents[&DocumentId(1)]
            .drawing
            .entity(EntityId(1))
            .is_none(),
        "an in-plane contained target is removed"
    );
}
#[test]
pub(crate) fn trim_line_uses_the_pick_projection_well_beyond_the_world_tolerance() {
    // The host resolves the target with its pickbox and passes the raw click, so a
    // click 5 units off the line (orders of magnitude beyond the world tolerance)
    // is still a pick of it: the perpendicular projection decides which half.
    let mut app = app_of(vec![
        line(1, point(0.0, 0.0), point(10.0, 0.0), 0),
        circle(2, point(5.0, 0.0), 2.0, 1),
    ]);
    let outcome = trim(&mut app, 1, &[2], point(8.0, 5.0)).unwrap();
    assert_eq!(outcome.diagnostics[0].code, "drawing.trim");
    let (start, end) = expect_line(&app, 1);
    assert!(
        near(start.x, 7.0),
        "the picked (right) half survives: {start:?}"
    );
    assert!(near(end.x, 10.0), "{end:?}");
    assert_eq!(undo_depth(&app), 1);

    // The mirror pick below the line keeps the left half: the projection, not the
    // click's distance, decides.
    let mut app = app_of(vec![
        line(1, point(0.0, 0.0), point(10.0, 0.0), 0),
        circle(2, point(5.0, 0.0), 2.0, 1),
    ]);
    trim(&mut app, 1, &[2], point(2.0, -5.0)).unwrap();
    let (start, end) = expect_line(&app, 1);
    assert!(near(start.x, 0.0), "{start:?}");
    assert!(near(end.x, 3.0), "the picked (left) half survives: {end:?}");
}
#[test]
pub(crate) fn trim_arc_uses_the_pick_radial_projection_at_a_wrong_radius() {
    // Upper half circle centre (0,0) r 5 cut at angle PI/2 by the vertical line.
    // The pick sits at radius 13 (a radius 8 off the target), so only the radial
    // projection can place it: each side of the cut keeps its own piece.
    for (pick_angle, expected_start) in [(PI / 4.0, 0.0), (3.0 * PI / 4.0, PI / 2.0)] {
        let mut app = app_of(vec![
            arc(1, point(0.0, 0.0), 5.0, 0.0, PI, 0),
            line(2, point(0.0, -10.0), point(0.0, 10.0), 1),
        ]);
        trim(&mut app, 1, &[2], at(13.0, pick_angle)).unwrap();
        let (center, radius, start, sweep) = expect_arc(&app, 1);
        assert_eq!(center, point(0.0, 0.0));
        assert!(near(radius, 5.0), "the radius must stay 5: {radius}");
        assert!(angle_near(start, expected_start), "start {start}");
        assert!(near(sweep, PI / 2.0), "sweep {sweep}");
    }
}
#[test]
pub(crate) fn trim_reports_the_sampled_approximation_for_a_non_analytic_pair() {
    // ARC x ELLIPSE has no analytic arm in the engine, so the cut point comes from
    // its sampled fallback. The command must say so instead of implying an exact
    // cut; the numbers below are deliberately loose because the cut is an estimate.
    let mut app = app_of(vec![
        arc(1, point(0.0, 0.0), 5.0, 0.0, PI, 0),
        ent(
            2,
            SemanticGeometry::Ellipse {
                center: point(0.0, 0.0),
                normal: p3(0.0, 0.0, 1.0),
                major_axis: p3(8.0, 0.0, 0.0),
                ratio: 0.5,
                start: 0.0,
                sweep: TAU,
            },
            1,
        ),
    ]);
    let outcome = trim(&mut app, 1, &[2], point(0.0, 5.0)).unwrap();
    assert_eq!(outcome.diagnostics[0].code, "drawing.trim");
    assert_eq!(
        outcome.diagnostics.len(),
        2,
        "one success diagnostic plus one approximation note: {:?}",
        outcome.diagnostics
    );
    let note = &outcome.diagnostics[1];
    assert_eq!(note.code, "drawing.trim");
    assert!(
        note.message.contains("sampled intersection approximation"),
        "{:?}",
        note.message
    );
    assert!(
        note.message.contains("AcDbEllipse"),
        "the note names the approximated boundary: {:?}",
        note.message
    );
    let (_, _, start, sweep) = expect_arc(&app, 1);
    assert!(start > 0.7 && start < 0.9, "approximate start {start}");
    assert!(sweep > 1.35 && sweep < 1.70, "approximate sweep {sweep}");
}
