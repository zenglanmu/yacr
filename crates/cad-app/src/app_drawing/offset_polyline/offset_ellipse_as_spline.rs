#![allow(unused_imports, unused_macros)]
use super::*;

/// Offset an `ELLIPSE` (full) or an elliptical arc into a spline.
///
/// `distance = Some(d)` is the fixed-distance prompt; `None` lets
/// `side_point` define the distance (the bare/`Through` behaviour). The side
/// point also selects the side in both cases.
#[allow(clippy::too_many_arguments)]
pub(crate) fn offset_ellipse_as_spline(
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
    side_point: Point3,
    distance_override: Option<f64>,
) -> CadResult<(SemanticGeometry, f64)> {
    let tol = offset_tolerance();
    let major_len = length(major_axis);
    if !is_finite_point(center)
        || !is_finite_point(side_point)
        || !major_len.is_finite()
        || major_len <= tol
        || !ratio.is_finite()
        || ratio.abs() <= tol
        || !start.is_finite()
        || !sweep.is_finite()
    {
        return Err(CadError::InvalidInput(
            "OFFSET ellipse: source parameters must be finite and non-degenerate".into(),
        ));
    }
    let span = sweep.abs();
    let full_turn = std::f64::consts::TAU;
    if span <= tol || span > full_turn + tol {
        return Err(CadError::Unsupported(format!(
            "OFFSET offset.ellipse_span: an elliptical arc sweep of {sweep} is not a storable \
             span (0 < |sweep| <= 2π)"
        )));
    }
    let unit_normal = if length(normal) <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET ellipse: source plane normal is degenerate".into(),
        ));
    } else {
        normalize(normal)
    };
    let major = scale(major_axis, 1.0 / major_len);
    let minor_dir = normalize(cross(unit_normal, major));
    if !is_finite_point(minor_dir) || length(minor_dir) <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET ellipse: source plane frame is degenerate".into(),
        ));
    }
    let minor = scale(minor_dir, major_len * ratio.abs());
    let point_at = |angle: f64| {
        add(
            center,
            add(scale(major_axis, angle.cos()), scale(minor, angle.sin())),
        )
    };
    let outward_at = |angle: f64| {
        let tangent = add(scale(major_axis, -angle.sin()), scale(minor, angle.cos()));
        let outward = cross(tangent, unit_normal);
        (length(tangent) > tol && length(outward) > tol).then(|| normalize(outward))
    };
    let scale_extent = major_len.max(major_len * ratio.abs());
    let steps = sample_steps(span, scale_extent);
    let mut samples = Vec::with_capacity(steps + 1);
    let mut normals = Vec::with_capacity(steps + 1);
    for index in 0..=steps {
        let angle = start + sweep * (index as f64) / (steps as f64);
        let Some(outward) = outward_at(angle) else {
            return Err(CadError::Unsupported(
                "OFFSET offset.collapsed: the ellipse has a point with no offset direction".into(),
            ));
        };
        samples.push(point_at(angle));
        normals.push(outward);
    }
    let (signed, applied) =
        pick_side_and_distance(&samples, &normals, side_point, distance_override, tol)?;
    let offsets = samples
        .iter()
        .zip(&normals)
        .map(|(point, outward)| add(*point, scale(*outward, signed)))
        .collect();
    let geometry = spline_through_points(offsets)?;
    if span >= full_turn - tol {
        require_no_closed_self_intersection(&geometry, unit_normal, tol)?;
    }
    Ok((geometry, applied))
}
/// Offset a `SPLINE` into a new spline through sampled offset points.
///
/// The source must be **planar**: a general 3D spline has no single offset
/// plane, so a non-planar spline is refused by name (`offset.non_planar`). The
/// plane comes from the control polygon (or, for a collinear control polygon,
/// from the first tangent and the side point exactly like the LINE arm).
pub(crate) fn offset_spline_as_spline(
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
    side_point: Point3,
    distance_override: Option<f64>,
) -> CadResult<(SemanticGeometry, f64)> {
    let tol = offset_tolerance();
    let count = control_points.len();
    if count < 2 || !control_points.iter().all(|point| is_finite_point(*point)) {
        return Err(CadError::InvalidInput(
            "OFFSET source SPLINE needs at least two finite control points".into(),
        ));
    }
    let degree_usize = degree as usize;
    if degree_usize == 0 || count < degree_usize + 1 {
        return Err(CadError::InvalidInput(format!(
            "OFFSET source SPLINE degree {degree} is not indexable with {count} control points"
        )));
    }
    let expanded_knots = if knots.is_empty() {
        clamped_uniform_knots(count, degree_usize)
    } else {
        knots.to_vec()
    };
    let curve = NurbsCurve::new(
        degree_usize,
        control_points.to_vec(),
        expanded_knots,
        weights.to_vec(),
    )?;
    let (t0, t1) = curve.domain();
    if t1 <= t0 {
        return Err(CadError::InvalidInput(
            "OFFSET source SPLINE has an empty parameter domain".into(),
        ));
    }
    // The plane comes from the control polygon; a non-planar one is refused.
    let mut normal: Option<Point3> = None;
    let sine_tol = turn_sine_tolerance();
    for index in 0..count.saturating_sub(2) {
        let turn = cross(
            sub(control_points[index + 1], control_points[index]),
            sub(control_points[index + 2], control_points[index]),
        );
        if length(turn) > sine_tol {
            normal = Some(normalize(turn));
            break;
        }
    }
    let normal = match normal {
        Some(normal) => {
            let base = control_points[0];
            for (index, point) in control_points.iter().enumerate() {
                if dot(sub(*point, base), normal).abs() > tol {
                    return Err(CadError::Unsupported(format!(
                        "OFFSET offset.non_planar: SPLINE control point {index} is off the curve's \
                         own plane; a non-planar spline has no single offset side"
                    )));
                }
            }
            normal
        }
        None => {
            // Collinear control polygon: the plane is the tangent plus the pick.
            let tangent = spline_tangent(&curve, t0, t0, t1, tol)?;
            let toward = sub(side_point, control_points[0]);
            if length(cross(tangent, toward)) <= sine_tol {
                return Err(CadError::InvalidInput(
                    "OFFSET distance must be positive; pick a point off the spline".into(),
                ));
            }
            normalize(cross(tangent, toward))
        }
    };
    let polygon_len: f64 = control_points
        .windows(2)
        .map(|pair| length(sub(pair[1], pair[0])))
        .sum();
    let steps = sample_steps(
        std::f64::consts::TAU,
        polygon_len.max(length(sub(control_points[1], control_points[0]))),
    );
    let mut samples = Vec::with_capacity(steps + 1);
    let mut normals = Vec::with_capacity(steps + 1);
    for index in 0..=steps {
        let t = t0 + (t1 - t0) * (index as f64) / (steps as f64);
        let tangent = spline_tangent(&curve, t, t0, t1, tol)?;
        let outward = cross(tangent, normal);
        if length(outward) <= sine_tol {
            return Err(CadError::Unsupported(
                "OFFSET offset.collapsed: the spline has a point with no offset direction".into(),
            ));
        }
        samples.push(curve.evaluate(t));
        normals.push(normalize(outward));
    }
    let (signed, applied) =
        pick_side_and_distance(&samples, &normals, side_point, distance_override, tol)?;
    let offsets = samples
        .iter()
        .zip(&normals)
        .map(|(point, outward)| add(*point, scale(*outward, signed)))
        .collect();
    let geometry = spline_through_points(offsets)?;
    let closed = length(sub(samples[samples.len() - 1], samples[0])) <= tol.max(polygon_len * 1e-6);
    if closed {
        require_no_closed_self_intersection(&geometry, normal, tol)?;
    }
    Ok((geometry, applied))
}
/// The finite-difference tangent of a spline at `t`.
pub(crate) fn spline_tangent(
    curve: &NurbsCurve,
    t: f64,
    t0: f64,
    t1: f64,
    tol: f64,
) -> CadResult<Point3> {
    let span = t1 - t0;
    let h = (span * 1e-6).max(span * 1e-12);
    let (a, b) = if t - h < t0 {
        (t, (t + h).min(t1))
    } else if t + h > t1 {
        ((t - h).max(t0), t)
    } else {
        (t - h, t + h)
    };
    let tangent = sub(curve.evaluate(b), curve.evaluate(a));
    let len = length(tangent);
    if !len.is_finite() || len <= tol {
        return Err(CadError::Unsupported(
            "OFFSET offset.collapsed: the spline has no tangent at a sampled parameter".into(),
        ));
    }
    Ok(scale(tangent, 1.0 / len))
}
/// The pick's side sign and the applied distance for a sampled curve.
pub(crate) fn pick_side_and_distance(
    samples: &[Point3],
    normals: &[Point3],
    side_point: Point3,
    distance_override: Option<f64>,
    tol: f64,
) -> CadResult<(f64, f64)> {
    let mut best: Option<(f64, f64)> = None;
    for (point, outward) in samples.iter().zip(normals) {
        let toward = sub(side_point, *point);
        let distance = length(toward);
        if best.map(|(current, _)| distance < current).unwrap_or(true) {
            best = Some((distance, dot(toward, *outward)));
        }
    }
    let (_, signed_pick) = best.unwrap_or((0.0, 0.0));
    let signed = match distance_override {
        Some(requested) => {
            if signed_pick.abs() <= tol {
                return Err(CadError::InvalidInput(
                    "OFFSET side point must not lie on the curve when a distance is given".into(),
                ));
            }
            signed_pick.signum() * requested
        }
        None => signed_pick,
    };
    let applied = signed.abs();
    if !applied.is_finite() || applied <= tol {
        return Err(CadError::InvalidInput(
            "OFFSET distance must be positive; pick a point off the curve".into(),
        ));
    }
    Ok((signed, applied))
}
/// Refuse a **closed** offset ring whose sampled curve crosses itself.
///
/// Closed self-intersection behaviour is not documented by Autodesk, so this
/// build does not trim/fill/merge the ring: it reports the named refusal
/// `offset.self_intersection` and writes nothing. The check samples the result
/// (tolerance `32 ×` the predicate tolerance, at most 512 segments) and looks
/// for a proper crossing between non-adjacent ring segments.
pub(crate) fn require_no_closed_self_intersection(
    geometry: &SemanticGeometry,
    normal: Point3,
    tol: f64,
) -> CadResult<()> {
    let params = TessellationParams {
        tolerance: (tol * 32.0).max(1e-6),
        max_segments: 512,
        min_segments: 16,
    };
    let mut samples = tessellate_geometry(geometry, params);
    if samples.len() < 4 {
        return Ok(());
    }
    if length(sub(samples[samples.len() - 1], samples[0])) <= tol * 4.0 {
        samples.pop();
    }
    let ring = samples.len();
    if ring < 4 {
        return Ok(());
    }
    let (ax, ay, _) = arbitrary_axis(normal);
    let projected: Vec<(f64, f64)> = samples.iter().map(|p| (dot(*p, ax), dot(*p, ay))).collect();
    for i in 0..ring {
        let a0 = projected[i];
        let a1 = projected[(i + 1) % ring];
        for j in (i + 1)..ring {
            // Adjacent ring segments share a vertex; that is not a crossing.
            if (i + 1) % ring == j || (j + 1) % ring == i {
                continue;
            }
            if segments_properly_cross(a0, a1, projected[j], projected[(j + 1) % ring]) {
                return Err(CadError::Unsupported(
                    "OFFSET offset.self_intersection: the offset ring crosses itself; closed \
                     self-intersection behaviour is not documented, so this build refuses rather \
                     than trimming or filling the result"
                        .into(),
                ));
            }
        }
    }
    Ok(())
}
/// A proper crossing of two 2D segments (interior intersection, not a shared end).
pub(crate) fn segments_properly_cross(
    a0: (f64, f64),
    a1: (f64, f64),
    b0: (f64, f64),
    b1: (f64, f64),
) -> bool {
    const EPS: f64 = 1e-9;
    let cross2 = |p: (f64, f64), q: (f64, f64)| p.0 * q.1 - p.1 * q.0;
    let r = (a1.0 - a0.0, a1.1 - a0.1);
    let s = (b1.0 - b0.0, b1.1 - b0.1);
    let denominator = cross2(r, s);
    if denominator.abs() <= EPS {
        return false;
    }
    let delta = (b0.0 - a0.0, b0.1 - a0.1);
    let t = cross2(delta, s) / denominator;
    let u = cross2(delta, r) / denominator;
    t > EPS && t < 1.0 - EPS && u > EPS && u < 1.0 - EPS
}
