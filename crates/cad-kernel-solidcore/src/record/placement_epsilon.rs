#![allow(unused_imports, unused_macros)]
use super::*;

/// The relative tolerance a baked placement must be a similarity within:
/// columns equal in length to this ratio and perpendicular to this cosine.
pub(crate) const PLACEMENT_EPSILON: f64 = 1e-9;
/// The smallest weight a NURBS control point may carry — the record's own bound.
///
/// Baking a placement divides by the weight, so anything below it (or non-finite)
/// is refused by name instead of producing a NaN coordinate.
pub(crate) const NURBS_MIN_WEIGHT: f64 = 1e-12;
/// Add two vectors.
pub(crate) fn add(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x + b.x,
        y: a.y + b.y,
        z: a.z + b.z,
    }
}
/// Subtract two vectors (`a - b`).
pub(crate) fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}
/// Scale a vector.
pub(crate) fn mul(v: Point3, s: f64) -> Point3 {
    Point3 {
        x: v.x * s,
        y: v.y * s,
        z: v.z * s,
    }
}
/// Dot product.
pub(crate) fn dot(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}
/// Cross product.
pub(crate) fn cross(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}
/// Euclidean length.
pub(crate) fn length(v: Point3) -> f64 {
    dot(v, v).sqrt()
}
/// Unit vector, or the zero vector when `v` vanishes (never a NaN).
pub(crate) fn normalize(v: Point3) -> Point3 {
    let len = length(v);
    if len.is_finite() && len > 1e-12 {
        mul(v, 1.0 / len)
    } else {
        Point3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }
}
/// Whether every coordinate of `p` is finite.
pub(crate) fn finite_point(p: Point3) -> bool {
    p.x.is_finite() && p.y.is_finite() && p.z.is_finite()
}
/// Whether a direction is usable as a frame axis (non-zero after normalising).
pub(crate) fn is_axis(v: Point3) -> bool {
    length(v) > 0.5
}
/// Bake `placement` into a copy of `brep` (the result carries no placement).
///
/// Similarity only: a placement whose scale is non-positive or non-finite, or
/// whose frame mirrors (determinant < 0), is refused with
/// [`PLACEMENT_NOT_SUPPORTED`](crate::PLACEMENT_NOT_SUPPORTED) instead of
/// moving the geometry the wrong way round. Radii **and tolerances** (a length
/// each) are scaled by the uniform scale; directions are renormalised; a cone's
/// half angle is unchanged by a similarity.
pub(crate) fn bake(brep: &BrepData, placement: BrepPlacement) -> Result<BrepData, LiftRefusal> {
    if placement.is_identity() {
        return Ok(brep.clone());
    }
    if !placement.scale.is_finite() || placement.scale <= 0.0 {
        return Err(LiftRefusal::placement(format!(
            "placement scale must be finite and positive, got {}",
            placement.scale
        )));
    }
    if placement.matrix.iter().flatten().any(|v| !v.is_finite()) {
        return Err(LiftRefusal::placement("placement matrix is not finite"));
    }
    let m = &placement.matrix;
    let determinant = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    // A similarity's linear part is an orthonormal frame (determinant ±1). A
    // singular or mirrored frame would bake a collapsed or inside-out body, so
    // it is refused rather than written out.
    if !determinant.is_finite() || determinant <= PLACEMENT_EPSILON {
        return Err(LiftRefusal::placement(format!(
            "placement determinant {determinant} is singular or mirrored; a baked placement \
             must be a proper similarity"
        )));
    }
    // Shear and non-uniform scale do not change the determinant away from 1 when
    // they are mild, so the frame itself is checked: equal column lengths and
    // mutually perpendicular unit columns.
    let mut lengths = [0.0f64; 3];
    let mut columns = [Point3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    }; 3];
    for (index, slot) in lengths.iter_mut().enumerate() {
        let column = Point3 {
            x: m[0][index],
            y: m[1][index],
            z: m[2][index],
        };
        *slot = length(column);
        columns[index] = column;
    }
    let smallest = lengths.iter().copied().fold(f64::INFINITY, f64::min);
    let largest = lengths.iter().copied().fold(0.0f64, f64::max);
    if !(smallest.is_finite() && smallest > 0.0) || largest / smallest > 1.0 + PLACEMENT_EPSILON {
        return Err(LiftRefusal::placement(format!(
            "placement columns have lengths {lengths:?}; a baked placement must scale all three \
             axes equally (non-uniform scale or shear)"
        )));
    }
    for (a, b) in [(0usize, 1usize), (1, 2), (0, 2)] {
        let dot = dot(normalize(columns[a]), normalize(columns[b])).abs();
        if dot > PLACEMENT_EPSILON {
            return Err(LiftRefusal::placement(format!(
                "placement axes {a} and {b} are not perpendicular (cosine {dot}); shear cannot be \
                 baked"
            )));
        }
    }
    let scale = placement.scale;
    let point = |p: Point3| placement.apply(p);
    let direction = |d: Point3| placement.apply_direction(d);

    let mut shells = Vec::with_capacity(brep.shells.len());
    for shell in &brep.shells {
        let mut faces = Vec::with_capacity(shell.faces.len());
        for face in &shell.faces {
            faces.push(BrepFace {
                id: face.id,
                surface: bake_surface(&face.surface, &point, &direction, scale)?,
                reversed: face.reversed,
                loops: face
                    .loops
                    .iter()
                    .map(|loop_| BrepLoop {
                        edges: loop_
                            .edges
                            .iter()
                            .map(|curve| bake_curve(curve, &point, &direction, scale))
                            .collect(),
                    })
                    .collect(),
                // A face's `(u, v)` box is a parameter rectangle, not a length:
                // moving the geometry does not change the parameters.
                domain: face.domain,
                // A tolerance is a length, so a similarity scales it by the
                // one uniform factor. `None` stays unspecified.
                tolerance: face.tolerance.map(|tolerance| tolerance * scale),
            });
        }
        shells.push(BrepShell {
            id: shell.id,
            faces,
        });
    }
    Ok(BrepData {
        shells,
        placement: None,
        tolerance: brep.tolerance.map(|tolerance| tolerance * scale),
        kernel_record: None,
    })
}
/// Bake the placement into one surface.
///
/// A similarity maps a NURBS control **point**, so the net is dehomogenised,
/// moved, and re-homogenised with its weight unchanged (`[x·w, y·w, z·w, w]` is
/// invariant under `p → a·p + t` up to the same weights). Knots are parameters and
/// are left exactly as they are.
pub(crate) fn bake_surface(
    surface: &BrepSurface,
    point: &dyn Fn(Point3) -> Point3,
    direction: &dyn Fn(Point3) -> Point3,
    scale: f64,
) -> Result<BrepSurface, LiftRefusal> {
    Ok(match surface {
        BrepSurface::Plane {
            origin,
            normal,
            u_dir,
        } => BrepSurface::Plane {
            origin: point(*origin),
            normal: direction(*normal),
            u_dir: direction(*u_dir),
        },
        BrepSurface::Sphere {
            center,
            radius,
            u_dir,
            pole,
        } => BrepSurface::Sphere {
            center: point(*center),
            radius: radius * scale,
            u_dir: direction(*u_dir),
            pole: direction(*pole),
        },
        BrepSurface::Torus {
            center,
            normal,
            major_radius,
            minor_radius,
            u_dir,
        } => BrepSurface::Torus {
            center: point(*center),
            normal: direction(*normal),
            major_radius: major_radius * scale,
            minor_radius: minor_radius * scale,
            u_dir: direction(*u_dir),
        },
        BrepSurface::Cylinder {
            origin,
            axis,
            ref_dir,
            radius,
        } => BrepSurface::Cylinder {
            origin: point(*origin),
            axis: direction(*axis),
            ref_dir: direction(*ref_dir),
            radius: radius * scale,
        },
        BrepSurface::Cone {
            origin,
            axis,
            ref_dir,
            radius,
            sin_half_angle,
            cos_half_angle,
        } => BrepSurface::Cone {
            origin: point(*origin),
            axis: direction(*axis),
            ref_dir: direction(*ref_dir),
            radius: radius * scale,
            sin_half_angle: *sin_half_angle,
            cos_half_angle: *cos_half_angle,
        },
        BrepSurface::Nurbs {
            u_knots,
            v_knots,
            points,
        } => {
            // Dehomogenise, move, re-homogenise: a similarity acts on the control
            // point, and the weight is a property of the point, not of its
            // position in space.
            let mut baked = Vec::with_capacity(points.len());
            for (row_index, row) in points.iter().enumerate() {
                let mut baked_row = Vec::with_capacity(row.len());
                for (column_index, coefficient) in row.iter().enumerate() {
                    let w = coefficient[3];
                    if !w.is_finite() || w < NURBS_MIN_WEIGHT {
                        return Err(LiftRefusal::unsupported(format!(
                            "a NURBS control point at ({row_index}, {column_index}) has weight \
                             {w}; baking a placement needs a finite positive weight (>= \
                             {NURBS_MIN_WEIGHT}), so the coordinate is refused rather than \
                             divided by it"
                        )));
                    }
                    let control = point(Point3 {
                        x: coefficient[0] / w,
                        y: coefficient[1] / w,
                        z: coefficient[2] / w,
                    });
                    baked_row.push([control.x * w, control.y * w, control.z * w, w]);
                }
                baked.push(baked_row);
            }
            BrepSurface::Nurbs {
                u_knots: u_knots.clone(),
                v_knots: v_knots.clone(),
                points: baked,
            }
        }
        BrepSurface::Unsupported { type_key } => BrepSurface::Unsupported {
            type_key: type_key.clone(),
        },
    })
}
pub(crate) fn bake_curve(
    curve: &BrepCurve,
    point: &dyn Fn(Point3) -> Point3,
    direction: &dyn Fn(Point3) -> Point3,
    scale: f64,
) -> BrepCurve {
    match curve {
        BrepCurve::Line { start, end } => BrepCurve::Line {
            start: point(*start),
            end: point(*end),
        },
        BrepCurve::Circle {
            center,
            normal,
            u_dir,
            radius,
        } => BrepCurve::Circle {
            center: point(*center),
            normal: direction(*normal),
            u_dir: direction(*u_dir),
            radius: radius * scale,
        },
        BrepCurve::Arc {
            center,
            normal,
            u_dir,
            radius,
            start,
            end,
        } => BrepCurve::Arc {
            center: point(*center),
            normal: direction(*normal),
            u_dir: direction(*u_dir),
            radius: radius * scale,
            start: point(*start),
            end: point(*end),
        },
        BrepCurve::Unsupported { type_key } => BrepCurve::Unsupported {
            type_key: type_key.clone(),
        },
    }
}
