//! Pure geometry/bounds/name helpers for `FLATSHOT`.
//!
//! Split out of `app_flatshot.rs` so that file stays inside the 1000-line code
//! gate: the exact-curve parameterisation, the paper-space conic bounds, the
//! HLR-chord ownership predicate and the effective dashed-linetype lookup. All
//! functions are read-only helpers of the command; the command itself stays in
//! `app_flatshot.rs`.

use crate::app_make2d::geom::ViewAxes;
use crate::app_make2d::hlr::{CurveOccluders, EdgeCurveVisibility};
use cad_db::DrawingDatabase;
use cad_domain::{Point3, SemanticGeometry, Transform3};

/// Relative tolerance of the HLR-chord ownership test: a sampled `LINE` segment
/// belongs to a projected exact curve when both endpoints lie on the curve
/// within `extent * this`.
pub(crate) const EXACT_MATCH_RELATIVE_TOLERANCE: f64 = 1.0e-5;
/// The maximum number of visibility samples taken along one exact edge (the
/// same bound the HLR pass applies to one segment).
pub(crate) const MAX_EXACT_SAMPLES: usize = 1024;

/// The model→paper rotation whose rows are the view frame's `u`, `v` and
/// model→viewer depth directions (the same row convention
/// `app_drawing_view::projection_rotation` uses).
pub(crate) fn view_rotation(axes: &ViewAxes) -> Transform3 {
    let mut matrix = Transform3::identity().matrix;
    matrix[0][0] = axes.u[0];
    matrix[0][1] = axes.u[1];
    matrix[0][2] = axes.u[2];
    matrix[1][0] = axes.v[0];
    matrix[1][1] = axes.v[1];
    matrix[1][2] = axes.v[2];
    matrix[2][0] = axes.direction[0];
    matrix[2][1] = axes.direction[1];
    matrix[2][2] = axes.direction[2];
    Transform3 { matrix }
}

/// A point on the 3D source conic `center + radius * (u cos t + v sin t)`.
pub(crate) fn conic_point3(center: Point3, u: Point3, v: Point3, radius: f64, t: f64) -> Point3 {
    let (sin, cos) = (t.sin(), t.cos());
    Point3 {
        x: center.x + radius * (u.x * cos + v.x * sin),
        y: center.y + radius * (u.y * cos + v.y * sin),
        z: center.z + radius * (u.z * cos + v.z * sin),
    }
}

/// The projected length used to choose the visibility sample count.
pub(crate) fn projected_curve_length(geometry: &SemanticGeometry) -> f64 {
    match geometry {
        SemanticGeometry::Circle { radius, .. } => std::f64::consts::TAU * radius.abs(),
        SemanticGeometry::Arc { radius, sweep, .. } => radius.abs() * sweep.abs(),
        SemanticGeometry::Ellipse {
            major_axis,
            ratio,
            start,
            sweep,
            ..
        } => {
            let full = sweep.abs() >= std::f64::consts::TAU - 1e-12;
            let (span_start, span) = if full {
                (0.0, std::f64::consts::TAU)
            } else {
                (*start, *sweep)
            };
            let ratio = ratio.abs();
            let a = (major_axis.x, major_axis.y);
            let b = (-major_axis.y * ratio, major_axis.x * ratio);
            let steps = 64usize;
            let mut length = 0.0;
            let mut previous: Option<(f64, f64)> = None;
            for index in 0..=steps {
                let t = span_start + span * index as f64 / steps as f64;
                let (sin, cos) = (t.sin(), t.cos());
                let current = (a.0 * cos + b.0 * sin, a.1 * cos + b.1 * sin);
                if let Some(previous) = previous {
                    length += (current.0 - previous.0).hypot(current.1 - previous.1);
                }
                previous = Some(current);
            }
            length
        }
        _ => 0.0,
    }
}

