#![allow(unused_imports, unused_macros)]
use super::*;

#[test]
pub(crate) fn trim_spline_target_expands_the_stored_shorthands_and_keeps_the_interior_knot() {
    // `knots: []` is the clamped-uniform shorthand `[0,0,0,0.5,1,1,1]`; the
    // boundary x = 4 cuts the first segment, so the kept piece [t, 1] must still
    // carry the source's interior knot 0.5 — a refit would not.
    let mut app = app_of(vec![
        shorthand_spline(1, 0),
        line(2, point(4.0, -10.0), point(4.0, 10.0), 1),
    ]);
    trim(&mut app, 1, &[2], point(9.0, 0.0)).unwrap();

    let (degree, knots, control_points, weights) = expect_spline(&app, 1);
    assert_eq!(degree, 2);
    assert_eq!(
        control_points.len(),
        4,
        "one interior knot remains: {knots:?}"
    );
    assert_eq!(knots.len(), 7);
    assert!(
        knots[0] == knots[1] && knots[1] == knots[2],
        "clamped start: {knots:?}"
    );
    assert!(
        knots[4] == 1.0 && knots[5] == 1.0 && knots[6] == 1.0,
        "clamped end: {knots:?}"
    );
    assert!(
        (knots[3] - 0.5).abs() <= 1e-15,
        "the source's interior knot is preserved exactly: {knots:?}"
    );
    assert!(weights.iter().all(|weight| *weight == 1.0), "{weights:?}");
    assert!(
        (control_points[0].x - 4.0).abs() <= SAMPLE_TOL,
        "the kept start is the sampled cut at x = 4: {:?}",
        control_points[0]
    );
    assert!(
        control_points[3] == point(9.0, 0.0),
        "the untouched end is bit-exact: {:?}",
        control_points[3]
    );
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn trim_spline_target_without_a_cut_is_refused_without_change() {
    let mut app = app_of(vec![
        quadratic_spline(1, 0),
        line(2, point(0.0, -10.0), point(0.0, 10.0), 1),
    ]);
    let before = snapshot(&app);
    let err = trim(&mut app, 1, &[2], point(5.0, 1.0)).unwrap_err();
    assert!(matches!(err, CadError::InvalidInput(_)), "{err:?}");
    assert!(
        err.to_string().contains("no intersection"),
        "the refusal names the missing intersection: {err:?}"
    );
    assert_eq!(snapshot(&app), before, "a refused trim changes nothing");
    assert_eq!(undo_depth(&app), 0, "a refused trim opens no transaction");
}
#[test]
pub(crate) fn extend_spline_target_grows_along_its_own_end_tangent() {
    // EXTEND no longer refuses a SPLINE target: the picked end grows along its own
    // end tangent as a straight tangent tail (`extend_spline`). The quadratic
    // (2,-2),(5,4),(8,-2) ends at (8,-2) with tangent along (3,-6) ∝ (1,-2), so the
    // ray meets x = 10 exactly at (10, -6), 2√5 away.
    let mut app = app_of(vec![
        quadratic_spline(1, 0),
        line(2, point(10.0, -10.0), point(10.0, 10.0), 1),
    ]);
    let before = snapshot(&app);
    let outcome = extend(&mut app, 1, &[2], point(7.5, -1.0)).unwrap();
    assert_eq!(outcome.diagnostics[0].code, "drawing.extend");
    let (degree, _, control_points, weights) = expect_spline(&app, 1);
    assert_eq!(degree, 2, "the degree is preserved");
    assert_eq!(
        control_points[..3],
        vec![point(2.0, -2.0), point(5.0, 4.0), point(8.0, -2.0)],
        "the original control points are retained"
    );
    assert_eq!(
        weights.to_vec(),
        vec![1.0; control_points.len()],
        "weights preserved"
    );
    let end = control_points.last().expect("non-empty");
    assert!(
        near(end.x, 10.0) && near(end.y, -6.0),
        "the new end is the boundary crossing: {end:?}"
    );
    assert_eq!(undo_depth(&app), 1);
    assert_ne!(snapshot(&app), before, "the extension was written");

    // Mirror check: EXTEND's LINE behaviour is untouched by the SPLINE path.
    let mut app = app_of(vec![
        line(1, point(0.0, 0.0), point(4.0, 0.0), 0),
        line(2, point(7.0, -5.0), point(7.0, 5.0), 1),
    ]);
    extend(&mut app, 1, &[2], point(4.0, 0.0)).unwrap();
    match geometry_of(&app, 1) {
        SemanticGeometry::Line { start, end } => {
            assert!(near(start.x, 0.0), "{start:?}");
            assert!(near(end.x, 7.0), "{end:?}");
        }
        other => panic!("expected a LINE, got {other:?}"),
    }
    assert_eq!(undo_depth(&app), 1);
}
#[test]
pub(crate) fn trim_spline_target_survives_a_second_trim_and_stays_a_spline() {
    // The result of a trim is itself a valid target: trimming the kept piece again
    // must not degrade it to a polyline or change its degree.
    let mut app = app_of(vec![
        quadratic_spline(1, 0),
        line(2, point(5.0, -10.0), point(5.0, 10.0), 1),
        line(3, point(7.0, -10.0), point(7.0, 10.0), 2),
    ]);
    trim(&mut app, 1, &[2], point(6.8, -0.08)).unwrap();
    let (degree, _, _, _) = expect_spline(&app, 1);
    assert_eq!(degree, 2);
    // Trim again with the second boundary (x = 7, on the kept right piece).
    let pick = point(8.0, -2.0);
    trim(&mut app, 1, &[3], pick).unwrap();
    let (degree, knots, control_points, weights) = expect_spline(&app, 1);
    assert_eq!(degree, 2);
    assert_eq!(knots.len(), control_points.len() + degree as usize + 1);
    assert!(weights.iter().all(|weight| *weight == 1.0));
    assert!(
        control_points[0].x > 6.9,
        "the second trim cut near x = 7: {:?}",
        control_points[0]
    );
    assert_eq!(undo_depth(&app), 2, "each trim is its own undo step");
}
#[test]
pub(crate) fn trim_spline_target_between_two_cuts_truncates_both_ends() {
    // The horizontal line y = 0 meets the parabola twice, at t = (1 ∓ 1/√3)/2,
    // i.e. x = 5 ∓ √3. Picking the apex keeps the window between them, so BOTH
    // ends of the result are cut ends of one surgery.
    let mut app = app_of(vec![
        quadratic_spline(1, 0),
        line(2, point(0.0, 0.0), point(10.0, 0.0), 1),
    ]);
    let outcome = trim(&mut app, 1, &[2], point(5.0, 1.0)).unwrap();

    let (degree, knots, control_points, weights) = expect_spline(&app, 1);
    assert_eq!(degree, 2);
    assert_eq!(control_points.len(), 3);
    assert_eq!(knots.len(), 6);
    assert!(
        knots[0] == knots[1] && knots[1] == knots[2],
        "clamped start: {knots:?}"
    );
    assert!(
        knots[3] == knots[4] && knots[4] == knots[5],
        "clamped end: {knots:?}"
    );
    assert!(weights.iter().all(|weight| *weight == 1.0));
    let sqrt3 = 3.0f64.sqrt();
    assert!(
        distance(control_points[0], point(5.0 - sqrt3, 0.0)) <= SAMPLE_TOL,
        "the left cut end is within the sampled bound of 5-√3: {:?}",
        control_points[0]
    );
    assert!(
        distance(control_points[2], point(5.0 + sqrt3, 0.0)) <= SAMPLE_TOL,
        "the right cut end is within the sampled bound of 5+√3: {:?}",
        control_points[2]
    );
    // The kept piece is the middle one: its own apex is still above y = 0.
    let kept =
        cad_geometry::NurbsCurve::new(degree as usize, control_points, knots, weights).unwrap();
    let (t0, t1) = kept.domain();
    assert!(
        kept.evaluate(0.5 * (t0 + t1)).y > 0.9,
        "the apex of the kept window survives"
    );
    assert_eq!(undo_depth(&app), 1);
    assert_eq!(notes(&outcome).len(), 2, "pair note + target note");
}
/// A tiny guard against an accidental `Polyline` fallback anywhere in this module:
/// every fixture above is a SPLINE and no test may observe a POLYLINE.
#[test]
pub(crate) fn no_spline_trim_fixture_produces_a_polyline() {
    let mut app = app_of(vec![
        quadratic_spline(1, 0),
        line(2, point(5.0, -10.0), point(5.0, 10.0), 1),
    ]);
    trim(&mut app, 1, &[2], point(6.8, -0.08)).unwrap();
    assert!(!matches!(
        geometry_of(&app, 1),
        SemanticGeometry::Polyline { .. }
    ));
}
