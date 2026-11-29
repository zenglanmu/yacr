#![allow(unused_imports, unused_macros)]
use super::*;

/// Convert one selected closed entity into a `HatchLoop` in the hatch's OCS.
///
/// `plane = None` in the first pass only collects shapes before the hatch has
/// been found; the second pass always supplies the hatch plane and performs the
/// coplanarity check.
pub(crate) fn boundary_loop(
    entity: &DbEntity,
    plane: Option<&HatchGeometry>,
) -> CadResult<HatchLoop> {
    match &entity.geometry {
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed: true,
            ..
        } => {
            if points.len() < 3 {
                return Err(invalid(
                    "hatchsetboundary.degenerate",
                    format!("polyline {} has fewer than three vertices", entity.id.0),
                ));
            }
            if !bulges.is_empty() && bulges.len() != points.len() {
                return Err(invalid(
                    "hatchsetboundary.degenerate",
                    format!(
                        "polyline {} has {} bulges for {} vertices",
                        entity.id.0,
                        bulges.len(),
                        points.len()
                    ),
                ));
            }
            if points.iter().any(|point| !is_finite_point(*point)) {
                return Err(invalid(
                    "hatchsetboundary.degenerate",
                    format!("polyline {} has a non-finite vertex", entity.id.0),
                ));
            }
            let Some(hatch) = plane else {
                return Ok(HatchLoop::new(
                    Vec::new(),
                    Vec::new(),
                    HatchLoopFlags(HatchLoopFlags::POLYLINE),
                ));
            };
            let to_2d = plane_projection(&hatch.plane());
            for point in points {
                require_on_plane(*point, hatch, "polyline")?;
            }
            let local: Vec<[f64; 2]> = points.iter().map(|point| to_2d(*point)).collect();
            let bulges = if bulges.is_empty() {
                vec![0.0; local.len()]
            } else {
                bulges.clone()
            };
            Ok(HatchLoop::new(
                local,
                bulges,
                HatchLoopFlags(HatchLoopFlags::POLYLINE),
            ))
        }
        SemanticGeometry::Polyline { closed: false, .. } => Err(invalid(
            "hatchsetboundary.not_closed",
            format!("polyline {} is open", entity.id.0),
        )),
        SemanticGeometry::Circle {
            center,
            normal,
            radius,
        } => {
            if !radius.is_finite() || *radius <= 0.0 {
                return Err(invalid(
                    "hatchsetboundary.degenerate",
                    format!("circle {} has a non-positive radius", entity.id.0),
                ));
            }
            let Some(hatch) = plane else {
                return Ok(HatchLoop::new(
                    Vec::new(),
                    Vec::new(),
                    HatchLoopFlags(HatchLoopFlags::POLYLINE),
                ));
            };
            require_on_plane(*center, hatch, "circle")?;
            require_parallel_normal(*normal, hatch, "circle")?;
            let to_2d = plane_projection(&hatch.plane());
            let center = to_2d(*center);
            let bulge = std::f64::consts::FRAC_PI_8.tan();
            let points = (0..4)
                .map(|index| {
                    let angle = index as f64 * std::f64::consts::FRAC_PI_2;
                    let (sin, cos) = angle.sin_cos();
                    [center[0] + radius * cos, center[1] + radius * sin]
                })
                .collect();
            Ok(HatchLoop::new(
                points,
                vec![bulge; 4],
                HatchLoopFlags(HatchLoopFlags::POLYLINE),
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
            if !ratio.is_finite() || ratio.abs() <= 0.0 {
                return Err(invalid(
                    "hatchsetboundary.degenerate",
                    format!("ellipse {} has a degenerate ratio", entity.id.0),
                ));
            }
            if (sweep.abs() - std::f64::consts::TAU).abs() > 1e-6 {
                return Err(invalid(
                    "hatchsetboundary.open_ellipse",
                    format!(
                        "ellipse {} is not a full ellipse (sweep {}), so it is not a closed \
                         boundary",
                        entity.id.0, sweep
                    ),
                ));
            }
            let Some(hatch) = plane else {
                return Ok(HatchLoop::new(
                    Vec::new(),
                    Vec::new(),
                    HatchLoopFlags(HatchLoopFlags::POLYLINE),
                ));
            };
            require_on_plane(*center, hatch, "ellipse")?;
            require_parallel_normal(*normal, hatch, "ellipse")?;
            let Some(major_unit) = unit(*major_axis) else {
                return Err(invalid(
                    "hatchsetboundary.degenerate",
                    format!("ellipse {} has a degenerate major axis", entity.id.0),
                ));
            };
            let Some(normal_unit) = unit(*normal) else {
                return Err(invalid(
                    "hatchsetboundary.degenerate",
                    format!("ellipse {} has a degenerate normal", entity.id.0),
                ));
            };
            let major_length = length(*major_axis);
            if !major_length.is_finite() || major_length <= 0.0 {
                return Err(invalid(
                    "hatchsetboundary.degenerate",
                    format!("ellipse {} has a degenerate major axis length", entity.id.0),
                ));
            }
            let minor = scale(cross(normal_unit, major_unit), major_length * ratio.abs());
            let to_2d = plane_projection(&hatch.plane());
            let points = (0..ELLIPSE_SEGMENTS)
                .map(|index| {
                    let t = *start + sweep * index as f64 / ELLIPSE_SEGMENTS as f64;
                    let (sin, cos) = t.sin_cos();
                    to_2d(add(
                        *center,
                        add(scale(*major_axis, cos), scale(minor, sin)),
                    ))
                })
                .collect();
            Ok(HatchLoop::new(
                points,
                vec![0.0; ELLIPSE_SEGMENTS],
                HatchLoopFlags(HatchLoopFlags::POLYLINE),
            ))
        }
        other => Err(CadError::Unsupported(format!(
            "hatchsetboundary.unsupported_boundary: {} is not a closed boundary",
            class_name(other)
        ))),
    }
}
/// Require a point to lie on the hatch plane's OCS surface.
pub(crate) fn require_on_plane(point: Point3, hatch: &HatchGeometry, shape: &str) -> CadResult<()> {
    if !is_finite_point(point) {
        return Err(invalid(
            "hatchsetboundary.degenerate",
            format!("{shape} boundary has a non-finite point"),
        ));
    }
    let plane = hatch.plane();
    let to_2d = plane_projection(&plane);
    let round_trip = plane.to_world(to_2d(point));
    let scale = point.x.abs().max(point.y.abs()).max(point.z.abs()).max(1.0);
    if length(sub(round_trip, point)) > PLANE_TOLERANCE * scale {
        return Err(invalid(
            "hatchsetboundary.non_planar",
            format!(
                "{shape} boundary point ({}, {}, {}) is not on the hatch plane; it cannot be \
                 flattened without changing the geometry",
                point.x, point.y, point.z
            ),
        ));
    }
    Ok(())
}
/// Require a circle/ellipse normal to be parallel to the hatch plane normal.
pub(crate) fn require_parallel_normal(
    normal: Point3,
    hatch: &HatchGeometry,
    shape: &str,
) -> CadResult<()> {
    let Some(normal) = unit(normal) else {
        return Err(invalid(
            "hatchsetboundary.degenerate",
            format!("{shape} boundary has a degenerate normal"),
        ));
    };
    let plane_normal = hatch.plane().normal;
    if (dot(normal, plane_normal).abs() - 1.0).abs() > PLANE_TOLERANCE {
        return Err(invalid(
            "hatchsetboundary.non_planar",
            format!(
                "{shape} boundary normal is not parallel to the hatch plane normal; it is not \
                 coplanar with the hatch"
            ),
        ));
    }
    Ok(())
}
pub(crate) fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}
pub(crate) fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
pub(crate) fn scale(v: Point3, factor: f64) -> Point3 {
    Point3 {
        x: v.x * factor,
        y: v.y * factor,
        z: v.z * factor,
    }
}
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
pub(crate) fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}
pub(crate) fn length(v: Point3) -> f64 {
    dot(v, v).sqrt()
}
pub(crate) fn unit(v: Point3) -> Option<Point3> {
    let len = length(v);
    (len.is_finite() && len > 1e-12).then(|| scale(v, 1.0 / len))
}