/// Ordered world-space sample points along one exact source `Circle`/`Arc`,
/// taken at the interval midpoints so an occlusion boundary exactly on an
/// endpoint does not decide the edge.
pub(crate) fn exact_sample_points(source: &SemanticGeometry, samples: usize) -> Vec<Point3> {
    match source {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            let (u, v, _) = cad_geometry::arbitrary_axis(*normal);
            let span = std::f64::consts::TAU;
            (0..samples)
                .map(|index| {
                    let t = (index as f64 + 0.5) * span / samples as f64;
                    conic_point3(*center, u, v, *radius, t)
                })
                .collect()
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let (u, v, _) = cad_geometry::arbitrary_axis(*normal);
            (0..samples)
                .map(|index| {
                    let t = *start + (index as f64 + 0.5) * *sweep / samples as f64;
                    conic_point3(*center, u, v, *radius, t)
                })
                .collect()
        }
        _ => Vec::new(),
    }
}

/// Whether `angle` (radians) lies inside the arc parameter range `start` +
/// `sweep` (signed sweep), allowing an angular tolerance.
pub(crate) fn angle_in_sweep(angle: f64, start: f64, sweep: f64, tolerance: f64) -> bool {
    if sweep.abs() >= std::f64::consts::TAU - 1e-12 {
        return true;
    }
    if sweep >= 0.0 {
        (angle - start).rem_euclid(std::f64::consts::TAU) <= sweep + tolerance
    } else {
        (start - angle).rem_euclid(std::f64::consts::TAU) <= -sweep + tolerance
    }
}

/// Whether one world-space point lies on the exact source `Circle`/`Arc` within
/// `tolerance` (the 3D display-segment ownership predicate: a display segment
/// belongs to the exact edge when both its endpoints lie on that edge).
pub(crate) fn point_on_source_curve(
    point: &Point3,
    source: &SemanticGeometry,
    tolerance: f64,
) -> bool {
    let (center, normal, radius, arc) = match source {
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => (*center, *normal, *radius, None),
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => (*center, *normal, *radius, Some((*start, *sweep))),
        _ => return false,
    };
    let length = normal.x.hypot(normal.y).hypot(normal.z);
    if length <= 1e-12 {
        return false;
    }
    let n = (normal.x / length, normal.y / length, normal.z / length);
    let d = (point.x - center.x, point.y - center.y, point.z - center.z);
    let along = d.0 * n.0 + d.1 * n.1 + d.2 * n.2;
    if along.abs() > tolerance {
        return false;
    }
    let radial = (d.0 * d.0 + d.1 * d.1 + d.2 * d.2 - along * along)
        .max(0.0)
        .sqrt();
    if (radial - radius).abs() > tolerance {
        return false;
    }
    let Some((start, sweep)) = arc else {
        return true;
    };
    let (u, v, _) = cad_geometry::arbitrary_axis(normal);
    let angle = (d.0 * v.x + d.1 * v.y + d.2 * v.z).atan2(d.0 * u.x + d.1 * u.y + d.2 * u.z);
    let angular = if radius > 0.0 {
        (tolerance / radius).max(1e-12)
    } else {
        1e-12
    };
    angle_in_sweep(angle, start, sweep, angular)
}

