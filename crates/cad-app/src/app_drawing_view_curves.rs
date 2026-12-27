//! Exact orthographic projection of model `CIRCLE`/`ARC`/`ELLIPSE`/`SPLINE`
//! geometry for `DRAWVIEW`.
//!
//! A `DRAWVIEW` direction maps model space through a rotation so the requested
//! plane becomes paper XY; the projected copy is the orthogonal image onto
//! that plane (the depth coordinate is dropped). A circle, arc or ellipse is a
//! conic, so its projected image is exact and never sampled:
//!
//! * plane parallel to the paper (mapped normal along ±Z): the copy is a
//!   `CIRCLE`/`ARC` with the same radius, the projected centre and the mapped
//!   parameter range (an ellipse whose image is circular becomes a
//!   `CIRCLE`/`ARC` with the projected semi-axis as its radius);
//! * plane edge-on (mapped normal lies in the paper plane): the copy is a
//!   `LINE` spanning the projected curve — a full circle or ellipse becomes
//!   its diameter, an arc/partial ellipse spans the min/max of its projected
//!   parameter interval including any interior extremes;
//! * any other tilt: the copy is an exact `ELLIPSE` (or elliptical arc) built
//!   from the 2×2 singular value decomposition of the projected parameter
//!   frame (`[u_xy, v_xy]` for circles/arcs, `[major_xy, minor_xy]` for
//!   ellipses).
//!
//! The parameterisation follows the domain frame convention:
//! `arbitrary_axis(normal) = (u, v, n)` and
//! `p(t) = center + radius * (u cos t + v sin t)` for circles/arcs, and
//! `p(t) = center + major_axis cos t + minor_dir * |major_axis| * ratio sin t`
//! with `minor_dir = cross(normal, major_unit)` for ellipses — the same
//! convention as `cad_db::transform_geometry` and the tessellator. Sweeps are
//! signed; a reflection (`det < 0`) reverses the traced direction, so the
//! copied `start`/`sweep` are mirrored/negated to keep the endpoint and
//! midpoint images exact. A full ellipse (`|sweep|` covers one turn) has no
//! distinct start, so its copy is the canonical full conic (`start = 0`,
//! `sweep = 2π`, or a `CIRCLE`/diameter `LINE`).
//!
//! A `SPLINE` is a NURBS curve, which is **affinely invariant**: the view
//! rotation is affine and dropping z is linear, so mapping every control point
//! through the rotation and flattening its z to `0` yields the exact projected
//! NURBS curve with the same degree, knot vector, weights and `closed` flag —
//! no sampling, no refitting and no reparameterisation. A curve seen edge-on
//! may flatten into a straight/coincident control polygon, which is still a
//! valid `SPLINE` entity and the correct geometric image. The copy is made
//! verbatim: `DRAWVIEW` does not validate the NURBS data (control-point and
//! weight counts, knots, finite values) and passes malformed definitions
//! through as they are (only the control points are rotated and flattened).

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
        } => {
            let (u, _, _) = cad_geometry::arbitrary_axis(*normal);
            Ok(project_conic(
                *center,
                *normal,
                cad_geometry::scale(u, radius.abs()),
                1.0,
                None,
                rotation,
            ))
        }
        SemanticGeometry::Arc {
            center,
            normal,
            radius,
            start,
            sweep,
        } => {
            let (u, _, _) = cad_geometry::arbitrary_axis(*normal);
            Ok(project_conic(
                *center,
                *normal,
                cad_geometry::scale(u, radius.abs()),
                1.0,
                Some((*start, *sweep)),
                rotation,
            ))
        }
        SemanticGeometry::Ellipse {
            center,
            normal,
            major_axis,
            ratio,
            start,
            sweep,
        } => {
            // A full ellipse is the whole conic: its copy is canonical
            // (CIRCLE, diameter LINE, or ELLIPSE with start 0 / sweep 2π).
            let arc = if full_turn(*sweep) {
                None
            } else {
                Some((*start, *sweep))
            };
            Ok(project_conic(
                *center,
                *normal,
                *major_axis,
                ratio.abs(),
                arc,
                rotation,
            ))
        }
        SemanticGeometry::Spline {
            degree,
            knots,
            control_points,
            weights,
            closed,
        } => {
            // NURBS affine invariance: the rotation maps control points and
            // the paper plane drops z, so the projected NURBS keeps
            // `degree`/`knots`/`weights`/`closed` and uses the flattened
            // control polygon. No NURBS validation or refit.
            let projected = control_points
                .iter()
                .map(|point| {
                    let mapped = rotation.apply_point(*point);
                    Point3 {
                        x: mapped.x,
                        y: mapped.y,
                        z: 0.0,
                    }
                })
                .collect();
            Ok(Some(SemanticGeometry::Spline {
                degree: *degree,
                knots: knots.clone(),
                control_points: projected,
                weights: weights.clone(),
                closed: *closed,
            }))
        }
        _ => Ok(None),
    }
}

