#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn arc_total_mode_reads_the_amount_as_an_included_angle_in_degrees() {
    let source = curve_entity(
        1,
        LayerId(0),
        arc_geometry(point(0.0, 0.0), 2.0, 0.0, 1.0),
        "AcDbArc",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_mode_value(&mut session, TOTAL, 90.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("90° is the new included angle");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Arc { sweep, .. } => {
            assert!(near(*sweep, std::f64::consts::FRAC_PI_2), "{sweep}");
        }
        other => panic!("expected an ARC, got {other:?}"),
    }
}
#[test]
pub(crate) fn percent_mode_on_an_arc_scales_the_sweep() {
    let source = curve_entity(
        1,
        LayerId(0),
        arc_geometry(point(0.0, 0.0), 2.0, 0.0, 1.0),
        "AcDbArc",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    set_mode_value(&mut session, PERCENT, 50.0);
    lengthen(&mut app, &mut session, vec![ref_of(1)]).expect("50% of length 2 is 1");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Arc { radius, sweep, .. } => {
            assert!(near(*radius, 2.0));
            assert!(near(*sweep, 0.5), "{sweep}");
        }
        other => panic!("expected an ARC, got {other:?}"),
    }
}
#[test]
pub(crate) fn a_mode_that_leaves_the_curve_at_the_same_length_is_unchanged() {
    for (label, mode, value) in [
        ("percent 100", PERCENT, 100.0),
        ("total equal to the current length", TOTAL, 5.0),
    ] {
        let (mut app, mut session) = app_with(vec![line_source()]);
        set_mode_value(&mut session, mode, value);
        let before = revision(&app);
        let outcome = lengthen(&mut app, &mut session, vec![ref_of(1)]).expect(label);
        assert!(outcome.changes.is_none(), "{label}: no ChangeSet");
        assert_eq!(outcome.diagnostics[0].code, "lengthen.unchanged", "{label}");
        assert_eq!(revision(&app), before, "{label}: no revision bump");
        assert_eq!(undo_depth(&app), 0, "{label}: no undo entry");
    }
}
#[test]
pub(crate) fn dynamic_mode_moves_the_end_nearest_the_new_point() {
    // The new point (12,3) projects onto (12,0), which is beyond the end, so the
    // end moves and the line becomes 0..12.
    let (mut app, mut session) = app_with(vec![line_source()]);
    lengthen_dynamic(&mut app, &mut session, 1, point(5.0, 0.0), point(12.0, 3.0))
        .expect("the dynamic end lengthens the line");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start.x, 0.0) && near(start.y, 0.0));
            assert!(near(end.x, 12.0) && near(end.y, 0.0), "{end:?}");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn dynamic_mode_can_move_the_start_when_the_new_point_is_near_it() {
    let (mut app, mut session) = app_with(vec![line_source()]);
    lengthen_dynamic(&mut app, &mut session, 1, point(5.0, 0.0), point(-2.0, 1.0))
        .expect("the nearer end is the start");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start.x, -2.0) && near(start.y, 0.0), "{start:?}");
            assert!(near(end.x, 5.0), "{end:?}");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    assert!(near(geometry_length(&entity(&app, 1).geometry), 7.0));
}
#[test]
pub(crate) fn dynamic_mode_on_an_arc_projects_the_new_end_radially() {
    let source = curve_entity(
        1,
        LayerId(0),
        arc_geometry(point(0.0, 0.0), 5.0, 0.0, std::f64::consts::FRAC_PI_2),
        "AcDbArc",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let angle = 0.75 * std::f64::consts::PI;
    lengthen_dynamic(
        &mut app,
        &mut session,
        1,
        point(5.0, 0.0),
        point(5.0 * angle.cos(), 5.0 * angle.sin()),
    )
    .expect("the dynamic arc end is projected");
    match &entity(&app, 1).geometry {
        SemanticGeometry::Arc { sweep, .. } => assert!(near(*sweep, angle), "{sweep}"),
        other => panic!("expected an ARC, got {other:?}"),
    }
}
#[test]
pub(crate) fn dynamic_mode_unchanged_and_projection_failures_are_named() {
    let (mut app, mut session) = app_with(vec![line_source()]);
    let before = revision(&app);
    let outcome = lengthen_dynamic(&mut app, &mut session, 1, point(2.5, 0.0), point(5.0, 1.0))
        .expect("the picked end is already there");
    assert!(outcome.changes.is_none());
    assert_eq!(outcome.diagnostics[0].code, "lengthen.unchanged");
    assert_eq!(revision(&app), before);

    let source = curve_entity(
        1,
        LayerId(0),
        arc_geometry(point(0.0, 0.0), 5.0, 0.0, 1.0),
        "AcDbArc",
        0,
    );
    let (mut app, mut session) = app_with(vec![source]);
    let error = lengthen_dynamic(&mut app, &mut session, 1, point(5.0, 0.0), point(0.0, 0.0))
        .expect_err("the centre has no radial projection");
    assert_invalid(error, "lengthen.projection_failed");
    assert_eq!(undo_depth(&app), 0);
}