/// Classify one exact source `Circle`/`Arc` from the HLR state of the display
/// segments that lie on it: every display segment whose two endpoints lie on
/// the exact source curve (within `tolerance`) is sampled exactly like
/// `hlr::classify` samples its segments (paper step `extent/1024`, interval
/// midpoints) against the same occlusion grid, and the aggregate is visible
/// only when every sample is visible and hidden only when every sample is
/// hidden. `None` when no display segment lies on the edge, so the caller falls
/// back to sampling the exact edge itself.
pub(crate) fn matched_display_visibility(
    source: &SemanticGeometry,
    display_edges: &[(Point3, Point3)],
    axes: &ViewAxes,
    classifier: &CurveOccluders,
    tolerance: f64,
) -> Option<EdgeCurveVisibility> {
    let step = (classifier.extent() / 1024.0).max(1e-9);
    let mut matched = false;
    let mut visible = false;
    let mut hidden = false;
    for (a, b) in display_edges {
        if !point_on_source_curve(a, source, tolerance)
            || !point_on_source_curve(b, source, tolerance)
        {
            continue;
        }
        matched = true;
        let pa = axes.project(*a);
        let pb = axes.project(*b);
        let length = (pb[0] - pa[0]).hypot(pb[1] - pa[1]);
        if length <= 1e-12 {
            continue;
        }
        let steps = ((length / step).ceil() as usize).clamp(1, MAX_EXACT_SAMPLES);
        let points: Vec<Point3> = (0..steps)
            .map(|index| {
                let t = (index as f64 + 0.5) / steps as f64;
                Point3 {
                    x: a.x + (b.x - a.x) * t,
                    y: a.y + (b.y - a.y) * t,
                    z: a.z + (b.z - a.z) * t,
                }
            })
            .collect();
        match classifier.visibility(&points) {
            EdgeCurveVisibility::Visible => visible = true,
            EdgeCurveVisibility::Hidden => hidden = true,
            EdgeCurveVisibility::Mixed => {
                visible = true;
                hidden = true;
            }
        }
        if visible && hidden {
            break;
        }
    }
    if !matched {
        return None;
    }
    Some(if visible && hidden {
        EdgeCurveVisibility::Mixed
    } else if visible {
        EdgeCurveVisibility::Visible
    } else if hidden {
        EdgeCurveVisibility::Hidden
    } else {
        EdgeCurveVisibility::Mixed
    })
}

/// Whether one paper-space point lies on the projected exact curve within
/// `tolerance` (the HLR-chord ownership predicate).
pub(crate) fn point_on_projected_curve(
    point: &Point3,
    curve: &SemanticGeometry,
    tolerance: f64,
) -> bool {
    match curve {
        SemanticGeometry::Circle { center, radius, .. } => {
            let radial = (point.x - center.x).hypot(point.y - center.y);
            (radial - radius).abs() <= tolerance
        }
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => {
            let dx = point.x - center.x;
            let dy = point.y - center.y;
            let radial = dx.hypot(dy);
            if (radial - radius).abs() > tolerance {
                return false;
            }
            let angular = if *radius > 0.0 {
                (tolerance / radius).max(1e-12)
            } else {
                1e-12
            };
            angle_in_sweep(dy.atan2(dx), *start, *sweep, angular)
        }
        SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            start,
            sweep,
            ..
        } => {
            let ratio = ratio.abs();
            let a = (major_axis.x, major_axis.y);
            let b = (-major_axis.y * ratio, major_axis.x * ratio);
            let determinant = a.0 * b.1 - a.1 * b.0;
            if determinant.abs() <= 1e-18 {
                return false;
            }
            let dx = point.x - center.x;
            let dy = point.y - center.y;
            let cos = (dx * b.1 - dy * b.0) / determinant;
            let sin = (a.0 * dy - a.1 * dx) / determinant;
            let norm = cos.hypot(sin);
            if norm <= 1e-18 {
                return false;
            }
            let (cos_unit, sin_unit) = (cos / norm, sin / norm);
            let nearest = (
                center.x + a.0 * cos_unit + b.0 * sin_unit,
                center.y + a.1 * cos_unit + b.1 * sin_unit,
            );
            if (point.x - nearest.0).hypot(point.y - nearest.1) > tolerance {
                return false;
            }
            let semi_major = major_axis.x.hypot(major_axis.y);
            let angular = if semi_major > 0.0 {
                (tolerance / semi_major).max(1e-12)
            } else {
                1e-12
            };
            angle_in_sweep(sin_unit.atan2(cos_unit), *start, *sweep, angular)
        }
        _ => false,
    }
}

