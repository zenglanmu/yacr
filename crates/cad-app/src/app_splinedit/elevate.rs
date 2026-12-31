//! Exact NURBS degree elevation for `SPLINEDIT ELEVATE`.
//!
//! The elevated curve is the **same curve** in a higher degree: every
//! homogeneous control vector is transformed by an exact linear map, so a
//! rational spline keeps its weights' ratio and a closed frame keeps its
//! coincident end points. Nothing here fits, samples or approximates.
//!
//! # Algorithm
//!
//! 1. **Clamped check.** The stored frame must be clamped at both ends
//!    (`degree + 1` equal end knots) with a non-degenerate domain and every
//!    internal knot multiplicity at most `degree + 1` (a full break is the
//!    extreme; a larger multiplicity leaves redundant zero-length spans with no
//!    canonical elevation). Anything else is refused by name before planning.
//! 2. **Bézier decomposition.** Every internal knot is inserted (Boehm, in
//!    homogeneous coordinates) until its multiplicity is the degree, so each
//!    knot span contributes one independent degree-`p` Bézier segment: the
//!    control points of segment `s` are `p + 1` consecutive entries of the
//!    homogeneous frame, sharing one end point with the next segment across a
//!    continuous join (multiplicity `<= p`) and no point across a full break
//!    (multiplicity `p + 1`).
//! 3. **Bézier elevation.** Each segment is elevated from `p` to the target
//!    degree `q` by the exact binomial map
//!    `c_j = Σ_{i=max(0,j-t)}^{min(j,p)} C(p,i)·C(t,j-i)/C(q,j) · b_i`
//!    with `t = q - p` (`c_0 = b_0`, `c_q = b_p` exactly).
//! 4. **Reassembly and knot removal.** The elevated segments form a
//!    degree-`q` B-spline whose internal knots start at multiplicity `q`
//!    (`q + 1` at a full break). Each internal knot is then reduced to its
//!    original multiplicity plus `t` — the continuity `p - m` is unchanged, so
//!    the knot vector stays minimal — by exact inverse Boehm insertion steps.
//!    The target control-point count is
//!    `n + t · (distinct_knots - 1)`.
//!
//! `p`/`q` are at most [`MAX_DEGREE`], so the binomial coefficients and the
//! per-knot removal loops are tiny; the only cost proportional to the spline
//! is the decomposition's knot insertions.
//!
//! # Bounds and refusals (all before any transaction)
//!
//! * `splinedit.degree` — target degree not greater than the current degree;
//! * `splinedit.max_degree` — target degree above [`MAX_DEGREE`];
//! * `splinedit.not_clamped` — unclamped ends or an empty parameter domain;
//! * `splinedit.invalid_definition` — an internal knot multiplicity above
//!   `degree + 1`;
//! * `splinedit.point_budget` — the target frame would need more than
//!   [`MAX_CONTROL_POINTS`] control points.
//!
//! # Numerics
//!
//! Everything is homogeneous `(w·x, w·y, w·z, w)`, exactly like the knot
//! insertion `ADD` already uses. On the well-spaced frames of the contract
//! tests the elevated curve re-evaluates to within 4e-15 of the source over the
//! whole domain; the inverse knot removal divides by a positive ratio
//! `(knot - earlier_knot) / (later_knot - earlier_knot)`, so a pathologically
//! clustered internal knot (e.g. one at 0.01 of the domain) can grow that to
//! about 6e-10 — still far below the 1e-9 evaluation tolerance the tests
//! assert, and never an error in the stored frame (the elevated frame is a
//! valid, exactly-continuous NURBS either way).

use cad_domain::{CadError, CadResult, Point3};

use crate::{
    SPLINE_ELEVATE_MAX_CONTROL_POINTS as MAX_CONTROL_POINTS,
    SPLINE_ELEVATE_MAX_DEGREE as MAX_DEGREE,
};

/// A `splinedit.<code>: <detail>` refusal (same stable shape as
/// `app_splinedit::invalid`).
fn invalid(code: &str, detail: impl std::fmt::Display) -> CadError {
    CadError::InvalidInput(format!("splinedit.{code}: {detail}"))
}

