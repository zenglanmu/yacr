#![allow(unused_imports, unused_macros)]
use super::*;

/// The mark positions for `segments` equal arc-length divisions of `geometry`
/// (each with the curve's local tangent angle), plus whether the curve is
/// closed/periodic.
pub(crate) fn division_points(
    geometry: &SemanticGeometry,
    segments: usize,
) -> CadResult<(Vec<(Point3, f64)>, bool)> {
    match geometry {
        // LINE/ARC/CIRCLE: the shared parameter model, whose `point_at` is
        // arc-length proportional for these kinds. A periodic curve (a CIRCLE, or
        // an ARC of exactly one turn) has no interior, so its marks include the
        // start parameter.
        SemanticGeometry::Line { .. }
        | SemanticGeometry::Arc { .. }
        | SemanticGeometry::Circle { .. } => {
            let curve = TargetCurve::new(
                geometry,
                "DIVIDE",
                "LINE, ARC, CIRCLE, SPLINE, ELLIPSE or LWPOLYLINE",
            )?;
            let length = curve.length();
            let eps = cut_tolerance();
            if !length.is_finite() || length <= eps {
                return Err(refusal(
                    "divide.degenerate",
                    format!(
                        "the DIVIDE target {} has no measurable length",
                        curve.label()
                    ),
                ));
            }
            let closed = curve.is_periodic();
            let count = if closed { segments } else { segments - 1 };
            let first = if closed { 0 } else { 1 };
            let marks = (first..first + count)
                .map(|k| {
                    let u = k as f64 / segments as f64;
                    (
                        curve.point_at(u),
                        curve_tangent_angle(&curve, u).unwrap_or(0.0),
                    )
                })
                .collect();
            Ok((marks, closed))
        }
        // SPLINE: sample the exact curve, build a chord-length table and invert
        // it. The raw knot parameter is deliberately never used as "length".
        SemanticGeometry::Spline { .. } => {
            let curve = TargetCurve::new(
                geometry,
                "DIVIDE",
                "LINE, ARC, CIRCLE, SPLINE, ELLIPSE or LWPOLYLINE",
            )?;
            sampled_marks(|u| curve.point_at(u), false, segments)
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => ellipse_division_points(
            *center,
            *normal,
            *major_axis,
            *ratio,
            *start,
            *sweep,
            segments,
        ),
        // A LWPOLYLINE: exact straight chords and exact circular bulges.
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            if points.iter().any(|point| !is_finite_point(*point)) {
                return Err(refusal(
                    "divide.degenerate",
                    "DIVIDE polyline vertices must be finite",
                ));
            }
            let curve = PolylineCurve::new(points, bulges, *closed, "divide")?;
            let total = curve.total_length();
            let eps = cut_tolerance();
            if !total.is_finite() || total <= eps {
                return Err(refusal(
                    "divide.degenerate",
                    "DIVIDE polyline has no measurable length",
                ));
            }
            let count = if *closed { segments } else { segments - 1 };
            let first = if *closed { 0 } else { 1 };
            let marks = (first..first + count)
                .map(|k| {
                    let distance = total * k as f64 / segments as f64;
                    (
                        curve.point_at_distance(distance),
                        curve.tangent_angle_at_distance(distance).unwrap_or(0.0),
                    )
                })
                .collect();
            Ok((marks, *closed))
        }
        other => Err(CadError::Unsupported(format!(
            "DIVIDE supports LINE, ARC, CIRCLE, SPLINE, ELLIPSE and LWPOLYLINE only; {} is not \
             supported",
            kind_name(other)
        ))),
    }
}
/// The path kinds an ARRAYPATH distribution supports (exactly DIVIDE's set).
pub(crate) const ARRAY_PATH_KINDS: &str = "LINE, ARC, CIRCLE, SPLINE, ELLIPSE or LWPOLYLINE";
/// Whether a path wraps onto itself at `fraction == 1.0`, so its last position
/// would duplicate its first one.
///
/// CIRCLE, an ARC of exactly one turn, an ELLIPSE (or elliptical arc) of exactly
/// one turn, and a closed LWPOLYLINE are periodic. A SPLINE is **not** periodic
/// here: DIVIDE splits its stored knot domain as an open interval and does not
/// read the SPLINE closed flag, so it keeps the open curve's seam semantics (the
/// same declared rule [`TargetCurve::is_periodic`] uses for TRIM).
pub(crate) fn path_is_periodic(geometry: &SemanticGeometry) -> bool {
    match geometry {
        SemanticGeometry::Circle { .. } => true,
        SemanticGeometry::Arc { sweep, .. } => sweep.abs() >= std::f64::consts::TAU - 1e-9,
        SemanticGeometry::Ellipse { sweep, .. } => sweep.abs() >= std::f64::consts::TAU - 1e-9,
        SemanticGeometry::Polyline { closed, .. } => *closed,
        _ => false,
    }
}
/// The equal-arc-length positions along `geometry` for an ARRAYPATH.
///
/// ## Position fractions
///
/// * `count == 1` — the single position is the path start (`fraction == 0`).
/// * **periodic** path (CIRCLE, a full-turn ARC, a full ELLIPSE, a closed
///   LWPOLYLINE) — the positions are `i / count`, `i in 0..count`. There is
///   **no seam duplicate**: `point_at(1.0)` is `point_at(0.0)` for these kinds,
///   so the old `i / (count - 1)` rule put `count - 1` distinct copies plus one
///   coincident copy on the start (and `count == 2` on a circle collapsed both
///   copies to one point).
/// * every other (open) path — the positions are `i / (count - 1)`, **both ends
///   included**.
///
/// Each position carries the curve's local XY tangent angle in radians, or
/// `None` when the path has no in-plane (XY) tangent there (a purely vertical
/// LINE/polyline segment): `ALIGN` cannot orient a copy then and the command
/// refuses `arraypath.no_plane_tangent` instead of fabricating an angle.
///
/// The supported kinds and the underlying curve model are exactly
/// [`division_points`]'s; every other kind and a path with no measurable length
/// is an explicit refusal, never a fabricated position.
pub(crate) fn path_distribution(
    geometry: &SemanticGeometry,
    count: usize,
) -> CadResult<Vec<(Point3, Option<f64>)>> {
    if count == 0 {
        return Err(refusal(
            "arraypath.invalid_count",
            "ARRAYPATH needs a positive position count",
        ));
    }
    let periodic = path_is_periodic(geometry);
    let fractions: Vec<f64> = if count == 1 {
        vec![0.0]
    } else if periodic {
        (0..count)
            .map(|index| index as f64 / count as f64)
            .collect()
    } else {
        (0..count)
            .map(|index| index as f64 / (count - 1) as f64)
            .collect()
    };
    match geometry {
        SemanticGeometry::Line { .. }
        | SemanticGeometry::Arc { .. }
        | SemanticGeometry::Circle { .. } => {
            let curve = TargetCurve::new(geometry, "ARRAYPATH", ARRAY_PATH_KINDS)?;
            let length = curve.length();
            let eps = cut_tolerance();
            if !length.is_finite() || length <= eps {
                return Err(path_degenerate("LINE/ARC/CIRCLE"));
            }
            Ok(fractions
                .iter()
                .map(|&u| (curve.point_at(u), curve_tangent_angle(&curve, u)))
                .collect())
        }
        SemanticGeometry::Spline { .. } => {
            let curve = TargetCurve::new(geometry, "ARRAYPATH", ARRAY_PATH_KINDS)?;
            sampled_path_positions(|u| curve.point_at(u), &fractions)
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            let point_at =
                ellipse_path_point_at(*center, *normal, *major_axis, *ratio, *start, *sweep)?;
            sampled_path_positions(point_at, &fractions)
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            if points.iter().any(|point| !is_finite_point(*point)) {
                return Err(refusal(
                    "arraypath.degenerate",
                    "ARRAYPATH polyline vertices must be finite",
                ));
            }
            let curve = PolylineCurve::new(points, bulges, *closed, "arraypath")?;
            let total = curve.total_length();
            let eps = cut_tolerance();
            if !total.is_finite() || total <= eps {
                return Err(path_degenerate("LWPOLYLINE"));
            }
            Ok(fractions
                .iter()
                .map(|&fraction| {
                    let distance = total * fraction;
                    (
                        curve.point_at_distance(distance),
                        curve.tangent_angle_at_distance(distance),
                    )
                })
                .collect())
        }
        other => Err(CadError::Unsupported(format!(
            "ARRAYPATH supports LINE, ARC, CIRCLE, SPLINE, ELLIPSE and LWPOLYLINE only; {} is not \
             supported",
            kind_name(other)
        ))),
    }
}
/// The `arraypath.degenerate` refusal for a path with no measurable length.
pub(crate) fn path_degenerate(kind: &str) -> CadError {
    refusal(
        "arraypath.degenerate",
        format!("the ARRAYPATH path {kind} has no measurable length"),
    )
}
/// Equal-arc-length positions on a sampled curve at the given normalized
/// distances, each with its local XY tangent angle (or `None` when the sampled
/// curve has no in-plane tangent there).
pub(crate) fn sampled_path_positions(
    point_at: impl Fn(f64) -> Point3,
    fractions: &[f64],
) -> CadResult<Vec<(Point3, Option<f64>)>> {
    let table = ArcLengthTable::sample(&point_at);
    let total = table.total();
    let eps = cut_tolerance();
    if !total.is_finite() || total <= eps {
        return Err(path_degenerate("sampled"));
    }
    let h = 1e-6;
    Ok(fractions
        .iter()
        .map(|&fraction| {
            let u = table.parameter_at(total * fraction);
            (
                point_at(u),
                direction_angle(point_at(u + h), point_at(u - h)),
            )
        })
        .collect())
}
/// The validated ELLIPSE parameter mapping used by [`path_distribution`].
pub(crate) fn ellipse_path_point_at(
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> CadResult<impl Fn(f64) -> Point3> {
    let eps = cut_tolerance();
    let major_len = cad_geometry::length(major_axis);
    let normal_len = cad_geometry::length(normal);
    let ratio = ratio.abs();
    if !major_len.is_finite()
        || major_len <= eps
        || !normal_len.is_finite()
        || normal_len <= eps
        || !ratio.is_finite()
        || ratio <= eps
        || !sweep.is_finite()
        || sweep.abs() <= eps
    {
        return Err(path_degenerate("ELLIPSE"));
    }
    if sweep.abs() > std::f64::consts::TAU + 1e-9 {
        return Err(refusal(
            "arraypath.degenerate",
            format!("the ARRAYPATH path ELLIPSE sweeps more than one full turn: {sweep}"),
        ));
    }
    let unit_major = cad_geometry::scale(major_axis, 1.0 / major_len);
    let cross = cad_geometry::cross(normal, unit_major);
    let cross_len = cad_geometry::length(cross);
    if !cross_len.is_finite() || cross_len <= eps {
        return Err(path_degenerate("ELLIPSE"));
    }
    let unit_minor = cad_geometry::scale(cross, 1.0 / cross_len);
    let minor = cad_geometry::scale(unit_minor, major_len * ratio);
    Ok(move |u: f64| {
        let angle = start + sweep * u;
        Point3 {
            x: center.x + angle.cos() * major_axis.x + angle.sin() * minor.x,
            y: center.y + angle.cos() * major_axis.y + angle.sin() * minor.y,
            z: center.z + angle.cos() * major_axis.z + angle.sin() * minor.z,
        }
    })
}
/// The equal-arc-length marks of an ELLIPSE (or elliptical arc).
pub(crate) fn ellipse_division_points(
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
    segments: usize,
) -> CadResult<(Vec<(Point3, f64)>, bool)> {
    let eps = cut_tolerance();
    let major_len = cad_geometry::length(major_axis);
    let normal_len = cad_geometry::length(normal);
    let ratio = ratio.abs();
    if !major_len.is_finite()
        || major_len <= eps
        || !normal_len.is_finite()
        || normal_len <= eps
        || !ratio.is_finite()
        || ratio <= eps
        || !sweep.is_finite()
        || sweep.abs() <= eps
    {
        return Err(refusal(
            "divide.degenerate",
            "the DIVIDE target ELLIPSE has no measurable length",
        ));
    }
    if sweep.abs() > std::f64::consts::TAU + 1e-9 {
        return Err(refusal(
            "divide.degenerate",
            format!("the DIVIDE target ELLIPSE sweeps more than one full turn: {sweep}"),
        ));
    }
    let unit_major = cad_geometry::scale(major_axis, 1.0 / major_len);
    let cross = cad_geometry::cross(normal, unit_major);
    let cross_len = cad_geometry::length(cross);
    if !cross_len.is_finite() || cross_len <= eps {
        return Err(refusal(
            "divide.degenerate",
            "the DIVIDE target ELLIPSE has a degenerate minor axis",
        ));
    }
    let unit_minor = cad_geometry::scale(cross, 1.0 / cross_len);
    let minor = cad_geometry::scale(unit_minor, major_len * ratio);
    let point_at = |u: f64| {
        let angle = start + sweep * u;
        Point3 {
            x: center.x + angle.cos() * major_axis.x + angle.sin() * minor.x,
            y: center.y + angle.cos() * major_axis.y + angle.sin() * minor.y,
            z: center.z + angle.cos() * major_axis.z + angle.sin() * minor.z,
        }
    };
    let closed = sweep.abs() >= std::f64::consts::TAU - 1e-9;
    sampled_marks(point_at, closed, segments)
}
