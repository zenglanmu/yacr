//! Exact orthographic projection of model `CIRCLE`/`ARC` geometry for
//! `DRAWVIEW`.
//!
//! A `DRAWVIEW` direction maps model space through a rotation so the requested
//! plane becomes paper XY; the projected copy is the orthogonal image onto
//! that plane (the depth coordinate is dropped). A circle or arc is a conic, so
//! its projected image is exact and never sampled:
//!
//! * plane parallel to the paper (mapped normal along ±Z): the copy is a
//!   `CIRCLE`/`ARC` with the same radius, the projected centre and the mapped
//!   parameter range;
//! * plane edge-on (mapped normal lies in the paper plane): the copy is a
//!   `LINE` spanning the projected curve — a circle becomes its diameter, an
//!   arc spans the min/max of its projected parameter interval including any
//!   interior extremes;
//! * any other tilt: the copy is an exact `ELLIPSE` (or elliptical arc) built
//!   from the 2×2 singular value decomposition of the projected frame
//!   `[u_xy, v_xy]`.
//!
//! The parameterisation follows the domain frame convention:
//! `arbitrary_axis(normal) = (u, v, n)` and
//! `p(t) = center + radius * (u cos t + v sin t)` — the same convention as
//! `cad_db::transform_geometry` and the tessellator. `Arc` sweeps are signed;
//! a reflection (`det < 0`) reverses the traced direction, so the copied
//! `start`/`sweep` are mirrored/negated to keep the endpoint and midpoint
//! images exact.

use cad_domain::{CadResult, Point3, SemanticGeometry, Transform3};

use crate::app_drawing_view::flatten;

/// Relative tolerance below which the smaller projected semi-axis is treated
/// as zero (edge-on plane → LINE), and below which two equal semi-axes are
/// treated as a circle (plane parallel to the paper).
const RELATIVE_TOLERANCE: f64 = 1e-12;

/// Smallest projected extent a copied curve/line may have; mirrors the
/// zero-length LINE skip `DRAWVIEW` has always applied.
const MIN_EXTENT: f64 = 1e-12;

/// A `DRAWVIEW` copy of `geometry` under `rotation` (the view's model→paper
/// rotation), or `None` when the projection collapses to a point or a
/// zero-length line and is skipped like the existing LINE rule.
pub(crate) fn project_geometry(
    geometry: &SemanticGeometry,
    rotation: &Transform3,
) -> CadResult<Option<SemanticGeometry>> {
    match geometry {
        SemanticGeometry::Line { .. }
        | SemanticGeometry::Polyline { .. }
        | SemanticGeometry::Point(_) => {
            let projected = flatten(cad_db::transform_geometry(geometry, rotation)?);
            if let SemanticGeometry::Line { start, end } = &projected {
                if line_extent(start, end) <= MIN_EXTENT {
                    return Ok(None);
                }
            }
            Ok(Some(projected))
        }
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => Ok(project_frame(
            *center,
            *normal,
            radius.abs(),
            None,
            rotation,
        )),
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => Ok(project_frame(
            *center,
            *normal,
            radius.abs(),
            Some((*start, *sweep)),
            rotation,
        )),
        _ => Ok(None),
    }
}

/// The `type_key` for a projected copy. A CIRCLE/ARC that projects to an
/// edge-on `LINE` or a tilted `ELLIPSE` changes entity class and gets that
/// class's DXF key; every other copy keeps the source key.
pub(crate) fn copy_type_key(
    source_key: &str,
    source: &SemanticGeometry,
    projected: &SemanticGeometry,
) -> String {
    if std::mem::discriminant(source) == std::mem::discriminant(projected) {
        return source_key.to_owned();
    }
    match projected {
        SemanticGeometry::Line { .. } => "AcDbLine".to_owned(),
        SemanticGeometry::Ellipse { .. } => "AcDbEllipse".to_owned(),
        _ => source_key.to_owned(),
    }
}

