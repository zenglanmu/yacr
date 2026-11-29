//! Fit-point spline construction: AutoCAD-style fit points -> stored NURBS.
//!
//! This module is the numerical core behind the `SPLINE` command
//! (`SPLMETHOD`=0 fit, `SPLDEGREE`=3, `SPLKNOTS`=0 chord). It is a *pure*
//! function: given an ordered list of fit points it returns a clamped cubic
//! B-spline `(knots, control_points)` that interpolates those points. It does
//! not touch [`cad_domain::SemanticGeometry`], the database or any command
//! state; wiring the returned pair into
//! `SemanticGeometry::Spline { degree: 3, knots, control_points, weights: [1.0; n] }`
//! is the caller's job.
//!
//! # Method (what "chord, interpolating" means here)
//!
//! * The parameter of fit point `Q_i` is its **cumulative chord length** as a
//!   fraction of the total polyline length, so `param_0 = 0`, `param_{n-1} = 1`
//!   and `param` is strictly increasing (`SPLKNOTS`=0). See
//!   [`chord_parameters`].
//! * The knot vector is **clamped** (end multiplicity `degree + 1 = 4`) and the
//!   remaining interior knots are the standard averaging of the data parameters
//!   (Piegl & Tiller, *The NURBS Book*, eq. 9.8). Its length is exactly
//!   `control_points.len() + degree + 1`.
//! * The control points solve the square collocation system
//!   `sum_k N_{k,3}(param_i) P_k = Q_i` for `i = 0..n-1`. The basis is
//!   evaluated with the Cox–de Boor recursion and the banded (`O(n)`) system
//!   is solved without a dense `O(n^3)` factorisation.
//!
//! The result is mind-independent of anything but the fit points: the same
//! input always yields bit-identical output.
//!
//! # End conditions (implementation-level choice, *not* AutoCAD parity)
//!
//! With a clamped knot vector and one control point per fit point the
//! interpolation conditions already form a square system, so there is **no
//! free degree of freedom for a separate end-derivative or "natural" (zero
//! curvature) constraint**. The chosen scheme is the textbook clamped global
//! interpolation: the curve starts exactly at `Q_0` and ends exactly at
//! `Q_{n-1}` and its end tangents/curvature are whatever that system produces.
//! We deliberately do **not** claim this matches AutoCAD: ADR 0015 decision F
//! records that AutoCAD's end conditions are unverified.
//!
//! # Degenerate input
//!
//! Non-finite coordinates are refused. Chord parameterisation is undefined for
//! a zero-length chord, so any chord shorter than
//! [`MIN_RELATIVE_CHORD`] of the total polyline length (which includes an
//! exact duplicate point, relative length `0`) makes the collocation system
//! too ill-conditioned to trust and is **refused explicitly** rather than
//! silently de-duplicated or returned as garbage. A collinear (but
//! non-degenerate) run is valid and succeeds.

#![allow(unused_imports, unused_macros)]
use cad_domain::{CadError, CadResult, Point3};

