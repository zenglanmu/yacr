#![allow(unused_imports, unused_macros)]
use super::*;

/// Build the lengthened geometry, returning it with the old/new lengths and
/// whether the stored curve actually changed.
pub(crate) fn lengthen_geometry(
    geometry: &SemanticGeometry,
    settings: &LengthenSettings,
    dynamic: Option<[Point3; 2]>,
    pick: Option<Point3>,
) -> CadResult<(SemanticGeometry, f64, f64, bool)> {
    let eps = cut_tolerance();
    match geometry {
        SemanticGeometry::Line { start, end } => {
            let old = distance(*start, *end);
            if !old.is_finite() || old <= eps {
                return Err(refusal(
                    "lengthen.degenerate",
                    "the LENGTHEN target LINE has no measurable length",
                ));
            }
            let (new_start, new_end) = if settings.mode == LengthenMode::Dynamic {
                let points = dynamic.ok_or_else(|| {
                    refusal(
                        "lengthen.invalid_payload",
                        "the dynamic LENGTHEN mode needs two picked points",
                    )
                })?;
                dynamic_line(*start, *end, points)?
            } else {
                let new = new_line_length(old, settings)?;
                let unit = Point3 {
                    x: (end.x - start.x) / old,
                    y: (end.y - start.y) / old,
                    z: (end.z - start.z) / old,
                };
                // The endpoint nearest the pick (the far end when there is no
                // pick) moves; the other endpoint is kept fixed.
                if pick.is_some_and(|point| distance(point, *start) < distance(point, *end)) {
                    let new_start = Point3 {
                        x: end.x - unit.x * new,
                        y: end.y - unit.y * new,
                        z: end.z - unit.z * new,
                    };
                    if !is_finite_point(new_start) {
                        return Err(refusal(
                            "lengthen.non_positive",
                            "the LENGTHEN result is not finite",
                        ));
                    }
                    (new_start, *end)
                } else {
                    let new_end = Point3 {
                        x: start.x + unit.x * new,
                        y: start.y + unit.y * new,
                        z: start.z + unit.z * new,
                    };
                    if !is_finite_point(new_end) {
                        return Err(refusal(
                            "lengthen.non_positive",
                            "the LENGTHEN result is not finite",
                        ));
                    }
                    (*start, new_end)
                }
            };
            let new = distance(new_start, new_end);
            if !new.is_finite() || new <= eps {
                return Err(refusal(
                    "lengthen.non_positive",
                    "the LENGTHEN result has no measurable length",
                ));
            }
            let changed = distance(new_start, *start) > eps || distance(new_end, *end) > eps;
            Ok((
                SemanticGeometry::Line {
                    start: new_start,
                    end: new_end,
                },
                old,
                new,
                changed,
            ))
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let radius = radius.abs();
            if !radius.is_finite() || radius <= eps {
                return Err(refusal(
                    "lengthen.degenerate",
                    "the LENGTHEN target ARC has no measurable length",
                ));
            }
            let old = radius * sweep.abs();
            if !old.is_finite() || old <= eps {
                return Err(refusal(
                    "lengthen.degenerate",
                    "the LENGTHEN target ARC has no measurable length",
                ));
            }
            let (ax, ay, _) = cad_geometry::arbitrary_axis(*normal);
            let end_angle = start + sweep;
            let start_point = arc_point(*center, ax, ay, radius, *start);
            let end_point = arc_point(*center, ax, ay, radius, end_angle);
            let move_start =
                pick.is_some_and(|point| distance(point, start_point) < distance(point, end_point));
            let (new_start, new_sweep) = match settings.mode {
                LengthenMode::Dynamic => {
                    let points = dynamic.ok_or_else(|| {
                        refusal(
                            "lengthen.invalid_payload",
                            "the dynamic LENGTHEN mode needs two picked points",
                        )
                    })?;
                    dynamic_arc(*center, *normal, radius, *start, *sweep, points)?
                }
                // TOT on an ARC is the included angle in degrees, not a length.
                LengthenMode::Total => {
                    let angle = settings.value.to_radians();
                    if !angle.is_finite() {
                        return Err(refusal(
                            "lengthen.invalid_value",
                            format!("LENGTHEN Total angle is not finite: {angle} rad"),
                        ));
                    }
                    let new_sweep = sweep.signum() * angle.abs();
                    if move_start {
                        (end_angle - new_sweep, new_sweep)
                    } else {
                        (*start, new_sweep)
                    }
                }
                _ => {
                    let new = new_line_length(old, settings)?;
                    let new_sweep = sweep.signum() * new / radius;
                    if move_start {
                        (end_angle - new_sweep, new_sweep)
                    } else {
                        (*start, new_sweep)
                    }
                }
            };
            if !new_sweep.is_finite() || new_sweep.abs() <= eps {
                return Err(refusal(
                    "lengthen.non_positive",
                    "the LENGTHEN result would have no sweep",
                ));
            }
            if new_sweep.abs() > TAU + 1e-9 {
                return Err(refusal(
                    "lengthen.sweep_overflow",
                    format!(
                        "the LENGTHEN result sweeps {:.9} rad, more than one full turn ({TAU}); \
                         it is refused rather than wrapped",
                        new_sweep.abs()
                    ),
                ));
            }
            let new = radius * new_sweep.abs();
            let changed = (new_start - *start).abs() > 1e-12 || (new_sweep - *sweep).abs() > 1e-12;
            // Keep centre/normal/radius; the selected end moves. A sweep of exactly
            // one turn stays an ARC (never silently a CIRCLE).
            Ok((
                SemanticGeometry::Arc {
                    center: *center,
                    normal: *normal,
                    radius,
                    start: new_start,
                    sweep: new_sweep,
                },
                old,
                new,
                changed,
            ))
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => lengthen_polyline(points, bulges, *closed, settings, pick),
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => lengthen_ellipse(
            *center,
            *normal,
            *major_axis,
            *ratio,
            *start,
            *sweep,
            settings,
            pick,
        ),
        SemanticGeometry::Spline { .. } => lengthen_spline(geometry, settings, dynamic, pick),
        // A closed object has no ends to move: it is unaffected by LENGTHEN.
        SemanticGeometry::Circle { .. } => Err(refusal(
            "lengthen.closed",
            "LENGTHEN does not affect a closed object such as a CIRCLE",
        )),
        other => Err(CadError::Unsupported(format!(
            "LENGTHEN supports LINE, ARC, ELLIPSE, open SPLINE and open LWPOLYLINE only; {} is \
             not supported",
            kind_name(other)
        ))),
    }
}
/// The new length of a LINE, or of an ARC before converting it to a sweep.
///
/// Requires a finite, strictly positive result: a zero/negative length has no
/// direction and is refused (`lengthen.non_positive`), never clamped.
pub(crate) fn new_line_length(old: f64, settings: &LengthenSettings) -> CadResult<f64> {
    let eps = cut_tolerance();
    let new = match settings.mode {
        LengthenMode::Delta => old + settings.value,
        LengthenMode::Percent => old * settings.value / 100.0,
        LengthenMode::Total => settings.value,
        LengthenMode::Dynamic => {
            return Err(refusal(
                "lengthen.invalid_payload",
                "the dynamic LENGTHEN mode is resolved from its points, not a scalar length",
            ))
        }
    };
    if !new.is_finite() || new <= eps {
        return Err(refusal(
            "lengthen.non_positive",
            format!(
                "LENGTHEN {} produces the non-positive length {new} (old length {old})",
                settings.mode.name()
            ),
        ));
    }
    Ok(new)
}
/// The dynamic LINE endpoints: the picked new-end point projected onto the
/// line, with the nearer end moved.
pub(crate) fn dynamic_line(
    start: Point3,
    end: Point3,
    points: [Point3; 2],
) -> CadResult<(Point3, Point3)> {
    let eps = cut_tolerance();
    let new_point = points[1];
    let d = Point3 {
        x: end.x - start.x,
        y: end.y - start.y,
        z: end.z - start.z,
    };
    let len2 = d.x * d.x + d.y * d.y + d.z * d.z;
    if !len2.is_finite() || len2 <= 0.0 {
        return Err(refusal(
            "lengthen.degenerate",
            "the dynamic LENGTHEN LINE has no measurable length",
        ));
    }
    let t = ((new_point.x - start.x) * d.x
        + (new_point.y - start.y) * d.y
        + (new_point.z - start.z) * d.z)
        / len2;
    if !t.is_finite() {
        return Err(refusal(
            "lengthen.projection_failed",
            "the dynamic LENGTHEN point has no finite projection onto the line",
        ));
    }
    let projected = Point3 {
        x: start.x + d.x * t,
        y: start.y + d.y * t,
        z: start.z + d.z * t,
    };
    let move_start = distance(new_point, start) < distance(new_point, end);
    let (new_start, new_end) = if move_start {
        (projected, end)
    } else {
        (start, projected)
    };
    let length = distance(new_start, new_end);
    if !length.is_finite() || length <= eps {
        return Err(refusal(
            "lengthen.non_positive",
            "the dynamic LENGTHEN result has no measurable length",
        ));
    }
    Ok((new_start, new_end))
}
/// The dynamic ARC start/sweep: the picked new-end point projected radially
/// onto the circle, with the nearer end moved.
pub(crate) fn dynamic_arc(
    center: Point3,
    normal: Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    points: [Point3; 2],
) -> CadResult<(f64, f64)> {
    let eps = cut_tolerance();
    let new_point = points[1];
    let (ax, ay, _) = cad_geometry::arbitrary_axis(normal);
    let v = Point3 {
        x: new_point.x - center.x,
        y: new_point.y - center.y,
        z: new_point.z - center.z,
    };
    let rx = cad_geometry::dot(v, ax);
    let ry = cad_geometry::dot(v, ay);
    if !rx.is_finite() || !ry.is_finite() || rx.hypot(ry) <= eps {
        return Err(refusal(
            "lengthen.projection_failed",
            "the dynamic LENGTHEN point lies on the arc axis and has no radial projection",
        ));
    }
    let angle = ry.atan2(rx);
    let end_angle = start + sweep;
    let start_point = arc_point(center, ax, ay, radius, start);
    let end_point = arc_point(center, ax, ay, radius, end_angle);
    let move_start = distance(new_point, start_point) < distance(new_point, end_point);
    let (new_start, new_sweep) = if move_start {
        (angle, signed_sweep(angle, end_angle, sweep.signum()))
    } else {
        (start, signed_sweep(start, angle, sweep.signum()))
    };
    Ok((new_start, new_sweep))
}
pub(crate) fn arc_point(center: Point3, ax: Point3, ay: Point3, radius: f64, angle: f64) -> Point3 {
    Point3 {
        x: center.x + radius * (angle.cos() * ax.x + angle.sin() * ay.x),
        y: center.y + radius * (angle.cos() * ax.y + angle.sin() * ay.y),
        z: center.z + radius * (angle.cos() * ax.z + angle.sin() * ay.z),
    }
}
/// The sweep from `from` to `to` in the direction `sign` (`+1` / `-1`).
pub(crate) fn signed_sweep(from: f64, to: f64, sign: f64) -> f64 {
    if sign >= 0.0 {
        norm_tau(to - from)
    } else {
        -norm_tau(from - to)
    }
}
