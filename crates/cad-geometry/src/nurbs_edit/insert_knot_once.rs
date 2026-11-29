#![allow(unused_imports, unused_macros)]
use super::*;

/// One Boehm knot insertion of `value`, in place, on the **homogeneous** control
/// points.
///
/// `knots.len() == homogeneous.len() + degree + 1` must hold on entry and on exit.
///
/// The span is the last index whose knot is `<= value`, scanned over the **whole**
/// knot vector (not just the control-point indices). That is what makes an
/// insertion at the curve's own **domain end** (`value == knots[count]`) correct:
/// the new copy belongs immediately after the existing ones, so the span is that
/// last copy — which for a non-clamped end lies at `count` or beyond, not at
/// `count - 1`. Capping the span at `count - 1` instead produces a curve whose
/// end value changes (verified by the non-clamped tests below), because the
/// endpoint of a non-clamped B-spline is not a control point.
///
/// The index bounds hold by construction: `count` is always inside the
/// multiplicity block of `knots[count]` when `value == knots[count]`, so
/// `span - multiplicity <= count - 1` and both `homogeneous[index]` and
/// `knots[index + degree]` stay in range. The check below refuses rather than
/// panicking if that ever stops being true.
pub(crate) fn insert_knot_once(
    knots: &mut Vec<f64>,
    homogeneous: &mut Vec<[f64; 4]>,
    degree: usize,
    value: f64,
) -> CadResult<()> {
    let count = homogeneous.len();
    debug_assert_eq!(knots.len(), count + degree + 1);
    let mut span = degree;
    while span + 1 < knots.len() && knots[span + 1] <= value {
        span += 1;
    }
    let multiplicity = knot_multiplicity(knots, value);
    if span - multiplicity > count - 1 {
        return Err(CadError::Invariant(format!(
            "SPLINE knot insertion of {value} has span {span} with multiplicity {multiplicity} \
             outside the curve's own indexing"
        )));
    }
    let lower = span as isize - degree as isize;
    let upper = span as isize - multiplicity as isize;
    let mut next: Vec<[f64; 4]> = Vec::with_capacity(count + 1);
    for index in 0..=count {
        let position = index as isize;
        if position <= lower {
            next.push(homogeneous[index]);
        } else if position > upper {
            next.push(homogeneous[index - 1]);
        } else {
            let denominator = knots[index + degree] - knots[index];
            let alpha = if denominator != 0.0 {
                (value - knots[index]) / denominator
            } else {
                0.0
            };
            let mut point = [0.0; 4];
            for channel in 0..4 {
                point[channel] = alpha * homogeneous[index][channel]
                    + (1.0 - alpha) * homogeneous[index - 1][channel];
            }
            next.push(point);
        }
    }
    let mut next_knots = Vec::with_capacity(knots.len() + 1);
    next_knots.extend_from_slice(&knots[..=span]);
    next_knots.push(value);
    next_knots.extend_from_slice(&knots[span + 1..]);
    *knots = next_knots;
    *homogeneous = next;
    Ok(())
}
/// The minimum of `|C(t) − target|` inside `[lower, upper]`, by bisection on
/// `g(t) = (C(t) − P)·C'(t)`.
///
/// `g` changes sign at the minimum and only there inside a bracket that contains
/// one turning point, so bisection is unconditionally stable; no second derivative
/// is needed (the rational `C'` already comes from the source weights). When the
/// distance is monotone over the whole bracket the minimum is an end, which is
/// returned directly — the caller keeps those ends as candidates anyway.
pub(crate) fn refine_minimum(curve: &NurbsCurve, target: Point3, lower: f64, upper: f64) -> f64 {
    let (t_min, t_max) = curve.domain();
    let resolution = (t_max - t_min) * INVERSION_PARAM_RELATIVE_TOL;
    let derivative = |parameter: f64| {
        dot(
            sub(curve.evaluate(parameter), target),
            curve.tangent(parameter),
        )
    };
    let mut lower = lower;
    let mut upper = upper;
    let at_lower = derivative(lower);
    let at_upper = derivative(upper);
    if !at_lower.is_finite() || !at_upper.is_finite() {
        return 0.5 * (lower + upper);
    }
    if at_lower >= 0.0 {
        return lower;
    }
    if at_upper <= 0.0 {
        return upper;
    }
    for _ in 0..INVERSION_BISECTION_ITERATIONS {
        let middle = 0.5 * (lower + upper);
        if upper - lower <= resolution || middle <= lower || middle >= upper {
            break;
        }
        let at_middle = derivative(middle);
        if at_middle.is_finite() && at_middle < 0.0 {
            lower = middle;
        } else {
            upper = middle;
        }
    }
    0.5 * (lower + upper)
}
