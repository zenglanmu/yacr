#![allow(unused_imports, unused_macros)]
use super::*;

/// Degree of the fit-interpolated spline (AutoCAD `SPLDEGREE` default).
pub const FIT_SPLINE_DEGREE: u32 = 3;
/// Minimum number of fit points [`fit_points_to_cubic_spline`] accepts.
///
/// A degree-3 spline needs `degree + 1 = 4` control points, and
/// `cad-db`'s `validate` enforces `control_points.len() >= degree + 1`; because
/// this construction uses one control point per fit point the same bound
/// applies to the fit-point count. Do not relax the database bound to admit
/// smaller inputs — ADR 0015 decision B1/F chose the explicit refusal.
pub const MIN_FIT_POINTS_FOR_CUBIC_SPLINE: usize = FIT_SPLINE_DEGREE as usize + 1;
/// Smallest chord (as a fraction of the total polyline length) that keeps the
/// chord-parameterised collocation system well conditioned. A shorter chord —
/// including an exact duplicate fit point, whose relative length is `0` — is
/// refused explicitly instead of producing an oscillating interpolant or a
/// silent `NaN`.
pub(crate) const MIN_RELATIVE_CHORD: f64 = 1e-9;
/// Pivot magnitude below which the banded elimination is considered
/// numerically singular. Reaching this is a conditioning refusal, never a
/// silent garbage result.
pub(crate) const MIN_PIVOT: f64 = 1e-12;
/// Number of control points [`fit_points_to_cubic_spline`] produces for
/// `fit_point_count` fit points, or `None` when the input is too small.
///
/// Exposed so the command lane can pre-check the `>= 4` rule without
/// duplicating [`MIN_FIT_POINTS_FOR_CUBIC_SPLINE`]. For a fit-interpolating
/// clamped spline the control-point count equals the fit-point count.
pub fn cubic_spline_control_point_count(fit_point_count: usize) -> Option<usize> {
    (fit_point_count >= MIN_FIT_POINTS_FOR_CUBIC_SPLINE).then_some(fit_point_count)
}
/// The normalised cumulative-chord parameters of `fit_points` (`SPLKNOTS`=0).
///
/// Returns `n` values in `[0, 1]`, strictly increasing, with the first exactly
/// `0` and the last exactly `1`. Refuses fewer than two points, non-finite
/// coordinates, an all-coincident run, and any chord shorter than
/// [`MIN_RELATIVE_CHORD`] of the total length (see the module docs).
pub fn chord_parameters(fit_points: &[Point3]) -> CadResult<Vec<f64>> {
    let n = fit_points.len();
    if n < 2 {
        return Err(CadError::InvalidInput(
            "chord parameterisation needs at least 2 fit points".into(),
        ));
    }
    if !fit_points.iter().all(|p| is_finite(*p)) {
        return Err(CadError::InvalidInput(
            "spline fit point is non-finite".into(),
        ));
    }
    let mut chords = Vec::with_capacity(n - 1);
    let mut total = 0.0;
    for w in fit_points.windows(2) {
        let d = distance(w[0], w[1]);
        chords.push(d);
        total += d;
    }
    if total <= 0.0 {
        return Err(CadError::InvalidInput(
            "spline fit points are all coincident (total chord length is zero)".into(),
        ));
    }
    if let Some((i, _)) = chords
        .iter()
        .enumerate()
        .find(|(_, d)| **d / total < MIN_RELATIVE_CHORD)
    {
        return Err(CadError::InvalidInput(format!(
            "spline has a degenerate chord at fit-point segment {i}: chord parameterisation \
             is undefined for coincident points and below {MIN_RELATIVE_CHORD:e} of the total \
             length the interpolation is not numerically trustworthy"
        )));
    }
    let mut params = Vec::with_capacity(n);
    let mut acc = 0.0;
    params.push(0.0);
    for d in &chords {
        acc += d;
        params.push(acc / total);
    }
    // The last chord closes the run exactly; pin the endpoint against rounding
    // so the clamped knot vector interpolates the final fit point exactly.
    *params.last_mut().expect("n >= 2") = 1.0;
    Ok(params)
}
/// Turn ordered fit points into `(knots, control_points)` for a degree-3,
/// clamped, chord-parameterised, interpolating B-spline.
///
/// Feed the result (with `weights = vec![1.0; control_points.len()]`) into
/// `SemanticGeometry::Spline { degree: 3, knots, control_points, weights }`.
///
/// # Errors
///
/// * fewer than [`MIN_FIT_POINTS_FOR_CUBIC_SPLINE`] fit points;
/// * non-finite coordinates;
/// * all-coincident points, or any chord shorter than [`MIN_RELATIVE_CHORD`]
///   of the total length (duplicate points included);
/// * a numerically singular collocation system (conditioning refusal).
pub fn fit_points_to_cubic_spline(fit_points: &[Point3]) -> CadResult<(Vec<f64>, Vec<Point3>)> {
    let n = fit_points.len();
    if cubic_spline_control_point_count(n).is_none() {
        return Err(CadError::InvalidInput(format!(
            "cubic fit spline needs at least {MIN_FIT_POINTS_FOR_CUBIC_SPLINE} fit points, got {n}"
        )));
    }
    let params = chord_parameters(fit_points)?;
    let degree = FIT_SPLINE_DEGREE as usize;
    let knots = build_clamped_averaged_knots(&params, degree);
    let control_points = solve_collocation(fit_points, &params, &knots, degree)?;
    Ok((knots, control_points))
}
/// Clamped knot vector with `n + degree + 1` entries: `degree + 1` leading
/// zeros, `degree + 1` trailing ones, and interior knots equal to the average
/// of `degree` consecutive data parameters (Piegl & Tiller eq. 9.8).
pub(crate) fn build_clamped_averaged_knots(params: &[f64], degree: usize) -> Vec<f64> {
    let n = params.len();
    let p = degree;
    let m = n + p + 1;
    let mut knots = vec![0.0; m];
    for k in knots.iter_mut().skip(m - p - 1) {
        *k = 1.0;
    }
    // j runs over the interior knots; `n - p - 1` is empty for the minimal n = 4.
    for j in 1..=(n - p - 1) {
        let s: f64 = params[j..j + p].iter().sum();
        knots[j + p] = s / p as f64;
    }
    knots
}
/// The knot span index containing `t` for a clamped vector (Piegl & Tiller
/// A2.1). `n_ctrl` is the number of control points (`knots.len() - degree - 1`).
pub(crate) fn find_span(knots: &[f64], degree: usize, n_ctrl: usize, t: f64) -> usize {
    if t >= knots[n_ctrl] {
        return n_ctrl - 1;
    }
    if t <= knots[degree] {
        return degree;
    }
    let mut low = degree;
    let mut high = n_ctrl;
    let mut mid = (low + high) / 2;
    while t < knots[mid] || t >= knots[mid + 1] {
        if t < knots[mid] {
            high = mid;
        } else {
            low = mid;
        }
        mid = (low + high) / 2;
    }
    mid
}
/// The `degree + 1` non-zero Cox–de Boor basis functions at `t` (Piegl &
/// Tiller A2.2), written into `basis`. `left`/`right` are caller-owned scratch
/// buffers of length `degree + 1`.
pub(crate) fn basis_functions(
    span: usize,
    t: f64,
    degree: usize,
    knots: &[f64],
    basis: &mut [f64],
    left: &mut [f64],
    right: &mut [f64],
) {
    basis[0] = 1.0;
    for j in 1..=degree {
        left[j] = t - knots[span + 1 - j];
        right[j] = knots[span + j] - t;
        let mut saved = 0.0;
        for r in 0..j {
            let denom = right[r + 1] + left[j - r];
            let temp = if denom.abs() > 0.0 {
                basis[r] / denom
            } else {
                0.0
            };
            basis[r] = saved + right[r + 1] * temp;
            saved = left[j - r] * temp;
        }
        basis[j] = saved;
    }
}
/// Solve the banded collocation system `N P = Q` for the control points.
///
/// The matrix is `n x n` with half-bandwidth `degree` (each row has at most
/// `degree + 1` non-zeros), stored banded so the elimination is `O(n)` in time
/// and memory. Elimination runs without pivoting: the B-spline collocation
/// matrix is totally positive, so the diagonal is a valid pivot chain; if a
/// pivot ever falls below [`MIN_PIVOT`] the input is reported as ill-conditioned
/// instead of returning garbage.
pub(crate) fn solve_collocation(
    fit_points: &[Point3],
    params: &[f64],
    knots: &[f64],
    degree: usize,
) -> CadResult<Vec<Point3>> {
    let n = fit_points.len();
    let p = degree;
    let w = 2 * p + 1;

    let mut band = vec![0.0f64; n * w];
    let mut rhs = vec![[0.0f64; 3]; n];

    let mut basis = vec![0.0f64; p + 1];
    let mut left = vec![0.0f64; p + 1];
    let mut right = vec![0.0f64; p + 1];

    for i in 0..n {
        let t = params[i];
        let span = find_span(knots, p, n, t);
        basis_functions(span, t, p, knots, &mut basis, &mut left, &mut right);
        for (j, b) in basis.iter().enumerate() {
            let col = span - p + j;
            // `col - i` stays within `[-p, p]` for clamped averaged knots.
            let k = (col as isize - i as isize) + p as isize;
            debug_assert!((0..w as isize).contains(&k));
            band[i * w + k as usize] += *b;
        }
        rhs[i] = [fit_points[i].x, fit_points[i].y, fit_points[i].z];
    }

    for k in 0..n {
        let piv = band[k * w + p];
        if piv.abs() < MIN_PIVOT {
            return Err(CadError::InvalidInput(
                "cubic fit spline collocation system is numerically singular".into(),
            ));
        }
        let i_max = (k + p).min(n - 1);
        for i in (k + 1)..=i_max {
            let off = i - k;
            let a_ik = band[i * w + (p - off)];
            if a_ik == 0.0 {
                continue;
            }
            let factor = a_ik / piv;
            band[i * w + (p - off)] = 0.0;
            for dj in 1..=p {
                let j = k + dj;
                if j >= n {
                    break;
                }
                let a_kj = band[k * w + (p + dj)];
                if a_kj != 0.0 {
                    band[i * w + (p - off + dj)] -= factor * a_kj;
                }
            }
            let rk = rhs[k];
            for (v, r) in rhs[i].iter_mut().zip(rk) {
                *v -= factor * r;
            }
        }
    }

    let mut x = vec![[0.0f64; 3]; n];
    for k in (0..n).rev() {
        let mut s = rhs[k];
        let j_max = (k + p).min(n - 1);
        for j in (k + 1)..=j_max {
            let a_kj = band[k * w + (p + (j - k))];
            for (sc, xc) in s.iter_mut().zip(x[j]) {
                *sc -= a_kj * xc;
            }
        }
        let piv = band[k * w + p];
        x[k] = [s[0] / piv, s[1] / piv, s[2] / piv];
    }

    Ok(x.iter()
        .map(|v| Point3 {
            x: v[0],
            y: v[1],
            z: v[2],
        })
        .collect())
}
/// Evaluate the stored spline as the geometry engine would: build a
/// polynomial `NurbsCurve` with unit weights. Test-only helper.
#[cfg(test)]
pub(crate) fn evaluate_curve(knots: &[f64], control_points: &[Point3], t: f64) -> Point3 {
    let weights = vec![1.0; control_points.len()];
    let curve = NurbsCurve::new(
        FIT_SPLINE_DEGREE as usize,
        control_points.to_vec(),
        knots.to_vec(),
        weights,
    )
    .expect("valid cubic spline");
    curve.evaluate(t)
}
