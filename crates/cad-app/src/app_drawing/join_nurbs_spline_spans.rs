#![allow(unused_imports, unused_macros)]
use super::*;

/// One SPLINE decomposed into exact Bezier spans (knot insertion, no refit).
pub(crate) fn spline_spans(
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
) -> CadResult<Vec<Span>> {
    let count = control_points.len();
    if count < 2 {
        return Err(invalid(
            "join.degenerate",
            "a SPLINE has too few control points",
        ));
    }
    if !control_points.iter().all(|point| is_finite_point(*point)) {
        return Err(invalid(
            "join.degenerate",
            "a SPLINE has a non-finite control point",
        ));
    }
    let degree = (degree.max(1) as usize).min(count - 1);
    let mut knots = if knots.is_empty() {
        clamped_uniform_knots(count, degree)
    } else {
        knots.to_vec()
    };
    let weights = if weights.is_empty() {
        vec![1.0; count]
    } else {
        weights.to_vec()
    };
    if weights.len() != count {
        return Err(unsupported(
            "join.spline_clamped",
            "a source SPLINE has a weight count that does not match its control points",
        ));
    }
    if knots.len() != count + degree + 1 {
        return Err(unsupported(
            "join.spline_clamped",
            "a source SPLINE has a knot count that does not match its degree",
        ));
    }
    if !knots.iter().all(|knot| knot.is_finite()) {
        return Err(invalid("join.degenerate", "a SPLINE has a non-finite knot"));
    }
    if knots.windows(2).any(|pair| pair[1] < pair[0]) {
        return Err(invalid(
            "join.degenerate",
            "a SPLINE knot vector is not non-decreasing",
        ));
    }
    if weights
        .iter()
        .any(|weight| !weight.is_finite() || *weight <= 0.0)
    {
        return Err(invalid(
            "join.degenerate",
            "a SPLINE has a non-finite or non-positive weight",
        ));
    }
    let first = knots[degree];
    let last = knots[count];
    if last <= first {
        return Err(invalid(
            "join.degenerate",
            "a SPLINE has an empty knot domain",
        ));
    }
    let epsilon = 1e-12;
    if knots[..=degree]
        .iter()
        .any(|knot| (knot - first).abs() > epsilon)
        || knots[count..]
            .iter()
            .any(|knot| (knot - last).abs() > epsilon)
    {
        return Err(unsupported(
            "join.spline_clamped",
            "a source SPLINE is not clamped at both ends; the exact weld needs clamped pieces",
        ));
    }
    // Bezier decomposition: raise every interior knot to multiplicity degree + 1
    // with exact knot insertion (Boehm), which never changes the curve.
    let mut hom = homogeneous(control_points, &weights);
    let mut values: Vec<f64> = Vec::new();
    for knot in &knots {
        if *knot > first && *knot < last && !values.contains(knot) {
            values.push(*knot);
        }
    }
    for value in values {
        loop {
            let multiplicity = knots.iter().filter(|knot| **knot == value).count();
            if multiplicity > degree {
                break;
            }
            insert_knot(&mut knots, &mut hom, degree, value);
        }
    }
    let stride = degree + 1;
    if !hom.len().is_multiple_of(stride) {
        return Err(unsupported(
            "join.spline_clamped",
            "a source SPLINE could not be decomposed into Bezier spans",
        ));
    }
    Ok(hom.chunks(stride).map(dehomogenize).collect())
}
/// Boehm's single knot insertion into a rational B-spline (homogeneous data).
///
/// `value` must already be a knot; one more copy is inserted, so a curve with
/// interior multiplicity `m` gains one control point and stays the same curve.
pub(crate) fn insert_knot(
    knots: &mut Vec<f64>,
    hom: &mut Vec<[f64; 4]>,
    degree: usize,
    value: f64,
) {
    let span = knots
        .iter()
        .rposition(|knot| *knot <= value)
        .expect("an inserted knot comes from the vector");
    let multiplicity = knots[..=span]
        .iter()
        .filter(|knot| (**knot - value).abs() <= 1e-12)
        .count();
    let mut inserted = Vec::with_capacity(hom.len() + 1);
    for index in 0..hom.len() + 1 {
        if index + degree <= span {
            inserted.push(hom[index]);
        } else if index >= span + 1 - multiplicity {
            inserted.push(hom[index - 1]);
        } else {
            let denominator = knots[index + degree] - knots[index];
            let alpha = if denominator.abs() > 1e-300 {
                (value - knots[index]) / denominator
            } else {
                0.0
            };
            let mut entry = [0.0_f64; 4];
            for slot in 0..4 {
                entry[slot] = alpha * hom[index][slot] + (1.0 - alpha) * hom[index - 1][slot];
            }
            inserted.push(entry);
        }
    }
    knots.insert(span + 1, value);
    *hom = inserted;
}
/// Chain the per-source span lists end-to-end (either direction), tolerance
/// `join_tolerance`, never bridging a gap.
pub(crate) fn chain_spans(mut chains: Vec<Vec<Span>>) -> CadResult<Vec<Span>> {
    let tol = join_tolerance();
    let mut current = chains.remove(0);
    while !chains.is_empty() {
        let head = current[0].head();
        let tail = current.last().expect("a chain has spans").tail();
        let mut matched = false;
        for index in 0..chains.len() {
            let chain = &chains[index];
            let chain_head = chain[0].head();
            let chain_tail = chain.last().expect("a chain has spans").tail();
            if distance(chain_head, tail) <= tol {
                current.extend(chains.remove(index));
                matched = true;
                break;
            }
            if distance(chain_tail, tail) <= tol {
                let chain = reversed_chain(chains.remove(index));
                current.extend(chain);
                matched = true;
                break;
            }
            if distance(chain_tail, head) <= tol {
                let mut chain = chains.remove(index);
                chain.extend(current);
                current = chain;
                matched = true;
                break;
            }
            if distance(chain_head, head) <= tol {
                let mut chain = reversed_chain(chains.remove(index));
                chain.extend(current);
                current = chain;
                matched = true;
                break;
            }
        }
        if !matched {
            return Err(invalid(
                "join.not_contiguous",
                "a selected object does not touch the rest of the mixed weld; JOIN does not \
                 bridge gaps",
            ));
        }
    }
    Ok(current)
}
/// Reverse a span chain: the span order and every span's own direction.
pub(crate) fn reversed_chain(mut chain: Vec<Span>) -> Vec<Span> {
    chain.reverse();
    chain.into_iter().map(Span::reversed).collect()
}
/// Assemble the elevated spans into one clamped B-spline.
///
/// Interior junctions get knot multiplicity `degree + 1` and keep the shared
/// endpoint control point on both sides, so the welded curve is exactly the
/// concatenation of its spans (C0 at the junctions, which is what a weld is).
///
/// `closed` only sets the domain flag (DXF group 70 bit 1); the assembled
/// control polygon is the chain's own, so closing does **not** invent a
/// duplicate first/last control point.
pub(crate) fn assemble(spans: &[Span], degree: usize, closed: bool) -> SemanticGeometry {
    let mut control_points = Vec::new();
    let mut weights = Vec::new();
    for span in spans {
        control_points.extend(span.points.iter().copied());
        weights.extend(span.weights.iter().copied());
    }
    let count = spans.len();
    let mut knots = Vec::with_capacity(control_points.len() + degree + 1);
    knots.extend(std::iter::repeat_n(0.0, degree + 1));
    for junction in 1..count {
        knots.extend(std::iter::repeat_n(junction as f64, degree + 1));
    }
    knots.extend(std::iter::repeat_n(count as f64, degree + 1));
    SemanticGeometry::Spline {
        degree: degree as u32,
        knots,
        control_points,
        weights,
        closed,
    }
}
/// Resolve a selection that needs the NURBS weld into one exact SPLINE.
///
/// Called from [`super::super::plan`]'s MULTIPLE classification when the selection
/// contains a SPLINE or an ELLIPSE (the all-polyline-family mixes keep their
/// POLYLINE result), and from the source-object SPLINE branch for every join
/// (including a pure SPLINE selection) that asks to `Close` — the exact
/// concatenation path has no closed form, while this weld can set the stored
/// closed flag.
pub(crate) fn plan_mixed_weld(sources: &[DbEntity], close: bool) -> CadResult<Joined> {
    let mut chains = Vec::with_capacity(sources.len());
    for source in sources {
        let spans = match &source.geometry {
            SemanticGeometry::Line { start, end } => vec![line_span(*start, *end)?],
            SemanticGeometry::Arc {
                center,
                normal,
                radius,
                start,
                sweep,
            } => arc_spans(*center, *normal, *radius, *start, *sweep)?,
            SemanticGeometry::Ellipse {
                center,
                normal,
                major_axis,
                ratio,
                start,
                sweep,
            } => ellipse_spans(*center, *normal, *major_axis, *ratio, *start, *sweep)?,
            SemanticGeometry::Polyline {
                points,
                bulges,
                closed,
                ..
            } => polyline_spans(points, bulges, *closed)?,
            SemanticGeometry::Spline {
                degree,
                knots,
                control_points,
                weights,
                // A closed source spline is already refused before planning
                // (`join.closed_object`); its flag does not affect the weld.
                closed: _,
            } => spline_spans(*degree, knots, control_points, weights)?,
            other => {
                return Err(unsupported(
                    "join.multiple_spline_mix",
                    format!(
                        "{} cannot be welded into an exact SPLINE",
                        class_name(other)
                    ),
                ));
            }
        };
        if spans.is_empty() {
            return Err(invalid(
                "join.degenerate",
                format!("entity {} has no curve to weld", source.id.0),
            ));
        }
        chains.push(spans);
    }
    let chain = chain_spans(chains)?;
    if close {
        // JOIN CLOSE never bridges: the chain ends must already meet, and the
        // assembled control polygon is used as-is (the closed flag is metadata,
        // not a duplicated endpoint).
        let head = chain[0].head();
        let tail = chain.last().expect("a chain has spans").tail();
        if distance(head, tail) > join_tolerance() {
            return Err(invalid(
                "join.not_closed",
                "JOIN CLOSE needs the welded ends to meet; the selection leaves a gap (JOIN \
                 never bridges)",
            ));
        }
    }
    let degree = chain.iter().map(Span::degree).max().unwrap_or(1).max(1);
    let elevated: Vec<Span> = chain.iter().map(|span| span.elevated(degree)).collect();
    Ok(Joined::Raw(Box::new(assemble(&elevated, degree, close))))
}