#[cfg(test)]
use crate::nurbs::NurbsCurve;
use crate::{distance, is_finite};

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point3 {
        Point3 { x, y, z: 0.0 }
    }

    fn interpolate(fit: &[Point3]) -> (Vec<f64>, Vec<Point3>, Vec<f64>) {
        let (knots, cps) = fit_points_to_cubic_spline(fit).expect("constructs");
        let params = chord_parameters(fit).expect("params");
        (knots, cps, params)
    }

    #[test]
    fn control_point_count_helper_encodes_the_minimum() {
        assert_eq!(MIN_FIT_POINTS_FOR_CUBIC_SPLINE, 4);
        assert_eq!(cubic_spline_control_point_count(0), None);
        assert_eq!(cubic_spline_control_point_count(3), None);
        assert_eq!(cubic_spline_control_point_count(4), Some(4));
        assert_eq!(cubic_spline_control_point_count(7), Some(7));
    }

    #[test]
    fn fit_spline_rejects_fewer_than_four_fit_points() {
        for n in 0..4usize {
            let fit: Vec<Point3> = (0..n).map(|i| p(i as f64, 0.0)).collect();
            assert!(
                fit_points_to_cubic_spline(&fit).is_err(),
                "n = {n} must be refused"
            );
        }
    }

    #[test]
    fn fit_spline_knots_are_clamped_and_length_matches_n_plus_degree_plus_one() {
        for n in [4usize, 5, 8] {
            let fit: Vec<Point3> = (0..n).map(|i| p(i as f64, ((i * i) % 5) as f64)).collect();
            let (knots, cps) = fit_points_to_cubic_spline(&fit).expect("constructs");
            let degree = FIT_SPLINE_DEGREE as usize;
            // The importer's `Complete` shape: knots.len() == cp + degree + 1.
            assert_eq!(knots.len(), cps.len() + degree + 1);
            assert_eq!(cps.len(), n);
            // End multiplicity degree + 1 on both ends.
            assert!(knots[..=degree].iter().all(|k| *k == 0.0), "n={n}");
            assert!(knots[n..].iter().all(|k| *k == 1.0), "n={n}");
            // Non-decreasing, and interior knots strictly increasing (C2).
            assert!(knots.windows(2).all(|w| w[1] >= w[0]));
            assert!(knots[degree..=n].windows(2).all(|w| w[1] > w[0]));
        }
    }

    #[test]
    fn fit_spline_interpolates_fit_points_at_chord_parameters() {
        let fit = vec![
            p(0.0, 0.0),
            p(1.0, 2.0),
            p(2.5, 2.5),
            p(4.0, 1.0),
            p(5.5, -1.0),
            p(6.0, 0.5),
        ];
        let (knots, cps, params) = interpolate(&fit);
        for (i, q) in fit.iter().enumerate() {
            let got = evaluate_curve(&knots, &cps, params[i]);
            assert!(
                distance(got, *q) < 1e-9,
                "fit point {i}: got {got:?} want {q:?}"
            );
        }
        // Endpoints are exactly the first/last fit points.
        assert!(distance(evaluate_curve(&knots, &cps, 0.0), fit[0]) < 1e-12);
        assert!(distance(evaluate_curve(&knots, &cps, 1.0), fit[fit.len() - 1]) < 1e-12);
    }

    #[test]
    fn fit_spline_uses_chord_not_uniform_parameterisation() {
        // Strongly unequal spacing: most of the length is in the last chord.
        let fit = vec![p(0.0, 0.0), p(1.0, 0.0), p(1.1, 0.0), p(11.0, 0.0)];
        let (_knots, cps, params) = interpolate(&fit);
        let n = fit.len();
        // The parameters are definitely not the uniform index sequence.
        for (i, t) in params.iter().enumerate() {
            let uniform = i as f64 / (n - 1) as f64;
            if i != 0 && i != n - 1 {
                assert!(
                    (t - uniform).abs() > 0.1,
                    "param {i} = {t} too close to uniform {uniform}"
                );
            }
        }
        assert!((params[2] - 1.1 / 11.0).abs() < 1e-12);
        // Evaluating the same curve at the uniform parameters does *not*
        // reproduce the fit points: only the chord parameters do.
        let (knots, _) = fit_points_to_cubic_spline(&fit).expect("constructs");
        let mut worst = 0.0f64;
        for (i, q) in fit.iter().enumerate() {
            let uniform = i as f64 / (n - 1) as f64;
            worst = worst.max(distance(evaluate_curve(&knots, &cps, uniform), *q));
        }
        assert!(
            worst > 0.5,
            "uniform indexing should visibly miss the fit points, worst = {worst}"
        );
    }

    #[test]
    fn fit_spline_is_c2_continuous_at_interior_knots() {
        let fit = vec![
            p(0.0, 0.0),
            p(1.0, 1.0),
            p(2.0, 0.5),
            p(3.0, 2.0),
            p(4.0, 1.0),
            p(5.0, 0.0),
        ];
        let (knots, cps, _) = interpolate(&fit);
        let degree = FIT_SPLINE_DEGREE as usize;
        // Interior knots (multiplicity 1) -> C2 by construction; assert the
        // second derivative agrees across each with a one-sided finite
        // difference. A one-sided second difference has O(h) truncation error
        // proportional to the third derivative (which *does* jump at the knot,
        // C2 but not C3), so the tolerance is relative to the curvature rather
        // than absolute. A genuine C1-only discontinuity would be O(f''), i.e.
        // orders of magnitude larger than this bound.
        let h = 1e-5f64;
        for knot in knots.iter().take(fit.len()).skip(degree + 1) {
            let u = *knot;
            let fm2 = evaluate_curve(&knots, &cps, u - 2.0 * h);
            let fm1 = evaluate_curve(&knots, &cps, u - h);
            let f0 = evaluate_curve(&knots, &cps, u);
            let fp1 = evaluate_curve(&knots, &cps, u + h);
            let fp2 = evaluate_curve(&knots, &cps, u + 2.0 * h);
            let left = (f0.x - 2.0 * fm1.x + fm2.x) / (h * h);
            let right = (fp2.x - 2.0 * fp1.x + f0.x) / (h * h);
            assert!(
                (left - right).abs() < 1e-2 * left.abs().max(1.0),
                "second derivative jumps at knot {u}: {left} vs {right}"
            );
            let left_y = (f0.y - 2.0 * fm1.y + fm2.y) / (h * h);
            let right_y = (fp2.y - 2.0 * fp1.y + f0.y) / (h * h);
            assert!(
                (left_y - right_y).abs() < 1e-2 * left_y.abs().max(1.0),
                "second derivative jumps at knot {u}: {left_y} vs {right_y}"
            );
        }
    }

    #[test]
    fn fit_spline_rejects_non_finite_duplicate_and_coincident_points() {
        // Non-finite coordinate.
        assert!(fit_points_to_cubic_spline(&[
            p(0.0, 0.0),
            p(1.0, 0.0),
            p(f64::NAN, 0.0),
            p(2.0, 0.0),
        ])
        .is_err());
        assert!(fit_points_to_cubic_spline(&[
            p(0.0, 0.0),
            p(1.0, 0.0),
            p(2.0, 0.0),
            p(3.0, f64::INFINITY),
        ])
        .is_err());
        // Consecutive duplicate point (zero chord).
        assert!(
            fit_points_to_cubic_spline(&[p(0.0, 0.0), p(1.0, 0.0), p(1.0, 0.0), p(2.0, 0.0),])
                .is_err()
        );
        // All points coincident.
        assert!(fit_points_to_cubic_spline(&[p(1.0, 1.0); 4]).is_err());
    }

    #[test]
    fn fit_spline_accepts_a_straight_collinear_run() {
        let fit = vec![p(0.0, 0.0), p(1.0, 0.0), p(2.0, 0.0), p(3.0, 0.0)];
        let (knots, cps, params) = interpolate(&fit);
        // A cubic can represent the straight line exactly, so it is reproduced.
        for (i, q) in fit.iter().enumerate() {
            let got = evaluate_curve(&knots, &cps, params[i]);
            assert!(distance(got, *q) < 1e-9, "point {i}: {got:?}");
            assert!(got.y.abs() < 1e-9, "point {i} left the line: {got:?}");
        }
    }

    #[test]
    fn fit_spline_refuses_near_coincident_points_explicitly() {
        // Spacing 1e-9 in a 1.0-scale drawing: below MIN_RELATIVE_CHORD, so the
        // construction refuses rather than returning an oscillating interpolant.
        let fit = vec![p(0.0, 0.0), p(1.0, 0.0), p(1.0 + 1e-9, 0.0), p(2.0, 0.0)];
        let err = fit_points_to_cubic_spline(&fit).expect_err("must refuse");
        match err {
            CadError::InvalidInput(msg) => assert!(msg.contains("degenerate chord"), "{msg}"),
            other => panic!("unexpected error: {other:?}"),
        }
        assert!(chord_parameters(&fit).is_err());
    }

    #[test]
    fn fit_spline_handles_a_mild_cluster_without_refusing() {
        // A cluster well above the guard must still interpolate accurately.
        let fit = vec![p(0.0, 0.0), p(1.0, 0.5), p(1.001, 0.6), p(2.0, 0.0)];
        let (knots, cps, params) = interpolate(&fit);
        for (i, q) in fit.iter().enumerate() {
            let got = evaluate_curve(&knots, &cps, params[i]);
            assert!(
                distance(got, *q) < 1e-6,
                "cluster point {i}: got {got:?} want {q:?}"
            );
        }
    }
}
mod fit_spline_degree;
#[cfg(test)]
pub(crate) use fit_spline_degree::evaluate_curve;
pub(crate) use fit_spline_degree::{
    basis_functions, build_clamped_averaged_knots, find_span, solve_collocation, MIN_PIVOT,
    MIN_RELATIVE_CHORD,
};
pub use fit_spline_degree::{
    chord_parameters, cubic_spline_control_point_count, fit_points_to_cubic_spline,
    FIT_SPLINE_DEGREE, MIN_FIT_POINTS_FOR_CUBIC_SPLINE,
};
