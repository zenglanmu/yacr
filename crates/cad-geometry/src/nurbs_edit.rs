//! Exact B-spline surgery for sub-curves, plus the point → parameter inverse.
//!
//! TRIM needs two operations on a NURBS curve that no existing module provided:
//! turning a **point** into a parameter, and turning an interval of that
//! parameter space into the **exact** piece of the curve. Neither may degrade the
//! source: a trimmed SPLINE stays a B-spline of the same degree, with the same
//! (rational) weights up to the knot insertion's own arithmetic — never a
//! polyline, never a refit, and never a control point moved to fake an endpoint.
//!
//! # Parameter space
//!
//! Every parameter here is the curve's **raw knot value**
//! (`[knots[degree], knots[n]]`, see [`NurbsCurve::domain`]); it is never
//! normalised to `[0, 1]` and never rescaled. A caller that speaks normalised
//! parameters (the TRIM plan does) converts with the domain returned by
//! [`NurbsCurve::domain`] itself.
//!
//! # Shorthands
//!
//! [`SemanticGeometry::Spline`](cad_domain::SemanticGeometry::Spline) allows two
//! empty vectors, and they mean exactly what the tessellator already implements
//! (`cad_geometry::tessellate_spline`): `knots: []` is the **clamped uniform**
//! knot vector of `clamped_uniform_knots(n, degree)` and `weights: []` is `1.0`
//! per control point. [`expand_spline_source`] expands the same two shorthands and
//! then validates; it never repairs a *non-empty* knot vector or weight list, so a
//! definition that is malformed rather than shorthand is refused by name.
//!
//! # What "exact" means here
//!
//! [`sub_curve`] inserts the two span ends as knots until each has multiplicity
//! `degree + 1` and then truncates the homogeneous control polygon between them.
//! The insertion is Boehm's algorithm applied to the **homogeneous** control
//! points `(w·x, w·y, w·z, w)`, which is what keeps a rational curve exact: the
//! same linear combination acts on the weights, so the projected curve is the
//! same curve. The result is checked against the source at the two ends and the
//! middle ([`SUB_CURVE_SELF_CHECK_RELATIVE`]) before it is returned — a bug in the
//! bookkeeping shows up as an `Invariant` error rather than as a silently
//! different curve.

#![allow(unused_imports, unused_macros)]
use cad_domain::{CadError, CadResult, Point3};

