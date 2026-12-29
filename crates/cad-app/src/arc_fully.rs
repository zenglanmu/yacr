
/// Whether the arc segment centered at `center` with `radius`, starting at
/// angle `start` and spanning the signed `sweep` (radians), lies inside
/// `boundary` with a `1e-6` margin. Non-finite inputs, a non-positive radius
/// and a degenerate `|sweep| <= 1e-9` return `false`. A sweep of one full turn
/// or more (the `TAU - 1e-9` threshold shared with `arc_segments`) uses the
/// whole-circle `circle_fully_inside` test.
///
/// The circle and rectangle boundaries are exact. For a circle boundary the
/// farthest arc point is an endpoint or the angle of `center - boundary
/// center` (mod `2π`) inside the parameter interval; for a rectangle boundary
/// the extreme `x`/`y` values are endpoints or the angles where `cos`/`sin`
/// reach ±1 inside the interval. The ellipse and polygon boundaries first try
/// the whole-circle fast path and otherwise conservatively sample the arc.
fn arc_fully_inside(
    center: &Point3,
    radius: f64,
    start: f64,
    sweep: f64,
    boundary: &Boundary,
) -> bool {
    if !(center.x.is_finite() && center.y.is_finite() && radius.is_finite() && radius > 0.0)
        || !start.is_finite()
        || !sweep.is_finite()
        || sweep.abs() <= 1e-9
    {
        return false;
    }
    let full_turn = std::f64::consts::TAU;
    if sweep.abs() >= full_turn - 1e-9 {
        return circle_fully_inside(center, radius, boundary);
    }
    let start = start.rem_euclid(full_turn);
    let end = start + sweep;
    let (lo, hi) = if start <= end {
        (start, end)
    } else {
        (end, start)
    };
    match boundary {
        Boundary::Circle {
            center: bc,
            radius: br,
        } => {
            if !(bc.0.is_finite() && bc.1.is_finite() && br.is_finite()) {
                return false;
            }
            let limit = *br - INSIDE_MARGIN;
            if limit < 0.0 {
                return false;
            }
            let limit_sq = limit * limit;
            if !limit_sq.is_finite() {
                return false;
            }
            let mut max_sq = 0.0_f64;
            let mut check = |angle: f64| {
                let dx = center.x + radius * angle.cos() - bc.0;
                let dy = center.y + radius * angle.sin() - bc.1;
                max_sq = max_sq.max(dx * dx + dy * dy);
            };
            check(start);
            check(end);
            let dx = center.x - bc.0;
            let dy = center.y - bc.1;
            if dx.hypot(dy) > 0.0 {
                visit_congruent(lo, hi, dy.atan2(dx), full_turn, &mut check);
            }
            max_sq <= limit_sq
        }
        Boundary::Rect { min, max } => {
            let mut min_x = f64::INFINITY;
            let mut max_x = f64::NEG_INFINITY;
            let mut min_y = f64::INFINITY;
            let mut max_y = f64::NEG_INFINITY;
            let mut check = |angle: f64| {
                let x = center.x + radius * angle.cos();
                let y = center.y + radius * angle.sin();
                min_x = min_x.min(x);
                max_x = max_x.max(x);
                min_y = min_y.min(y);
                max_y = max_y.max(y);
            };
            check(start);
            check(end);
            visit_congruent(lo, hi, 0.0, std::f64::consts::PI, &mut check);
            visit_congruent(
                lo,
                hi,
                std::f64::consts::FRAC_PI_2,
                std::f64::consts::PI,
                &mut check,
            );
            max_x <= max.0 - INSIDE_MARGIN
                && min_x >= min.0 + INSIDE_MARGIN
                && max_y <= max.1 - INSIDE_MARGIN
                && min_y >= min.1 + INSIDE_MARGIN
        }
        Boundary::Ellipse {
            center: ec,
            rx,
            ry,
            angle,
        } => {
            if circle_fully_inside(center, radius, boundary) {
                return true;
            }
            if !(ec.0.is_finite()
                && ec.1.is_finite()
                && rx.is_finite()
                && ry.is_finite()
                && *rx > 0.0
                && *ry > 0.0
                && angle.is_finite())
            {
                return false;
            }
            let (sin, cos) = (*angle).sin_cos();
            let samples = arc_inside_samples(sweep);
            (0..=samples).all(|index| {
                let theta = start + sweep * index as f64 / samples as f64;
                let point = circle_point((center.x, center.y), radius, theta);
                let dx = point.0 - ec.0;
                let dy = point.1 - ec.1;
                let u = (dx * cos + dy * sin) / *rx;
                let v = (-dx * sin + dy * cos) / *ry;
                u * u + v * v <= 1.0 - INSIDE_MARGIN
            })
        }
        Boundary::Poly { vertices } => {
            if circle_fully_inside(center, radius, boundary) {
                return true;
            }
            let samples = arc_inside_samples(sweep);
            (0..=samples).all(|index| {
                let theta = start + sweep * index as f64 / samples as f64;
                let point = circle_point((center.x, center.y), radius, theta);
                crate::app_drawing_detail_poly::point_strictly_inside(point, vertices)
            })
        }
    }
}