/// Homogeneous control point `(w·x, w·y, w·z, w)`.
type Hom = [f64; 4];

/// The elevated frame, with explicit knots and one weight per control point.
pub(super) struct Elevated {
    pub knots: Vec<f64>,
    pub control_points: Vec<Point3>,
    pub weights: Vec<f64>,
}

fn homogeneous(control_points: &[Point3], weights: &[f64]) -> Vec<Hom> {
    control_points
        .iter()
        .zip(weights)
        .map(|(point, weight)| {
            [
                point.x * weight,
                point.y * weight,
                point.z * weight,
                *weight,
            ]
        })
        .collect()
}

/// The distinct knot values in order with their multiplicities (the input is
/// validated non-decreasing), in one linear pass.
fn distinct_with_multiplicities(knots: &[f64]) -> (Vec<f64>, Vec<usize>) {
    let mut values: Vec<f64> = Vec::new();
    let mut counts: Vec<usize> = Vec::new();
    for knot in knots {
        if values.last() == Some(knot) {
            if let Some(count) = counts.last_mut() {
                *count += 1;
            }
        } else {
            values.push(*knot);
            counts.push(1);
        }
    }
    (values, counts)
}

/// `C(n, k)` as `f64`; exact for the small orders used here (`n <= 8`).
fn binomial(n: usize, k: usize) -> f64 {
    if k > n {
        return 0.0;
    }
    let mut result = 1.0;
    for step in 1..=k {
        result = result * (n + 1 - step) as f64 / step as f64;
    }
    result
}

/// One Boehm knot insertion of `t` into the homogeneous frame. `t` must lie in
/// the domain, `knots[degree] <= t < knots[n]`, and `knots` must be the
/// materialised vector of `hom` (`len == n + degree + 1`).
fn insert_knot(hom: &[Hom], knots: &[f64], degree: usize, t: f64) -> (Vec<Hom>, Vec<f64>) {
    let n = hom.len();
    let p = degree;
    // Rightmost span with knots[span] <= t < knots[span + 1]; inserting at an
    // existing knot value lands directly after its last occurrence.
    let mut span = p;
    while span < n - 1 && t >= knots[span + 1] {
        span += 1;
    }
    debug_assert!(knots[span] <= t && t < knots[span + 1]);
    let mut out: Vec<Hom> = Vec::with_capacity(n + 1);
    for index in 0..=n {
        if index <= span - p {
            out.push(hom[index]);
        } else if index > span {
            out.push(hom[index - 1]);
        } else {
            let denominator = knots[index + p] - knots[index];
            let alpha = if denominator == 0.0 {
                0.0
            } else {
                (t - knots[index]) / denominator
            };
            let previous = hom[index - 1];
            let current = hom[index];
            let mut point = [0.0; 4];
            for (component, value) in point.iter_mut().enumerate() {
                *value = (1.0 - alpha) * previous[component] + alpha * current[component];
            }
            out.push(point);
        }
    }
    let mut new_knots: Vec<f64> = Vec::with_capacity(knots.len() + 1);
    new_knots.extend_from_slice(&knots[..=span]);
    new_knots.push(t);
    new_knots.extend_from_slice(&knots[span + 1..]);
    (out, new_knots)
}