/// The `type_key` for a projected copy. A projected conic can change entity
/// class (edge-on `LINE`, circular image, tilted `ELLIPSE`); each projected
/// kind gets its own DXF class key, while a copy that keeps its source class
/// (`CIRCLE`→`CIRCLE`, `ARC`→`ARC`, `ELLIPSE`→`ELLIPSE`, `SPLINE`→`SPLINE`)
/// keeps the source key.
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
        SemanticGeometry::Circle { .. } => "AcDbCircle".to_owned(),
        SemanticGeometry::Arc { .. } => "AcDbArc".to_owned(),
        SemanticGeometry::Ellipse { .. } => "AcDbEllipse".to_owned(),
        SemanticGeometry::Spline { .. } => "AcDbSpline".to_owned(),
        _ => source_key.to_owned(),
    }
}

/// A full conic (`arc == None`) or partial conic arc (`arc == Some((start,
/// sweep))`) projected onto the paper XY plane after `rotation`.
/// `major_axis` is the semi-major axis vector and `ratio` the non-negative
/// minor/major length ratio; the minor direction is `cross(normal,
/// major_axis)`, matching the tessellator and `cad_db::transform_geometry`.
fn project_conic(
    center: Point3,
    normal: Point3,
    major_axis: Point3,
    ratio: f64,
    arc: Option<(f64, f64)>,
    rotation: &Transform3,
) -> Option<SemanticGeometry> {
    let major_len = cad_geometry::length(major_axis);
    if !major_len.is_finite() || major_len <= MIN_EXTENT || !ratio.is_finite() {
        return None;
    }
    // The source parameterisation p(t) = c + major·cos t + minor·sin t.
    let major_unit = cad_geometry::scale(major_axis, 1.0 / major_len);
    let minor_vec = cad_geometry::scale(
        ellipse_minor_direction(normal, major_unit),
        major_len * ratio,
    );
    let c3 = rotation.apply_point(center);
    let a3 = rotation.apply_vector(major_axis);
    let b3 = rotation.apply_vector(minor_vec);
    // The projected image of the parameter frame:
    // p(t) = c2 + A cos t + B sin t.
    let a2 = (a3.x, a3.y);
    let b2 = (b3.x, b3.y);
    let a = dot(a2, a2);
    let b = dot(a2, b2);
    let d = dot(b2, b2);
    let eigen = principal_axes(a, b, d);
    let s1 = eigen.major.max(0.0).sqrt();
    let s2 = eigen.minor.sqrt();
    if s1 <= MIN_EXTENT {
        return None;
    }
    let (ex, ey) = eigen.axis;
    let theta = ey.atan2(ex);
    let w1 = normalize2(((a2.0 * ex + b2.0 * ey) / s1, (a2.1 * ex + b2.1 * ey) / s1));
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
    let mirrored = det(a2, b2) < 0.0;

    if s2 <= RELATIVE_TOLERANCE * s1 {
        // Edge-on: the whole image lies on one paper line through center2.
        let along_u = dot(a2, w1);
        let along_v = dot(b2, w1);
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
        // The projected image is a circle of radius s1. The 2D map is a
        // rotation (or rotation+reflection); its first parameter direction
        // alpha is the parameter shift in the standard paper (+Z) frame.
        if let Some((start, sweep)) = arc {
            let alpha = a2.1.atan2(a2.0);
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

/// Whether a signed sweep covers the whole conic (the same full-turn rule the
/// edge-on range and the tessellator use).
fn full_turn(sweep: f64) -> bool {
    sweep.abs() >= std::f64::consts::TAU - 1e-12
}

/// Unit minor-axis direction for an ellipse with plane normal `normal` and
/// unit major axis `major_unit`: `cross(normal, major_unit)`, matching
/// `cad_geometry`'s ellipse frame used by the tessellator and
/// `cad_db::transform_geometry`. A normal parallel to the major axis is
/// degenerate; the fallback keeps a usable perpendicular frame.
pub(crate) fn ellipse_minor_direction(normal: Point3, major_unit: Point3) -> Point3 {
    let n = cad_geometry::normalize(normal);
    let m = cad_geometry::normalize(major_unit);
    let minor = cad_geometry::cross(n, m);
    if cad_geometry::length(minor) >= 1e-9 {
        return cad_geometry::normalize(minor);
    }
    let fallback = cad_geometry::cross(
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        m,
    );
    if cad_geometry::length(fallback) >= 1e-9 {
        return cad_geometry::normalize(fallback);
    }
    Point3 {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    }
}

/// The min/max of `a cos t + b sin t` for `t` over the arc
/// `[start, start + sweep]`. A sweep of at least one full turn covers the
/// whole range `[-rho, rho]`; otherwise the interval endpoints and every local
/// extreme `delta + kπ` inside the interval are evaluated.
fn arc_range(a: f64, b: f64, start: f64, sweep: f64, rho: f64) -> (f64, f64) {
    if full_turn(sweep) {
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