/// Calls `visit` with every value `base + k * period` (integer `k`) lying in
/// the closed interval `[lo, hi]`. Callers keep the interval shorter than one
/// full turn, so at most a few angles are visited.
fn visit_congruent(lo: f64, hi: f64, base: f64, period: f64, visit: &mut impl FnMut(f64)) {
    let mut angle = lo + (base - lo).rem_euclid(period);
    while angle <= hi {
        visit(angle);
        angle += period;
    }
}

/// Samples taken along an arc for the conservative ellipse/polygon inside
/// tests: `CONTAINMENT_SAMPLES` per full turn of `|sweep|`, at least
/// `ARC_SAMPLE_MIN` (both arc endpoints are included by the caller).
fn arc_inside_samples(sweep: f64) -> usize {
    ((sweep.abs() / std::f64::consts::TAU * CONTAINMENT_SAMPLES as f64).ceil() as usize)
        .max(ARC_SAMPLE_MIN)
}

fn circle_point(center: (f64, f64), radius: f64, angle: f64) -> (f64, f64) {
    (
        center.0 + radius * angle.cos(),
        center.1 + radius * angle.sin(),
    )
}

/// The closed `CIRCLE_SEGMENTS`-chord polyline of a full circle, with the last
/// chord closing exactly back to the first sampled point.
fn circle_segments(center: (f64, f64), radius: f64) -> Vec<((f64, f64), (f64, f64))> {
    let count = CIRCLE_SEGMENTS;
    let points: Vec<(f64, f64)> = (0..count)
        .map(|index| {
            let angle = std::f64::consts::TAU * index as f64 / count as f64;
            circle_point(center, radius, angle)
        })
        .collect();
    (0..count)
        .map(|index| (points[index], points[(index + 1) % count]))
        .collect()
}

/// The model-XY parameter frame of an eligible ellipse source.
struct EllipseFrame {
    center: (f64, f64),
    /// Semi-major axis vector in model XY (`major_axis.x`, `major_axis.y`).
    major: (f64, f64),
    /// Semi-minor axis vector in model XY:
    /// `minor_dir * |major_axis| * ratio`.
    minor: (f64, f64),
    start: f64,
    sweep: f64,
}

/// Build the XY-plane parameter frame of an ellipse source, or `None` when
/// the ellipse must be skipped: only the model XY plane is supported (normal
/// parallel to ±Z, major axis in XY), and the centre, axes, ratio, start and
/// sweep must be finite with `ratio > 0`, `|major_axis| > 0` and a
/// non-degenerate sweep (`|sweep| > 1e-9`, the ARC rule).
fn xy_ellipse_frame(
    center: &Point3,
    normal: &Point3,
    major_axis: &Point3,
    ratio: f64,
    start: f64,
    sweep: f64,
) -> Option<EllipseFrame> {
    if !(center.x.is_finite()
        && center.y.is_finite()
        && normal.x.is_finite()
        && normal.y.is_finite()
        && normal.z.is_finite()
        && major_axis.x.is_finite()
        && major_axis.y.is_finite()
        && major_axis.z.is_finite()
        && ratio.is_finite()
        && ratio > 0.0
        && start.is_finite()
        && sweep.is_finite()
        && sweep.abs() > 1e-9)
    {
        return None;
    }
    if normal.x.abs() > XY_ELLIPSE_TOLERANCE
        || normal.y.abs() > XY_ELLIPSE_TOLERANCE
        || (normal.z.abs() - 1.0).abs() > XY_ELLIPSE_TOLERANCE
        || major_axis.z.abs() > XY_ELLIPSE_TOLERANCE
    {
        return None;
    }
    let major_len = cad_geometry::length(*major_axis);
    if !major_len.is_finite() || major_len <= 0.0 {
        return None;
    }
    let major_unit = cad_geometry::scale(*major_axis, 1.0 / major_len);
    let minor_scale = major_len * ratio;
    let minor_dir = crate::app_drawing_view_curves::ellipse_minor_direction(*normal, major_unit);
    let minor = (minor_dir.x * minor_scale, minor_dir.y * minor_scale);
    if !(minor.0.is_finite() && minor.1.is_finite()) {
        return None;
    }
    Some(EllipseFrame {
        center: (center.x, center.y),
        major: (major_axis.x, major_axis.y),
        minor,
        start,
        sweep,
    })
}