/// One exact inverse Boehm insertion: remove one occurrence of the internal
/// knot `t` from a frame that is known to be representable with multiplicity
/// one lower.
///
/// The removed knot was the last occurrence; the recovered frame is the unique
/// control polygon whose insertion of `t` yields the input. The forward
/// insertion blends indices `[span - q + 1, span]`, so the inverse runs a
/// forward recurrence over the blended prefix that starts from the untouched
/// prefix and copies the shifted suffix verbatim.
fn remove_knot_once(hom: &[Hom], knots: &[f64], degree: usize, t: f64) -> (Vec<Hom>, Vec<f64>) {
    let n = hom.len();
    let q = degree;
    let first = knots
        .iter()
        .position(|knot| *knot == t)
        .expect("the elevated join knot is present");
    let mut multiplicity = 0usize;
    while first + multiplicity < knots.len() && knots[first + multiplicity] == t {
        multiplicity += 1;
    }
    debug_assert!(multiplicity >= 2 && multiplicity <= q);
    // The lower-multiplicity vector is the current one without its last `t`.
    let mut new_knots: Vec<f64> = Vec::with_capacity(knots.len() - 1);
    new_knots.extend_from_slice(&knots[..first + multiplicity - 1]);
    new_knots.extend_from_slice(&knots[first + multiplicity..]);
    // Span of the insertion into the lower-multiplicity vector: the last
    // remaining `t`.
    let old_span = first + multiplicity - 2;
    let untouched = old_span - q;
    let mut out: Vec<Hom> = vec![[0.0; 4]; n - 1];
    out[..=untouched].copy_from_slice(&hom[..=untouched]);
    for index in (untouched + 1)..first {
        let denominator = new_knots[index + q] - new_knots[index];
        let alpha = (t - new_knots[index]) / denominator;
        debug_assert!(alpha > 0.0);
        let previous = out[index - 1];
        let current = hom[index];
        let mut row = [0.0; 4];
        for (component, value) in row.iter_mut().enumerate() {
            *value = (current[component] - (1.0 - alpha) * previous[component]) / alpha;
        }
        out[index] = row;
    }
    // From the removed knot's first index on, the forward insertion only
    // shifted control points (alpha == 0), so the suffix is copied.
    out[first..].copy_from_slice(&hom[first + 1..]);
    (out, new_knots)
}

/// Elevate one degree-`p` Bézier segment to degree `q = p + t` in homogeneous
/// coordinates.
fn elevate_bezier(base: &[Hom], p: usize, q: usize, t: usize) -> Vec<Hom> {
    let mut out: Vec<Hom> = vec![[0.0; 4]; q + 1];
    for (j, value) in out.iter_mut().enumerate() {
        let denominator = binomial(q, j);
        let first = j.saturating_sub(t);
        let last = j.min(p);
        for (offset, point) in base[first..=last].iter().enumerate() {
            let i = first + offset;
            let coefficient = binomial(p, i) * binomial(t, j - i) / denominator;
            for (component, slot) in value.iter_mut().enumerate() {
                *slot += coefficient * point[component];
            }
        }
    }
    out
}

