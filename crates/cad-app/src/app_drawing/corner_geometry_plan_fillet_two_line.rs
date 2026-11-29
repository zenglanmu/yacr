#![allow(unused_imports, unused_macros)]
use super::*;

/// Plan FILLET of two resolved objects.
pub(crate) fn plan_fillet_two_line(
    first: Curve,
    pick_first: Point3,
    second: Curve,
    pick_second: Point3,
    radius: f64,
    trim: bool,
    tol: f64,
) -> Result<TwoLinePlan, String> {
    if !radius.is_finite() || radius < 0.0 {
        return Err("FILLET.radius_negative: the radius must be finite and non-negative".into());
    }
    // `R = 0` is the sharp corner for every planar pair whose corner is not the
    // line/line one: the pair is trimmed to the nearest intersection and nothing is
    // inserted (`corner_sharp`). LINE↔LINE keeps its documented extend-to-corner
    // form (and the parallel auto-radius rule) below.
    if radius == 0.0
        && !(matches!(first, Curve::Line { .. }) && matches!(second, Curve::Line { .. }))
    {
        return plan_zero_radius(first, pick_first, second, pick_second, trim, tol);
    }
    // SPLINE participants use the numeric tangent family with the spline as the
    // driver (`corner_spline`); the trim is an exact B-spline sub-curve. Checked
    // before the ELLIPSE form so a spline↔ellipse pair is driven by the spline.
    if matches!(first, Curve::Spline(_)) || matches!(second, Curve::Spline(_)) {
        return plan_fillet_with_spline(first, pick_first, second, pick_second, radius, trim, tol);
    }
    // ELLIPSE participants use the numeric one-parameter tangent search; every
    // other pair keeps the exact analytic construction below.
    if first.is_profiled() || second.is_profiled() {
        return plan_fillet_with_ellipse(first, pick_first, second, pick_second, radius, trim, tol);
    }
    match (first, second) {
        (Curve::Line { start: a1, end: a2 }, Curve::Line { start: b1, end: b2 }) => {
            plan_fillet_lines(
                &TwoLineInput {
                    first: (a1, a2),
                    pick_first,
                    second: (b1, b2),
                    pick_second,
                },
                radius,
                trim,
                tol,
            )
        }
        (Curve::Line { start, end }, Curve::Circle { center, radius: r }) => {
            plan_fillet_line_curve(PlanArgs {
                line: (start, end),
                line_pick: pick_first,
                center,
                circle_radius: r,
                arc: None,
                curve_pick: pick_second,
                radius,
                trim,
                tol,
                line_is_first: true,
            })
        }
        (Curve::Circle { center, radius: r }, Curve::Line { start, end }) => {
            plan_fillet_line_curve(PlanArgs {
                line: (start, end),
                line_pick: pick_second,
                center,
                circle_radius: r,
                arc: None,
                curve_pick: pick_first,
                radius,
                trim,
                tol,
                line_is_first: false,
            })
        }
        (
            Curve::Line { start, end },
            Curve::Arc {
                center,
                radius: r,
                start: arc_start,
                sweep,
            },
        ) => plan_fillet_line_curve(PlanArgs {
            line: (start, end),
            line_pick: pick_first,
            center,
            circle_radius: r,
            arc: Some((arc_start, sweep)),
            curve_pick: pick_second,
            radius,
            trim,
            tol,
            line_is_first: true,
        }),
        (
            Curve::Arc {
                center,
                radius: r,
                start: arc_start,
                sweep,
            },
            Curve::Line { start, end },
        ) => plan_fillet_line_curve(PlanArgs {
            line: (start, end),
            line_pick: pick_second,
            center,
            circle_radius: r,
            arc: Some((arc_start, sweep)),
            curve_pick: pick_first,
            radius,
            trim,
            tol,
            line_is_first: false,
        }),
        (first, second) => {
            let labels = (first.label(), second.label());
            match (RoundCurve::resolve(first), RoundCurve::resolve(second)) {
                (Some(first), Some(second)) => plan_fillet_curve_curve(
                    first,
                    pick_first,
                    second,
                    pick_second,
                    radius,
                    trim,
                    tol,
                ),
                _ => Err(format!(
                    "FILLET.unsupported_pair: {}/{} is not a documented FILLET pair (the \
                     supported pairs are the LINE/CIRCLE/ARC/ELLIPSE/SPLINE combinations)",
                    labels.0, labels.1
                )),
            }
        }
    }
}
/// Plan FILLET of two straight lines, including the parallel auto-radius rule.
pub(crate) fn plan_fillet_lines(
    input: &TwoLineInput,
    radius: f64,
    trim: bool,
    tol: f64,
) -> Result<TwoLinePlan, String> {
    match infinite_line_intersection(
        input.first.0,
        input.first.1,
        input.second.0,
        input.second.1,
        tol,
    ) {
        LineIntersection::Point(_) => {}
        LineIntersection::Parallel => return plan_parallel_fillet(input, trim, tol),
        LineIntersection::Collinear => {
            return Err(
                "FILLET.lines_collinear: collinear lines have no corner and no gap to fillet"
                    .into(),
            );
        }
    }
    let frame = corner_frame(input, tol, "FILLET")?;
    if trim {
        // The trim-on line/line form (including R=0) is the shared ADR 0016
        // planner; the No-Trim form below needs the untouched-object rule.
        return helpers::plan_fillet(&helper_input(input), radius, tol)
            .map(from_edit)
            .map_err(|message| format!("FILLET.{message}"));
    }
    if radius == 0.0 {
        if !trim {
            return Err(
                "FILLET.trim_off_no_arc: with trim off the R=0 sharp corner creates nothing".into(),
            );
        }
        if frame.reach1 <= tol || frame.reach2 <= tol {
            return Err("FILLET.degenerate_line: a picked line collapses at the corner".into());
        }
        return Ok(TwoLinePlan {
            first: Some(retarget(frame.keep1_is_start, frame.keep1, frame.corner)),
            second: Some(retarget(frame.keep2_is_start, frame.keep2, frame.corner)),
            inserted: None,
        });
    }
    let phi = frame_angle(&frame);
    let half = phi * 0.5;
    let (sin_half, cos_half) = half.sin_cos();
    if !sin_half.is_finite() || sin_half.abs() <= 1e-12 || !cos_half.is_finite() {
        return Err("FILLET.degenerate_angle: the lines meet at no usable angle".into());
    }
    let tan_half = sin_half / cos_half;
    if !tan_half.is_finite() || tan_half.abs() <= 1e-12 {
        return Err("FILLET.degenerate_angle: the lines meet at no usable angle".into());
    }
    let tangent_distance = radius / tan_half;
    if !tangent_distance.is_finite() {
        return Err("FILLET.radius_too_large: the radius has no finite tangent distance".into());
    }
    if trim && (tangent_distance >= frame.reach1 - tol || tangent_distance >= frame.reach2 - tol) {
        return Err("FILLET.radius_too_large: the radius does not fit the picked objects".into());
    }
    let t1 = point_from(frame.corner, frame.dir1, tangent_distance);
    let t2 = point_from(frame.corner, frame.dir2, tangent_distance);
    let bisector = (frame.dir1.0 + frame.dir2.0, frame.dir1.1 + frame.dir2.1);
    let bisector_len = bisector.0.hypot(bisector.1);
    if !bisector_len.is_finite() || bisector_len <= 1e-12 {
        return Err("FILLET.degenerate_angle: no inside bisector".into());
    }
    let centre_distance = radius / sin_half;
    let centre = pt(
        frame.corner.x + bisector.0 / bisector_len * centre_distance,
        frame.corner.y + bisector.1 / bisector_len * centre_distance,
        frame.corner.z,
    );
    let start = (t1.y - centre.y).atan2(t1.x - centre.x);
    let end = (t2.y - centre.y).atan2(t2.x - centre.x);
    let sweep = normalize_signed(end - start);
    if !sweep.is_finite() || sweep.abs() <= 1e-12 {
        return Err("FILLET.degenerate_arc: the tangent arc has no sweep".into());
    }
    let (first, second) = if trim {
        (
            Some(retarget(frame.keep1_is_start, frame.keep1, t1)),
            Some(retarget(frame.keep2_is_start, frame.keep2, t2)),
        )
    } else {
        (None, None)
    };
    Ok(TwoLinePlan {
        first,
        second,
        inserted: Some(arc(centre, radius, start, sweep)),
    })
}
pub(crate) fn arc(center: Point3, radius: f64, start: f64, sweep: f64) -> SemanticGeometry {
    SemanticGeometry::Arc {
        center,
        normal: pt(0.0, 0.0, 1.0),
        radius,
        start,
        sweep,
    }
}
/// Keep the endpoint of `segment` on the pick side of `target` and move the other
/// endpoint onto `target`.
pub(crate) fn retarget_pick_side(
    segment: (Point3, Point3),
    pick: Point3,
    target: Point3,
    tol: f64,
    command: &str,
) -> Result<GeometryUpdate, String> {
    let (a, b) = segment;
    let dir = unit_xy(a, b, tol, command)?;
    let pick_side = (pick.x - target.x) * dir.0 + (pick.y - target.y) * dir.1;
    if !pick_side.is_finite() || pick_side.abs() <= tol {
        return Err(format!(
            "{command}.pick_at_tangent: the pick does not select a side of the tangent point"
        ));
    }
    let a_side = ((a.x - target.x) * dir.0 + (a.y - target.y) * dir.1) * pick_side.signum();
    let b_side = ((b.x - target.x) * dir.0 + (b.y - target.y) * dir.1) * pick_side.signum();
    let keep_is_start = a_side >= b_side;
    let keep = if keep_is_start { a } else { b };
    if distance(keep, target) <= tol {
        return Err(format!(
            "{command}.degenerate_line: the tangent point collapses the kept segment"
        ));
    }
    Ok(retarget(keep_is_start, keep, target))
}
/// Plan FILLET of two parallel lines (the auto-radius rule).
///
/// The effective radius is half the perpendicular gap: any circle tangent to two
/// distinct parallel lines has its centre on the midline, so its radius is the
/// midline-to-line distance. The centre's along-line position is our declared rule
/// (the average of the two pick projections); the arc is the `+Z`
/// counter-clockwise half circle from the first line's tangent point to the
/// second's.
pub(crate) fn plan_parallel_fillet(
    input: &TwoLineInput,
    trim: bool,
    tol: f64,
) -> Result<TwoLinePlan, String> {
    let (a1, a2) = input.first;
    let (b1, b2) = input.second;
    let (ux, uy) = unit_xy(a1, a2, tol, "FILLET")?;
    let _ = unit_xy(b1, b2, tol, "FILLET")?;
    let gap = ((b1.x - a1.x) * -uy + (b1.y - a1.y) * ux).abs();
    if !gap.is_finite() || gap <= tol {
        return Err("FILLET.lines_collinear: collinear lines have no gap to fillet".into());
    }
    let effective_radius = gap * 0.5;
    let along = (input.pick_first.x * ux
        + input.pick_first.y * uy
        + input.pick_second.x * ux
        + input.pick_second.y * uy)
        * 0.5;
    let along_point = |origin: Point3| {
        let base = origin.x * ux + origin.y * uy;
        pt(
            origin.x + ux * (along - base),
            origin.y + uy * (along - base),
            origin.z,
        )
    };
    let t1 = along_point(a1);
    let t2 = along_point(b1);
    let centre = pt((t1.x + t2.x) * 0.5, (t1.y + t2.y) * 0.5, t1.z);
    if distance(t1, t2) <= tol {
        return Err("FILLET.degenerate_arc: the parallel lines have no gap".into());
    }
    let start = (t1.y - centre.y).atan2(t1.x - centre.x);
    let (first, second) = if trim {
        (
            Some(retarget_pick_side(
                (a1, a2),
                input.pick_first,
                t1,
                tol,
                "FILLET",
            )?),
            Some(retarget_pick_side(
                (b1, b2),
                input.pick_second,
                t2,
                tol,
                "FILLET",
            )?),
        )
    } else {
        (None, None)
    };
    Ok(TwoLinePlan {
        first,
        second,
        inserted: Some(arc(centre, effective_radius, start, std::f64::consts::PI)),
    })
}
/// The along-arc distance from `start` to `point` in the sweep's direction.
pub(crate) fn arc_position(center: Point3, start: f64, sweep: f64, point: Point3) -> f64 {
    let sign = sweep.signum();
    let angle = (point.y - center.y).atan2(point.x - center.x);
    let mut value = (angle - start) * sign % std::f64::consts::TAU;
    if value < 0.0 {
        value += std::f64::consts::TAU;
    }
    value
}
/// Trim an arc to the tangent point on the pick side, returning the new
/// `(start, sweep)`.
pub(crate) fn trim_arc_to(
    center: Point3,
    start: f64,
    sweep: f64,
    tangent: Point3,
    pick: Point3,
    tol: f64,
) -> Result<GeometryUpdate, String> {
    let sign = sweep.signum();
    let tangent_position = arc_position(center, start, sweep, tangent);
    let pick_position = arc_position(center, start, sweep, pick);
    if !tangent_position.is_finite() || tangent_position > sweep.abs() + 1e-9 {
        return Err(
            "FILLET.tangent_outside_arc: the tangent point does not lie on the picked arc".into(),
        );
    }
    if pick_position > sweep.abs() + 1e-9 {
        return Err("FILLET.pick_outside_arc: the pick does not lie on the picked arc".into());
    }
    if tangent_position <= tol {
        return Err("FILLET.degenerate_arc: the tangent point is the arc's own start".into());
    }
    if pick_position <= tangent_position {
        // The pick is on the start→tangent portion: keep it (trim the far end).
        Ok(GeometryUpdate::Arc {
            start,
            sweep: tangent_position * sign,
        })
    } else {
        // The pick is beyond the tangent point: keep that portion instead. A
        // tangent at (or rounding onto) the arc's far end leaves no arc at all.
        let new_sweep = (sweep.abs() - tangent_position) * sign;
        if !new_sweep.is_finite() || new_sweep.abs() <= tol {
            return Err(
                "FILLET.degenerate_arc: the trim leaves a near-zero remainder of the picked arc"
                    .into(),
            );
        }
        Ok(GeometryUpdate::Arc {
            start: start + tangent_position * sign,
            sweep: new_sweep,
        })
    }
}