/// A parameter point of the ellipse frame following the r186 DRAWVIEW
/// parameterisation `center + major cos t + minor sin t`.
fn ellipse_point(frame: &EllipseFrame, angle: f64) -> (f64, f64) {
    let (sin, cos) = angle.sin_cos();
    (
        frame.center.0 + frame.major.0 * cos + frame.minor.0 * sin,
        frame.center.1 + frame.major.1 * cos + frame.minor.1 * sin,
    )
}

/// Whether every conservative sample of the ellipse/elliptical arc lies
/// strictly inside `boundary` with the `1e-6` margin. Samples: 128 around a
/// full turn (or a sweep at least `TAU - 1e-12`), otherwise
/// `max(16, ceil(|sweep| / 2π * 128))` with both endpoints included. All four
/// boundary types are sampled point by point; a sample inside does not exclude
/// an excursion between samples, which falls back to the approximation.
fn ellipse_fully_inside(frame: &EllipseFrame, boundary: &Boundary) -> bool {
    let full_turn = std::f64::consts::TAU;
    if frame.sweep.abs() >= full_turn - ELLIPSE_FULL_TURN_MARGIN {
        let samples = CONTAINMENT_SAMPLES;
        return (0..samples).all(|index| {
            let angle = frame.start + full_turn * index as f64 / samples as f64;
            boundary_contains_with_margin(ellipse_point(frame, angle), boundary)
        });
    }
    let samples = ((frame.sweep.abs() / full_turn * CONTAINMENT_SAMPLES as f64).ceil() as usize)
        .max(ARC_SAMPLE_MIN);
    (0..=samples).all(|index| {
        let angle = frame.start + frame.sweep * index as f64 / samples as f64;
        boundary_contains_with_margin(ellipse_point(frame, angle), boundary)
    })
}

/// Whether one model-XY point lies strictly inside `boundary` with the
/// `1e-6` margin: circle boundary distance `<= R - M`; rectangle within
/// `[min + M, max - M]`; rotated ellipse `u² + v² <= 1 - M` after the inverse
/// rotation and axis scaling; polygon `point_strictly_inside` (strict
/// interior, touching an edge is outside).
fn boundary_contains_with_margin(point: (f64, f64), boundary: &Boundary) -> bool {
    if !(point.0.is_finite() && point.1.is_finite()) {
        return false;
    }
    match boundary {
        Boundary::Circle { center, radius } => {
            if !(center.0.is_finite() && center.1.is_finite() && radius.is_finite()) {
                return false;
            }
            (point.0 - center.0).hypot(point.1 - center.1) <= *radius - INSIDE_MARGIN
        }
        Boundary::Rect { min, max } => {
            (min.0 + INSIDE_MARGIN..=max.0 - INSIDE_MARGIN).contains(&point.0)
                && (min.1 + INSIDE_MARGIN..=max.1 - INSIDE_MARGIN).contains(&point.1)
        }
        Boundary::Ellipse {
            center,
            rx,
            ry,
            angle,
        } => {
            if !(center.0.is_finite()
                && center.1.is_finite()
                && rx.is_finite()
                && ry.is_finite()
                && *rx > 0.0
                && *ry > 0.0
                && angle.is_finite())
            {
                return false;
            }
            let (sin, cos) = angle.sin_cos();
            let dx = point.0 - center.0;
            let dy = point.1 - center.1;
            let u = (dx * cos + dy * sin) / rx;
            let v = (-dx * sin + dy * cos) / ry;
            u * u + v * v <= 1.0 - INSIDE_MARGIN
        }
        Boundary::Poly { vertices } => {
            crate::app_drawing_detail_poly::point_strictly_inside(point, vertices)
        }
    }
}

/// The sampled chords of an ellipse or elliptical arc in the model XY plane.
/// A full turn (or more) becomes the `CIRCLE_SEGMENTS` (64) chord closed loop
/// starting at `start`; a shorter arc gets `ceil(|sweep| / 2π * 64)` chords,
/// at least 2 and at most 256 (the ARC cap).
fn ellipse_segments(frame: &EllipseFrame) -> Vec<((f64, f64), (f64, f64))> {
    let full_turn = std::f64::consts::TAU;
    if frame.sweep.abs() >= full_turn - ELLIPSE_FULL_TURN_MARGIN {
        let count = CIRCLE_SEGMENTS;
        let points: Vec<(f64, f64)> = (0..count)
            .map(|index| {
                ellipse_point(frame, frame.start + full_turn * index as f64 / count as f64)
            })
            .collect();
        return (0..count)
            .map(|index| (points[index], points[(index + 1) % count]))
            .collect();
    }
    let count = ((frame.sweep.abs() / full_turn * CIRCLE_SEGMENTS as f64).ceil() as usize)
        .clamp(2, ARC_SEGMENT_CAP);
    let points: Vec<(f64, f64)> = (0..=count)
        .map(|index| {
            ellipse_point(
                frame,
                frame.start + frame.sweep * index as f64 / count as f64,
            )
        })
        .collect();
    points.windows(2).map(|pair| (pair[0], pair[1])).collect()
}