/// Elevate a clamped frame from `degree` to `target` exactly.
///
/// `knots` and `weights` are the **materialised** vectors (the empty-vector
/// shorthands already expanded, validated by the caller): one weight per
/// control point, `knots.len() == control_points.len() + degree + 1`,
/// non-decreasing and finite.
pub(super) fn elevate_degree(
    degree: u32,
    target: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
) -> CadResult<Elevated> {
    let p = degree as usize;
    let q = target as usize;
    let n = control_points.len();
    if target <= degree {
        return Err(invalid(
            "degree",
            format!(
                "ELEVATE needs a new degree greater than the current degree {degree}; got {target}"
            ),
        ));
    }
    if target > MAX_DEGREE {
        return Err(invalid(
            "max_degree",
            format!("ELEVATE supports degrees up to {MAX_DEGREE}; got {target}"),
        ));
    }
    // Clamped ends with a non-degenerate domain: the first and last `p + 1`
    // knots each share one value, and the domain has positive length.
    let start = knots[0];
    let end = knots[n];
    if knots[..=p].iter().any(|knot| *knot != start)
        || knots[n..].iter().any(|knot| *knot != end)
        || start >= end
    {
        return Err(invalid(
            "not_clamped",
            format!(
                "ELEVATE needs a clamped spline with a non-degenerate domain; the stored \
                 degree-{degree} frame has end knots {} and {} that are not clamped",
                knots[p], knots[n]
            ),
        ));
    }
    let (distinct, multiplicities) = distinct_with_multiplicities(knots);
    let joins = distinct.len() - 1;
    for (index, value) in distinct.iter().enumerate().take(joins).skip(1) {
        let multiplicity = multiplicities[index];
        if multiplicity > p + 1 {
            return Err(invalid(
                "invalid_definition",
                format!(
                    "the stored spline repeats internal knot {value} {multiplicity} times; a \
                     degree-{degree} frame supports at most {} (a full break)",
                    p + 1
                ),
            ));
        }
    }
    // Target control-point count: n + t * (distinct_knots - 1).
    let target_count = (q - p)
        .checked_mul(joins)
        .and_then(|extra| n.checked_add(extra))
        .filter(|count| *count <= MAX_CONTROL_POINTS)
        .ok_or_else(|| {
            invalid(
                "point_budget",
                format!(
                    "ELEVATE to degree {target} would need more than {MAX_CONTROL_POINTS} \
                     control points (the source has {n} over {joins} knot spans)"
                ),
            )
        })?;

    let mut hom = homogeneous(control_points, weights);
    let mut current_knots = knots.to_vec();

    // 1. Bézier decomposition: every internal knot up to multiplicity `p`.
    for (index, value) in distinct.iter().enumerate().take(joins).skip(1) {
        for _ in multiplicities[index]..p {
            let (next_hom, next_knots) = insert_knot(&hom, &current_knots, p, *value);
            hom = next_hom;
            current_knots = next_knots;
        }
    }
    // A join with multiplicity `p + 1` is a full break: its two segments share
    // no control point. Every other join shares one endpoint.
    let breaks: Vec<bool> = (1..joins)
        .map(|index| multiplicities[index] == p + 1)
        .collect();

    // 2. Elevate each Bézier segment and reassemble the C0 elevated frame.
    let mut elevated_hom: Vec<Hom> = Vec::with_capacity(target_count);
    let mut start_index = 0usize;
    for segment in 0..joins {
        let base = &hom[start_index..=start_index + p];
        let elevated = elevate_bezier(base, p, q, q - p);
        if segment == 0 {
            elevated_hom.extend_from_slice(&elevated);
        } else if breaks[segment - 1] {
            elevated_hom.extend_from_slice(&elevated);
        } else {
            // The shared end point is the previous segment's last control
            // point by construction; skip the duplicate.
            elevated_hom.extend_from_slice(&elevated[1..]);
        }
        if segment < joins - 1 {
            start_index += if breaks[segment] { p + 1 } else { p };
        }
    }

    // 3. Elevated knot vector: every internal knot at multiplicity `q` (`q + 1`
    //    for a full break), then reduce each join to `multiplicity + t`.
    let last = distinct[distinct.len() - 1];
    let first_value = distinct[0];
    let mut elevated_knots: Vec<f64> = Vec::with_capacity(target_count + q + 1);
    elevated_knots.extend(std::iter::repeat_n(first_value, q + 1));
    for (index, value) in distinct.iter().enumerate().take(joins).skip(1) {
        let start_multiplicity = if multiplicities[index] == p + 1 {
            q + 1
        } else {
            q
        };
        elevated_knots.extend(std::iter::repeat_n(*value, start_multiplicity));
    }
    elevated_knots.extend(std::iter::repeat_n(last, q + 1));
    for (index, value) in distinct.iter().enumerate().take(joins).skip(1) {
        let target_multiplicity = multiplicities[index] + (q - p);
        let start_multiplicity = if multiplicities[index] == p + 1 {
            q + 1
        } else {
            q
        };
        for _ in target_multiplicity..start_multiplicity {
            let (next_hom, next_knots) =
                remove_knot_once(&elevated_hom, &elevated_knots, q, *value);
            elevated_hom = next_hom;
            elevated_knots = next_knots;
        }
    }
    debug_assert_eq!(elevated_hom.len(), target_count);
    debug_assert_eq!(elevated_knots.len(), elevated_hom.len() + q + 1);

    // Project the homogeneous frame back to affine control points and weights.
    let mut control_points_out: Vec<Point3> = Vec::with_capacity(elevated_hom.len());
    let mut weights_out: Vec<f64> = Vec::with_capacity(elevated_hom.len());
    for point in &elevated_hom {
        let weight = point[3];
        control_points_out.push(Point3 {
            x: point[0] / weight,
            y: point[1] / weight,
            z: point[2] / weight,
        });
        weights_out.push(weight);
    }
    Ok(Elevated {
        knots: elevated_knots,
        control_points: control_points_out,
        weights: weights_out,
    })
}