/// A circle (`arc == None`) or arc (`arc == Some((start, sweep))`) projected
/// onto the paper XY plane after `rotation`.
fn project_frame(
    center: Point3,
    normal: Point3,
    radius: f64,
    arc: Option<(f64, f64)>,
    rotation: &Transform3,
) -> Option<SemanticGeometry> {
    if !radius.is_finite() || radius <= MIN_EXTENT {
        return None;
    }
    // The same plane frame the domain uses for CIRCLE/ARC parameters.
    let (u, v, _) = cad_geometry::arbitrary_axis(normal);
    let c3 = rotation.apply_point(center);
    let u3 = rotation.apply_vector(u);
    let v3 = rotation.apply_vector(v);
    // The projected image of the parameter frame, scaled by the radius:
    // p(t) = c2 + U cos t + V sin t.
    let u2 = (u3.x * radius, u3.y * radius);
    let v2 = (v3.x * radius, v3.y * radius);
    let a = dot(u2, u2);
    let b = dot(u2, v2);
    let d = dot(v2, v2);
    let eigen = principal_axes(a, b, d);
    let s1 = eigen.major.max(0.0).sqrt();
    let s2 = eigen.minor.sqrt();
    if s1 <= MIN_EXTENT {
        return None;
    }
    let (ex, ey) = eigen.axis;
    let theta = ey.atan2(ex);
    let w1 = normalize2(((u2.0 * ex + v2.0 * ey) / s1, (u2.1 * ex + v2.1 * ey) / s1));
    let center2 = Point3 {
        x: c3.x,
        y: c3.y,
        z: 0.0,
    };
    let paper_normal = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let mirrored = det(u2, v2) < 0.0;

    if s2 <= RELATIVE_TOLERANCE * s1 {
        // Edge-on: the whole image lies on one paper line through center2.
        let along_u = dot(u2, w1);
        let along_v = dot(v2, w1);
        let amplitude = along_u.hypot(along_v);
        let (lo, hi) = match arc {
            None => (-amplitude, amplitude),
            Some((start, sweep)) => arc_range(along_u, along_v, start, sweep, amplitude),
        };
        if hi - lo <= MIN_EXTENT {
            return None;
        }
        let start = offset(center2, w1, lo);
        let end = offset(center2, w1, hi);
        return Some(SemanticGeometry::Line { start, end });
    }

    if (s1 - s2) <= RELATIVE_TOLERANCE * s1 {
        // Plane parallel to the paper: the projected image is a circle of
        // radius s1. The 2D map is a rotation (or rotation+reflection); its
        // first column direction alpha is the parameter shift in the standard
        // paper (+Z) frame.
        if let Some((start, sweep)) = arc {
            let alpha = u2.1.atan2(u2.0);
            let (start, sweep) = if mirrored {
                (alpha - start, -sweep)
            } else {
                (start + alpha, sweep)
            };
            return Some(SemanticGeometry::Arc {
                center: center2,
                normal: paper_normal,
                radius: s1,
                start,
                sweep,
            });
        }
        return Some(SemanticGeometry::Circle {
            center: center2,
            normal: paper_normal,
            radius: s1,
        });
    }

    // Tilted plane: exact ellipse. `major_axis` is the larger principal axis;
    // the domain's minor direction is `cross(+Z, major) = J(major)`.
    let major_axis = Point3 {
        x: w1.0 * s1,
        y: w1.1 * s1,
        z: 0.0,
    };
    let (start, sweep) = match arc {
        Some((start, sweep)) => {
            if mirrored {
                (theta - start, -sweep)
            } else {
                (start - theta, sweep)
            }
        }
        None => (0.0, std::f64::consts::TAU),
    };
    Some(SemanticGeometry::Ellipse {
        center: center2,
        normal: paper_normal,
        major_axis,
        ratio: s2 / s1,
        start,
        sweep,
    })
}

/// The min/max of `a cos t + b sin t` for `t` over the arc
/// `[start, start + sweep]`. A sweep of at least one full turn covers the
/// whole range `[-rho, rho]`; otherwise the interval endpoints and every local
/// extreme `delta + kπ` inside the interval are evaluated.
fn arc_range(a: f64, b: f64, start: f64, sweep: f64, rho: f64) -> (f64, f64) {
    if sweep.abs() >= std::f64::consts::TAU - 1e-12 {
        return (-rho, rho);
    }
    let (t0, t1) = (start, start + sweep);
    let (lo, hi) = if t0 <= t1 { (t0, t1) } else { (t1, t0) };
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for t in [t0, t1] {
        let q = a * t.cos() + b * t.sin();
        min = min.min(q);
        max = max.max(q);
    }
    let delta = b.atan2(a);
    let base = ((lo - delta) / std::f64::consts::PI).floor();
    // The interval is shorter than one full turn, so at most three multiples
    // of π can fall inside it.
    for step in 0..=2 {
        let t = delta + (base + step as f64) * std::f64::consts::PI;
        if (lo..=hi).contains(&t) {
            let q = a * t.cos() + b * t.sin();
            min = min.min(q);
            max = max.max(q);
        }
    }
    (min, max)
}

/// The eigen-decomposition of the symmetric 2×2 matrix `[[a, b], [b, d]]`,
/// matching `cad_geometry`'s solver: eigenvalues descending, `axis` is a unit
/// eigenvector of the larger one and `minor` is clamped at `0`.
struct PrincipalAxes {
    major: f64,
    minor: f64,
    axis: (f64, f64),
}

fn principal_axes(a: f64, b: f64, d: f64) -> PrincipalAxes {
    let trace = a + d;
    let diff = a - d;
    let disc = (diff * diff + 4.0 * b * b).sqrt();
    let major = 0.5 * (trace + disc);
    let minor = (0.5 * (trace - disc)).max(0.0);
    let axis = if b.abs() > 1e-300 {
        let len = (b * b + (major - a) * (major - a)).sqrt();
        if len > 1e-300 {
            (b / len, (major - a) / len)
        } else {
            (1.0, 0.0)
        }
    } else if a >= d {
        (1.0, 0.0)
    } else {
        (0.0, 1.0)
    };
    PrincipalAxes { major, minor, axis }
}

fn dot(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.0 + a.1 * b.1
}

fn det(a: (f64, f64), b: (f64, f64)) -> f64 {
    a.0 * b.1 - a.1 * b.0
}

fn normalize2(v: (f64, f64)) -> (f64, f64) {
    let len = v.0.hypot(v.1);
    if len > 1e-300 {
        (v.0 / len, v.1 / len)
    } else {
        (1.0, 0.0)
    }
}

fn offset(center: Point3, direction: (f64, f64), extent: f64) -> Point3 {
    Point3 {
        x: center.x + direction.0 * extent,
        y: center.y + direction.1 * extent,
        z: 0.0,
    }
}

fn line_extent(start: &Point3, end: &Point3) -> f64 {
    (end.x - start.x)
        .hypot(end.y - start.y)
        .hypot(end.z - start.z)
}
