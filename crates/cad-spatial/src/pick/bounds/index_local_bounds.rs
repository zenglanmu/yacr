#![allow(unused_imports, unused_macros)]
use super::*;

/// The local (untransformed) conservative box behind [`pick_world_bounds`].
pub(crate) fn index_local_bounds(geometry: &SemanticGeometry) -> Option<(Point3, Point3)> {
    let mut bounds: Option<(Point3, Point3)> = None;
    match geometry {
        SemanticGeometry::Line { start, end } => {
            if !include_bound_point(&mut bounds, *start) || !include_bound_point(&mut bounds, *end)
            {
                return None;
            }
        }
        SemanticGeometry::Point(point) => {
            if !include_bound_point(&mut bounds, *point) {
                return None;
            }
        }
        // The precise stage tests a SHAPE's anchor point only.
        SemanticGeometry::Shape { position, .. } => {
            if !include_bound_point(&mut bounds, *position) {
                return None;
            }
        }
        SemanticGeometry::Polyline {
            points,
            bulges,
            closed,
            ..
        } => {
            if points.is_empty() {
                return None;
            }
            for point in points {
                if !include_bound_point(&mut bounds, *point) {
                    return None;
                }
            }
            // A bulge replaces its chord with a circular arc. The arc is built
            // in the polyline's best-fit plane (matching the tessellator), so
            // for a non-planar 3D polyline the arc can leave the chord box by
            // far more than the sagitta; bound it by the ball around the arc's
            // centre instead, which contains the whole arc for any plane.
            let count = points.len();
            let last = if *closed {
                count
            } else {
                count.saturating_sub(1)
            };
            let plane_normal = polyline_plane_normal(points);
            for i in 0..last {
                let a = points[i];
                let b = points[(i + 1) % count];
                let bulge = bulges.get(i).copied().unwrap_or(0.0);
                if bulge == 0.0 {
                    continue;
                }
                let (min, max) = bulge_arc_bounds(a, b, bulge, plane_normal)?;
                include_bound_box(&mut bounds, min, max)?;
            }
        }
        SemanticGeometry::Mask { boundary, .. } => {
            for point in boundary {
                if !include_bound_point(&mut bounds, *point) {
                    return None;
                }
            }
        }
        SemanticGeometry::Circle {
            center, radius: r, ..
        }
        | SemanticGeometry::Arc {
            center, radius: r, ..
        } => {
            if !include_bound_point(&mut bounds, *center) {
                return None;
            }
            let radius = r.abs();
            if !radius.is_finite() {
                return None;
            }
            let (min, max) = bounds?;
            bounds = Some(expand_box(min, max, radius));
        }
        SemanticGeometry::Ellipse {
            center,
            major_axis,
            ratio,
            ..
        } => {
            if !include_bound_point(&mut bounds, *center) {
                return None;
            }
            let radius = length3(*major_axis) * (1.0 + ratio.abs());
            if !radius.is_finite() {
                return None;
            }
            let (min, max) = bounds?;
            bounds = Some(expand_box(min, max, radius));
        }
        // A NURBS curve with finite positive weights lies in the convex hull of
        // its control points; the fallback path returns the control points.
        SemanticGeometry::Spline { control_points, .. } => {
            if control_points.is_empty() {
                return None;
            }
            for point in control_points {
                if !include_bound_point(&mut bounds, *point) {
                    return None;
                }
            }
        }
        // A hatch keeps its precise boundary bound (ADR 0018 A.2), never the
        // coarse item AABB.
        SemanticGeometry::Hatch(hatch) => {
            let (min, max) = hatch.local_bounds()?;
            bounds = Some((min, max));
        }
        SemanticGeometry::Mesh(mesh) => {
            if mesh.vertices.is_empty() {
                return None;
            }
            for point in &mesh.vertices {
                if !include_bound_point(&mut bounds, *point) {
                    return None;
                }
            }
        }
        // Text tessellates to the two placeholder-box corners, exactly the box
        // `BoundsAccumulator` uses, so this contains the pickable geometry.
        SemanticGeometry::Text {
            position,
            height,
            text,
            width_factor,
            ..
        } => {
            let h = height.abs().max(1e-9);
            let factor = if width_factor.is_finite() && *width_factor > 0.0 {
                *width_factor
            } else {
                1.0
            };
            if !include_bound_point(&mut bounds, *position) {
                return None;
            }
            if !include_bound_point(
                &mut bounds,
                Point3 {
                    x: position.x + h * text.chars().count() as f64 * factor,
                    y: position.y + h,
                    z: position.z,
                },
            ) {
                return None;
            }
        }
        // ADR-0055: an `ATTDEF` is picked through the text box it would draw,
        // so reuse the `Text` rule instead of duplicating the placeholder math.
        SemanticGeometry::AttributeDefinition(definition) => {
            return index_local_bounds(&definition.text.as_text(&definition.default_value));
        }
        SemanticGeometry::Image {
            origin,
            u,
            v,
            pixels,
            ..
        } => {
            let corner = |du: f64, dv: f64| Point3 {
                x: origin.x + u.x * du + v.x * dv,
                y: origin.y + u.y * du + v.y * dv,
                z: origin.z + u.z * du + v.z * dv,
            };
            for (du, dv) in [
                (0.0, 0.0),
                (pixels[0], 0.0),
                (0.0, pixels[1]),
                (pixels[0], pixels[1]),
            ] {
                if !include_bound_point(&mut bounds, corner(du, dv)) {
                    return None;
                }
            }
        }
        SemanticGeometry::Compound(children) => {
            if children.is_empty() {
                return None;
            }
            for child in children {
                let child = index_local_bounds(child)?;
                bounds = Some(match bounds {
                    Some((min, max)) => (
                        Point3 {
                            x: min.x.min(child.0.x),
                            y: min.y.min(child.0.y),
                            z: min.z.min(child.0.z),
                        },
                        Point3 {
                            x: max.x.max(child.1.x),
                            y: max.y.max(child.1.y),
                            z: max.z.max(child.1.z),
                        },
                    ),
                    None => child,
                });
            }
        }
        // A body's display cache is its only display geometry: the union of the
        // cached tessellation vertices and the edge polylines. A body with an
        // empty display (no mesh, no edges) contributes `None`, exactly like an
        // empty mesh: no box is invented for a body that draws nothing.
        SemanticGeometry::Body3d(body) => {
            for point in &body.display.mesh.vertices {
                if !include_bound_point(&mut bounds, *point) {
                    return None;
                }
            }
            for edge in &body.display.edges {
                for point in edge {
                    if !include_bound_point(&mut bounds, *point) {
                        return None;
                    }
                }
            }
        }
        // A dimension's conservative bound is the union of its display
        // children, matching the compound rule (ADR 0017 A.8).
        SemanticGeometry::Dimension(dimension) => {
            if dimension.display().is_empty() {
                return None;
            }
            for child in dimension.display() {
                let child = index_local_bounds(child)?;
                bounds = Some(match bounds {
                    Some((min, max)) => (
                        Point3 {
                            x: min.x.min(child.0.x),
                            y: min.y.min(child.0.y),
                            z: min.z.min(child.0.z),
                        },
                        Point3 {
                            x: max.x.max(child.1.x),
                            y: max.y.max(child.1.y),
                            z: max.z.max(child.1.z),
                        },
                    ),
                    None => child,
                });
            }
        }
        // A multileader's conservative bound is the union of its display
        // children, matching the compound rule (ADR 0019 decision G).
        SemanticGeometry::MultiLeader(multileader) => {
            if multileader.display().is_empty() {
                return None;
            }
            for child in multileader.display() {
                let child = index_local_bounds(child)?;
                bounds = Some(match bounds {
                    Some((min, max)) => (
                        Point3 {
                            x: min.x.min(child.0.x),
                            y: min.y.min(child.0.y),
                            z: min.z.min(child.0.z),
                        },
                        Point3 {
                            x: max.x.max(child.1.x),
                            y: max.y.max(child.1.y),
                            z: max.z.max(child.1.z),
                        },
                    ),
                    None => child,
                });
            }
        }
        // A table's conservative bound is the union of its display children,
        // matching the compound rule.
        SemanticGeometry::Table(table) => {
            if table.display().is_empty() {
                return None;
            }
            for child in table.display() {
                let child = index_local_bounds(child)?;
                bounds = Some(match bounds {
                    Some((min, max)) => (
                        Point3 {
                            x: min.x.min(child.0.x),
                            y: min.y.min(child.0.y),
                            z: min.z.min(child.0.z),
                        },
                        Point3 {
                            x: max.x.max(child.1.x),
                            y: max.y.max(child.1.y),
                            z: max.z.max(child.1.z),
                        },
                    ),
                    None => child,
                });
            }
        }
        SemanticGeometry::PointCloud {
            transform,
            bounds_min,
            bounds_max,
            ..
        } => {
            bounds = Some(super::transformed_box_corners(
                transform,
                *bounds_min,
                *bounds_max,
            )?);
        }
        // A bare insert is expanded by the caller, never offered as an item; an
        // opaque payload cannot be bounded (and must stay a candidate so its
        // `skipped` entry survives).
        SemanticGeometry::Insert { .. } | SemanticGeometry::Opaque { .. } => return None,
    }
    bounds
}
pub(crate) fn expand_box(min: Point3, max: Point3, radius: f64) -> (Point3, Point3) {
    (
        Point3 {
            x: min.x - radius,
            y: min.y - radius,
            z: min.z - radius,
        },
        Point3 {
            x: max.x + radius,
            y: max.y + radius,
            z: max.z + radius,
        },
    )
}
pub(crate) fn include_bound_box(
    bounds: &mut Option<(Point3, Point3)>,
    min: Point3,
    max: Point3,
) -> Option<()> {
    if !is_finite_point(min) || !is_finite_point(max) {
        return None;
    }
    match bounds {
        Some((lo, hi)) => {
            lo.x = lo.x.min(min.x);
            lo.y = lo.y.min(min.y);
            lo.z = lo.z.min(min.z);
            hi.x = hi.x.max(max.x);
            hi.y = hi.y.max(max.y);
            hi.z = hi.z.max(max.z);
        }
        None => *bounds = Some((min, max)),
    }
    Some(())
}
/// The best-fit plane normal of a polyline, using Newell's method.
///
/// This mirrors the tessellator's `polyline_plane_normal` exactly (including
/// the closing edge and the world-Z fallback for degenerate input), so the arc
/// bound below is computed in the same plane the tessellator draws in.
pub(crate) fn polyline_plane_normal(points: &[Point3]) -> Point3 {
    let world_z = Point3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let n = points.len();
    if n < 3 {
        return world_z;
    }
    let mut acc = Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    for i in 0..n {
        let a = points[i];
        let b = points[(i + 1) % n];
        acc.x += (a.y - b.y) * (a.z + b.z);
        acc.y += (a.z - b.z) * (a.x + b.x);
        acc.z += (a.x - b.x) * (a.y + b.y);
    }
    if length3(acc) < 1e-12 {
        world_z
    } else if cad_geometry::is_xy_parallel(points) {
        // 2D data: `+Z`, never the winding (see `cad_geometry::is_xy_parallel`).
        world_z
    } else {
        scale3(acc, 1.0 / length3(acc))
    }
}