/// The sampled chords of an arbitrary arc (signed sweep in radians). A full
/// turn or more becomes the 64-chord closed loop; a shorter arc gets
/// `ceil(|sweep| / 2π * 64)` chords, at least 2 and at most 256.
fn arc_segments(
    center: (f64, f64),
    radius: f64,
    start: f64,
    sweep: f64,
) -> Vec<((f64, f64), (f64, f64))> {
    let full_turn = std::f64::consts::TAU;
    if sweep.abs() >= full_turn - 1e-9 {
        // Close the loop exactly on the first sampled point instead of the
        // floating `start + sweep` endpoint.
        let count = CIRCLE_SEGMENTS;
        let points: Vec<(f64, f64)> = (0..count)
            .map(|index| {
                let angle = start + full_turn * index as f64 / count as f64;
                circle_point(center, radius, angle)
            })
            .collect();
        return (0..count)
            .map(|index| (points[index], points[(index + 1) % count]))
            .collect();
    }
    let count = ((sweep.abs() / full_turn * CIRCLE_SEGMENTS as f64).ceil() as usize)
        .clamp(2, ARC_SEGMENT_CAP);
    let points: Vec<(f64, f64)> = (0..=count)
        .map(|index| {
            let angle = start + sweep * index as f64 / count as f64;
            circle_point(center, radius, angle)
        })
        .collect();
    points.windows(2).map(|pair| (pair[0], pair[1])).collect()
}

/// Sample a spline source into ordered model-XY points, or `None` when the
/// spline must be skipped: a control point outside the XY tolerance
/// (`|z| > 1e-9`), a non-finite sample, a sample outside the XY tolerance,
/// or fewer than two samples. A `closed` spline whose sampled first and last
/// points differ is closed by appending the first point (the discretiser
/// itself does not add a closing segment).
fn xy_spline_points(curve: &NurbsCurve, closed: bool) -> Option<Vec<(f64, f64)>> {
    if curve
        .control_points()
        .iter()
        .any(|point| !cad_geometry::is_finite(*point) || point.z.abs() > XY_SPLINE_TOLERANCE)
    {
        return None;
    }
    let tolerance =
        (spline_control_span(curve.control_points()) * SPLINE_SAMPLE_EXTENT_FRACTION).max(1e-9);
    let params = TessellationParams {
        tolerance,
        max_segments: SPLINE_SEGMENT_CAP,
        min_segments: SPLINE_SEGMENT_MIN,
    };
    let samples = curve.discretize(tolerance, &params);
    if samples
        .iter()
        .any(|point| !cad_geometry::is_finite(*point) || point.z.abs() > XY_SPLINE_TOLERANCE)
    {
        return None;
    }
    let mut points: Vec<(f64, f64)> = samples.iter().map(|point| (point.x, point.y)).collect();
    if closed {
        let first = *points.first()?;
        let last = *points.last()?;
        if (first.0 - last.0).hypot(first.1 - last.1) > XY_SPLINE_TOLERANCE {
            points.push(first);
        }
    }
    (points.len() >= 2).then_some(points)
}

/// Diagonal of the control net's axis-aligned box (`0.0` when every control
/// point coincides), used as the spline sampling tolerance scale.
fn spline_control_span(points: &[Point3]) -> f64 {
    let Some(first) = points.first() else {
        return 0.0;
    };
    let mut min = *first;
    let mut max = *first;
    for point in points {
        min.x = min.x.min(point.x);
        min.y = min.y.min(point.y);
        min.z = min.z.min(point.z);
        max.x = max.x.max(point.x);
        max.y = max.y.max(point.y);
        max.z = max.z.max(point.z);
    }
    (max.x - min.x).hypot(max.y - min.y).hypot(max.z - min.z)
}

/// One copied model POINT: an `AcDbPoint` on the detail layer in model space
/// with the depth dropped (`z = 0`), like the clipped LINE copies.
pub(crate) fn point_entity(id: EntityId, layer: LayerId, position: (f64, f64)) -> DbEntity {
    DbEntity {
        object: cad_db::DbObject {
            id: ObjectId(id.0),
            type_key: "AcDbPoint".into(),
            revision: Revision(0),
            source_handle: None,
        },
        id,
        layer,
        space: SpaceId::Model,
        geometry: SemanticGeometry::Point(Point3 {
            x: position.0,
            y: position.1,
            z: 0.0,
        }),
        draw_order: 0,
    }
}