use crate::{clamped_uniform_knots, distance, dot, sub, NurbsCurve, TessellationParams};

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    /// The exact rational quadratic quarter circle used by `nurbs`' own tests.
    fn quarter_circle() -> NurbsCurve {
        NurbsCurve::new(
            2,
            vec![p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)],
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            vec![1.0, std::f64::consts::FRAC_1_SQRT_2, 1.0],
        )
        .unwrap()
    }

    /// The quadratic Bézier of the drawing fixtures, weights all one.
    fn quadratic() -> NurbsCurve {
        NurbsCurve::new(
            2,
            vec![p(2.0, -2.0), p(5.0, 4.0), p(8.0, -2.0)],
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            Vec::new(),
        )
        .unwrap()
    }

    #[test]
    fn sub_curve_of_a_bezier_is_the_exact_half_on_the_requested_span() {
        let c = quadratic();
        let sub = sub_curve(&c, 0.5, 1.0).unwrap();
        assert_eq!(sub.degree, 2);
        // degree + 1 end multiplicities, no interior knot.
        assert_eq!(sub.knots, vec![0.5, 0.5, 0.5, 1.0, 1.0, 1.0]);
        assert_eq!(sub.control_points.len(), 3);
        // de Casteljau at 1/2: the right half is (center, mid(P1,P2), P2).
        let center = p(5.0, 1.0);
        let mid = p(6.5, 1.0);
        assert!(distance(sub.control_points[0], center) < 1e-12);
        assert!(distance(sub.control_points[1], mid) < 1e-12);
        assert!(distance(sub.control_points[2], p(8.0, -2.0)) < 1e-12);
        // A polynomial source stays polynomial: every weight is exactly one.
        assert!(sub.weights.iter().all(|w| *w == 1.0));
    }

    #[test]
    fn sub_curve_of_a_rational_circle_stays_on_the_circle() {
        let c = quarter_circle();
        let sub = sub_curve(&c, 0.35, 0.9).unwrap();
        assert_eq!(sub.degree, 2);
        let rebuilt = NurbsCurve::new(2, sub.control_points, sub.knots, sub.weights).unwrap();
        assert!((rebuilt.domain().0 - 0.35).abs() < 1e-15);
        assert!((rebuilt.domain().1 - 0.9).abs() < 1e-15);
        let mut worst = 0.0f64;
        for index in 0..=200 {
            let parameter = 0.35 + 0.55 * index as f64 / 200.0;
            let point = rebuilt.evaluate(parameter);
            let radius = point.x.hypot(point.y);
            worst = worst.max((radius - 1.0).abs());
            assert!(
                (radius - 1.0).abs() < 1e-12,
                "parameter {parameter} left the unit circle by {}",
                (radius - 1.0).abs()
            );
            assert!(point.x >= -1e-12 && point.y >= -1e-12);
        }
        // Measured on this fixture: worst |P| - 1 over 201 parameters is
        // 3.3e-16, i.e. the knot insertion's own rounding; the bound below keeps
        // a 3x margin while still failing for any surgery mistake (which is
        // O(1e-2) or worse on this curve).
        assert!(worst < 1e-12, "worst radius error {worst:e}");
    }

    #[test]
    fn sub_curve_keeps_the_whole_span_when_asked_for_it() {
        let c = quadratic();
        let sub = sub_curve(&c, 0.0, 1.0).unwrap();
        assert_eq!(sub.control_points, c.control_points());
        assert_eq!(sub.knots, c.knots());
        assert!(sub.weights.iter().all(|w| *w == 1.0));
    }

    #[test]
    fn sub_curve_refuses_an_empty_or_inverted_or_outside_span() {
        let c = quadratic();
        assert!(matches!(
            sub_curve(&c, 0.5, 0.5),
            Err(CadError::InvalidInput(_))
        ));
        assert!(matches!(
            sub_curve(&c, 0.7, 0.2),
            Err(CadError::InvalidInput(_))
        ));
        assert!(matches!(
            sub_curve(&c, -0.1, 0.5),
            Err(CadError::InvalidInput(_))
        ));
        assert!(matches!(
            sub_curve(&c, 0.5, 1.1),
            Err(CadError::InvalidInput(_))
        ));
        assert!(matches!(
            sub_curve(&c, f64::NAN, 1.0),
            Err(CadError::InvalidInput(_))
        ));
    }

    #[test]
    fn sub_curve_restricts_a_non_clamped_curve_to_the_same_geometry() {
        // A degree-2 curve with a **non-clamped** (uniform, open) knot vector: the
        // ends of the domain are not interpolated and the end multiplicities are
        // one, so the surgery has to insert the span ends itself and clamp.
        let c = NurbsCurve::new(
            2,
            vec![
                p(0.0, 0.0),
                p(1.0, 2.0),
                p(3.0, 3.0),
                p(5.0, 2.0),
                p(6.0, 0.0),
            ],
            vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0],
            Vec::new(),
        )
        .unwrap();
        assert_eq!(c.domain(), (2.0, 5.0));
        let sub = sub_curve(&c, 2.5, 4.5).unwrap();
        // Clamped at both ends of the requested span.
        assert_eq!(sub.knots[..3], [2.5, 2.5, 2.5]);
        assert_eq!(sub.knots[sub.knots.len() - 3..], [4.5, 4.5, 4.5]);
        let rebuilt = NurbsCurve::new(2, sub.control_points, sub.knots, sub.weights).unwrap();
        for index in 0..=50 {
            let parameter = 2.5 + 2.0 * index as f64 / 50.0;
            assert!(
                distance(rebuilt.evaluate(parameter), c.evaluate(parameter)) < 1e-12,
                "parameter {parameter} left the source curve"
            );
        }
    }

    #[test]
    fn sub_curve_clamps_the_whole_domain_of_a_non_clamped_curve() {
        let c = NurbsCurve::new(
            2,
            vec![
                p(0.0, 0.0),
                p(1.0, 2.0),
                p(3.0, 3.0),
                p(5.0, 2.0),
                p(6.0, 0.0),
            ],
            vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0],
            Vec::new(),
        )
        .unwrap();
        let (t_min, t_max) = c.domain();
        let sub = sub_curve(&c, t_min, t_max).unwrap();
        let rebuilt = NurbsCurve::new(2, sub.control_points, sub.knots, sub.weights).unwrap();
        assert_eq!(rebuilt.domain(), (t_min, t_max));
        for index in 0..=50 {
            let parameter = t_min + (t_max - t_min) * index as f64 / 50.0;
            assert!(
                distance(rebuilt.evaluate(parameter), c.evaluate(parameter)) < 1e-12,
                "parameter {parameter} left the source curve"
            );
        }
    }

    #[test]
    fn inversion_round_trips_through_the_curve() {
        let c = quadratic();
        for index in 0..=20 {
            let parameter = index as f64 / 20.0;
            let point = c.evaluate(parameter);
            let found = invert_point(&c, point, 1e-9).unwrap();
            assert!(
                (found - parameter).abs() < 1e-9,
                "parameter {parameter} inverted to {found}"
            );
        }
    }

    #[test]
    fn inversion_rejects_a_point_off_the_curve_instead_of_clamping() {
        let c = quadratic();
        // A point one unit above the curve apex: the nearest curve point is
        // farther than 0.5, so the inversion refuses rather than returning an end.
        assert!(invert_point(&c, p(5.0, 5.0), 0.5).is_none());
        // The same point with a tolerance that covers the miss resolves.
        assert!(invert_point(&c, p(5.0, 5.0), 4.5).is_some());
        // Outside the domain entirely: no clamping into the domain.
        assert!(invert_point(&c, p(-100.0, -100.0), 1e-6).is_none());
    }

    #[test]
    fn expand_spline_source_expands_both_shorthands_and_refuses_malformed_input() {
        let points = vec![p(0.0, 0.0), p(1.0, 1.0), p(2.0, 0.0), p(3.0, 1.0)];
        let curve = expand_spline_source(2, &[], &points, &[]).unwrap();
        assert_eq!(curve.degree(), 2);
        assert_eq!(curve.knots(), clamped_uniform_knots(4, 2).as_slice());
        assert!(curve.weights().iter().all(|w| *w == 1.0));
        assert!(curve.domain().1 > curve.domain().0);
        // A non-empty but malformed knot vector is refused, never reinterpreted.
        assert!(matches!(
            expand_spline_source(2, &[0.0, 1.0], &points, &[]),
            Err(CadError::InvalidInput(_))
        ));
        // A non-empty weight list of the wrong length is refused too.
        assert!(matches!(
            expand_spline_source(2, &[], &points, &[1.0]),
            Err(CadError::InvalidInput(_))
        ));
        assert!(matches!(
            expand_spline_source(0, &[], &points, &[]),
            Err(CadError::InvalidInput(_))
        ));
        assert!(matches!(
            expand_spline_source(4, &[], &points, &[]),
            Err(CadError::InvalidInput(_))
        ));
        assert!(matches!(
            expand_spline_source(1, &[], &[], &[]),
            Err(CadError::InvalidInput(_))
        ));
    }
}
mod insert_knot_once;
mod inversion_seed_chord_fraction;
pub(crate) use insert_knot_once::{insert_knot_once, refine_minimum};
pub use inversion_seed_chord_fraction::{
    control_polygon_extent, expand_spline_source, invert_point, max_absolute_coordinate,
    nearest_point_parameter, sub_curve, SplineSubCurve,
};
pub(crate) use inversion_seed_chord_fraction::{
    homogeneous_control_points, knot_multiplicity, validate_sub_curve,
    INVERSION_BISECTION_ITERATIONS, INVERSION_PARAM_RELATIVE_TOL, INVERSION_SEED_CHORD_FRACTION,
    INVERSION_SEED_MAX_SEGMENTS, INVERSION_SEED_MIN_SEGMENTS, SUB_CURVE_SELF_CHECK_RELATIVE,
};