/// Emit the analytic axis-aligned bounds of one paper conic
/// `center + a cos t + b sin t` over `[start, start + sweep]` (or the full turn
/// when `full`): the endpoints plus every parameter where `dx/dt` or `dy/dt` is
/// zero is included.
pub(crate) fn include_conic_bounds(
    center: Point3,
    a: (f64, f64),
    b: (f64, f64),
    start: f64,
    sweep: f64,
    full: bool,
    include: &mut impl FnMut(f64, f64),
) {
    let evaluate = |t: f64| {
        let (sin, cos) = (t.sin(), t.cos());
        (
            center.x + a.0 * cos + b.0 * sin,
            center.y + a.1 * cos + b.1 * sin,
        )
    };
    let (lo, hi) = if full {
        (0.0, 0.0)
    } else {
        (start.min(start + sweep), start.max(start + sweep))
    };
    let mut consider = |t: f64| {
        let (x, y) = evaluate(t);
        include(x, y);
    };
    if full {
        consider(0.0);
    } else {
        consider(start);
        consider(start + sweep);
    }
    let critical = [b.0.atan2(a.0), b.1.atan2(a.1)];
    for base in critical {
        for k in -3..=3 {
            let t = base + k as f64 * std::f64::consts::PI;
            if full || (t >= lo - 1e-12 && t <= hi + 1e-12) {
                consider(t);
            }
        }
    }
}

/// Include the paper-space bounds of one flattened member.
pub(crate) fn include_geometry_bounds(
    geometry: &SemanticGeometry,
    include: &mut impl FnMut(f64, f64),
) {
    match geometry {
        SemanticGeometry::Line { start, end } => {
            include(start.x, start.y);
            include(end.x, end.y);
        }
        SemanticGeometry::Circle { center, radius, .. } => include_conic_bounds(
            *center,
            (*radius, 0.0),
            (0.0, *radius),
            0.0,
            std::f64::consts::TAU,
            true,
            include,
        ),
        SemanticGeometry::Arc {
            center,
            radius,
            start,
            sweep,
            ..
        } => {
            let full = sweep.abs() >= std::f64::consts::TAU - 1e-12;
            include_conic_bounds(
                *center,
                (*radius, 0.0),
                (0.0, *radius),
                *start,
                *sweep,
                full,
                include,
            )
        }
        SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            start,
            sweep,
            ..
        } => {
            let ratio = ratio.abs();
            let a = (major_axis.x, major_axis.y);
            let b = (-major_axis.y * ratio, major_axis.x * ratio);
            let full = sweep.abs() >= std::f64::consts::TAU - 1e-12;
            include_conic_bounds(*center, a, b, *start, *sweep, full, include)
        }
        _ => {}
    }
}

/// The projected XY bounds centre of the visible + hidden members.
pub(crate) fn projected_centre(
    visible: &[(String, SemanticGeometry)],
    hidden: &[(String, SemanticGeometry)],
) -> Option<Point3> {
    let mut min = [f64::INFINITY, f64::INFINITY];
    let mut max = [f64::NEG_INFINITY, f64::NEG_INFINITY];
    let mut any = false;
    let mut include = |x: f64, y: f64| {
        if x.is_finite() && y.is_finite() {
            min[0] = min[0].min(x);
            min[1] = min[1].min(y);
            max[0] = max[0].max(x);
            max[1] = max[1].max(y);
            any = true;
        }
    };
    for (_, geometry) in visible.iter().chain(hidden.iter()) {
        include_geometry_bounds(geometry, &mut include);
    }
    any.then(|| Point3 {
        x: 0.5 * (min[0] + max[0]),
        y: 0.5 * (min[1] + max[1]),
        z: 0.0,
    })
}

/// The effective hidden `DASHED` linetype of the drawing: the existing row's
/// spelling/pattern when one resolves ASCII case-insensitively, otherwise the
/// deterministic `DASHED` row (`0.5`, `-0.25`, cycle `0.75`) that the insert
/// mode would create. Read-only: never mutates the drawing.
pub(crate) struct EffectiveDashed {
    pub(crate) name: String,
    pub(crate) elements: Vec<f64>,
    pub(crate) cycle: f64,
}

pub(crate) fn effective_dashed(drawing: &DrawingDatabase) -> EffectiveDashed {
    if let Some(existing) = drawing
        .linetypes()
        .find(|linetype| linetype.name.eq_ignore_ascii_case("DASHED"))
    {
        return EffectiveDashed {
            name: existing.name.clone(),
            elements: existing.pattern.elements.clone(),
            cycle: existing.pattern.cycle,
        };
    }
    EffectiveDashed {
        name: "DASHED".to_string(),
        elements: vec![0.5, -0.25],
        cycle: 0.75,
    }
}
