//! Projection, conic-fit and polygon-fallback helpers for `SECTIONPROPS`.
//!
//! The command in `crate::app_section_props` owns the selection walk, the
//! unified exact integrator (`ExactRegion` / `exact_union_props`) and the
//! report. This module keeps the pieces that map stored geometry into the
//! selection frame or only feed that integrator:
//!
//! * `hatch_frame_point`, `hatch_frame_vector` and `sampled_loop_moments` map a
//!   HATCH plane loop (points, arcs, sampled elliptical edges) into the
//!   selection frame;
//! * `conic_region` and `rational_spline_conic` build the exact CIRCLE / full
//!   ELLIPSE region — the latter fits a conic through 5 exact rational-spline
//!   points and verifies it against 20 more before trusting it;
//! * `plastic_modulus` is the sampled-outline plastic-modulus fallback: it
//!   splits every sign-weighted loop on the equal-area axis and returns `None`
//!   for holes or mixed winding instead of a guessed value.

use cad_domain::{Point3, SemanticGeometry, WorkPlane};
use cad_geometry::{bulged_ring_moments, reexpress, PlanarMoments};

use crate::app_section_props::{ConicKind, ConicRegion, ConicSection};

pub(crate) fn hatch_frame_point(
    plane: cad_domain::HatchPlane,
    frame: WorkPlane,
    point: [f64; 2],
) -> [f64; 2] {
    let world = plane.to_world(point);
    let d = Point3 {
        x: world.x - frame.origin.x,
        y: world.y - frame.origin.y,
        z: world.z - frame.origin.z,
    };
    [dot3(d, frame.u), dot3(d, frame.v)]
}

pub(crate) fn hatch_frame_vector(
    plane: cad_domain::HatchPlane,
    frame: WorkPlane,
    vector: [f64; 2],
) -> [f64; 2] {
    let origin = plane.to_world([0.0, 0.0]);
    let u3 = plane.to_world([1.0, 0.0]);
    let v3 = plane.to_world([0.0, 1.0]);
    let world = Point3 {
        x: (u3.x - origin.x) * vector[0] + (v3.x - origin.x) * vector[1],
        y: (u3.y - origin.y) * vector[0] + (v3.y - origin.y) * vector[1],
        z: (u3.z - origin.z) * vector[0] + (v3.z - origin.z) * vector[1],
    };
    [dot3(world, frame.u), dot3(world, frame.v)]
}

pub(crate) fn sampled_loop_moments(
    loop_: &cad_domain::HatchLoop,
    hatch_plane: WorkPlane,
    frame: WorkPlane,
) -> Option<PlanarMoments> {
    let bulges = if loop_.bulges.is_empty() {
        vec![0.0; loop_.points.len()]
    } else if loop_.bulges.len() == loop_.points.len() {
        loop_.bulges.clone()
    } else {
        return None;
    };
    let moments = bulged_ring_moments(&loop_.points, &bulges)?.with_positive_area();
    reexpress(moments, hatch_plane, frame)
}

/// Project one selected CIRCLE/full ELLIPSE into the selection frame.
pub(crate) fn conic_region(entity: &cad_db::DbEntity, frame: WorkPlane) -> Option<ConicRegion> {
    let center = match &entity.geometry {
        SemanticGeometry::Circle { center, .. } | SemanticGeometry::Ellipse { center, .. } => {
            let d = Point3 {
                x: center.x - frame.origin.x,
                y: center.y - frame.origin.y,
                z: center.z - frame.origin.z,
            };
            [dot3(d, frame.u), dot3(d, frame.v)]
        }
        _ => return None,
    };
    let conic = match &entity.geometry {
        SemanticGeometry::Circle { radius, .. } if radius.is_finite() && *radius > 0.0 => {
            ConicSection {
                kind: ConicKind::Circle { radius: *radius },
            }
        }
        SemanticGeometry::Ellipse {
            normal,
            major_axis,
            ratio,
            sweep,
            ..
        } if sweep.abs() >= std::f64::consts::TAU - 1e-6 && ratio.is_finite() && *ratio > 0.0 => {
            let major = length3(*major_axis);
            if !(major.is_finite() && major > 0.0) {
                return None;
            }
            let major_unit = unit3(*major_axis)?;
            let normal = unit3(*normal)?;
            let minor_unit = unit3(cross3(normal, major_unit))?;
            let e1 = [dot3(major_unit, frame.u), dot3(major_unit, frame.v)];
            let e2 = [dot3(minor_unit, frame.u), dot3(minor_unit, frame.v)];
            ConicSection {
                kind: ConicKind::Ellipse {
                    major,
                    minor: major * ratio,
                    e1,
                    e2,
                },
            }
        }
        _ => return None,
    };
    Some(ConicRegion { conic, center })
}

/// Fit an ellipse to 5 exact points of a rational quadratic spline.
///
/// The standard rational quadratic circle/ellipse NURBS is exactly a conic; the
/// fit is verified against 20 further exact curve points before it is trusted.
pub(crate) fn rational_spline_conic(
    degree: u32,
    knots: &[f64],
    control_points: &[Point3],
    weights: &[f64],
    frame: WorkPlane,
) -> Option<ConicRegion> {
    if !(2..=7).contains(&degree)
        || control_points.len() != weights.len()
        || weights
            .iter()
            .any(|weight| !weight.is_finite() || *weight <= 0.0)
    {
        return None;
    }
    let flat: Vec<Point3> = control_points
        .iter()
        .map(|point| {
            let d = Point3 {
                x: point.x - frame.origin.x,
                y: point.y - frame.origin.y,
                z: point.z - frame.origin.z,
            };
            Point3 {
                x: dot3(d, frame.u),
                y: dot3(d, frame.v),
                z: 0.0,
            }
        })
        .collect();
    let curve = match cad_geometry::NurbsCurve::new(
        degree as usize,
        flat,
        knots.to_vec(),
        weights.to_vec(),
    ) {
        Ok(curve) => curve,
        Err(_) => return None,
    };
    let (start, end) = curve.domain();
    if !(start.is_finite() && end.is_finite() && end > start) {
        return None;
    }
    let first = curve.evaluate(start);
    let last = curve.evaluate(end);
    if (first.x - last.x).hypot(first.y - last.y) > 1e-6 {
        return None;
    }
    let fit_points: [[f64; 2]; 5] = std::array::from_fn(|index| {
        let t = start + (end - start) * (index as f64 + 0.5) / 5.0;
        let point = curve.evaluate(t);
        [point.x, point.y]
    });
    let coefficients = fit_conic(&fit_points)?;
    // Verify against further exact curve points.
    for index in 0..20 {
        let t = start + (end - start) * (index as f64 + 0.25) / 20.0;
        let point = curve.evaluate(t);
        let residual = conic_residual(coefficients, point.x, point.y);
        let scale = 1.0 + point.x.abs() + point.y.abs();
        if residual.abs() > 1e-6 * scale * scale {
            return None;
        }
    }
    conic_from_coefficients(coefficients)
}

fn conic_residual(coefficients: [f64; 6], x: f64, y: f64) -> f64 {
    coefficients[0] * x * x
        + coefficients[1] * x * y
        + coefficients[2] * y * y
        + coefficients[3] * x
        + coefficients[4] * y
        + coefficients[5]
}

fn fit_conic(points: &[[f64; 2]; 5]) -> Option<[f64; 6]> {
    for fixed in 0..6 {
        let mut matrix = [[0.0f64; 5]; 5];
        let mut rhs = [0.0f64; 5];
        for (row, point) in points.iter().enumerate() {
            let [x, y] = *point;
            let basis = [x * x, x * y, y * y, x, y, 1.0];
            let mut column = 0;
            for (coefficient, value) in basis.iter().enumerate() {
                if coefficient == fixed {
                    continue;
                }
                matrix[row][column] = *value;
                column += 1;
            }
            rhs[row] = -basis[fixed];
        }
        if let Some(solution) = solve5(matrix, rhs) {
            let mut coefficients = [0.0f64; 6];
            let mut column = 0;
            for (coefficient, value) in coefficients.iter_mut().enumerate() {
                if coefficient == fixed {
                    *value = 1.0;
                } else {
                    *value = solution[column];
                    column += 1;
                }
            }
            return Some(coefficients);
        }
    }
    None
}

fn solve5(mut matrix: [[f64; 5]; 5], mut rhs: [f64; 5]) -> Option<[f64; 5]> {
    for column in 0..5 {
        let mut pivot = column;
        for row in column + 1..5 {
            if matrix[row][column].abs() > matrix[pivot][column].abs() {
                pivot = row;
            }
        }
        if matrix[pivot][column].abs() <= 1e-12 {
            return None;
        }
        matrix.swap(column, pivot);
        rhs.swap(column, pivot);
        let pivot_row = matrix[column];
        for row in column + 1..5 {
            let factor = matrix[row][column] / pivot_row[column];
            if factor == 0.0 {
                continue;
            }
            for (entry, value) in matrix[row].iter_mut().enumerate().skip(column) {
                *value -= factor * pivot_row[entry];
            }
            rhs[row] -= factor * rhs[column];
        }
    }
    let mut solution = [0.0f64; 5];
    for row in (0..5).rev() {
        let mut value = rhs[row];
        for (column, coefficient) in matrix[row].iter().enumerate().skip(row + 1) {
            value -= coefficient * solution[column];
        }
        solution[row] = value / matrix[row][row];
    }
    Some(solution)
}

fn conic_from_coefficients(coefficients: [f64; 6]) -> Option<ConicRegion> {
    let [a, b, c, d, e, f] = coefficients;
    let q11 = a;
    let q12 = b * 0.5;
    let q22 = c;
    let det = q11 * q22 - q12 * q12;
    if !det.is_finite() || det <= 1e-12 {
        return None;
    }
    let center = [
        -(q22 * d - q12 * e) / (2.0 * det),
        -(-q12 * d + q11 * e) / (2.0 * det),
    ];
    let [cx, cy] = center;
    let constant = a * cx * cx + b * cx * cy + c * cy * cy + d * cx + e * cy + f;
    if !(constant.is_finite() && constant < 0.0) {
        return None;
    }
    let mean = (q11 + q22) * 0.5;
    let diff = (q11 - q22) * 0.5;
    let radius = diff.hypot(q12);
    let l1 = mean + radius;
    let l2 = mean - radius;
    if !(l1.is_finite() && l2.is_finite() && l1 > 0.0 && l2 > 0.0) {
        return None;
    }
    let axis1 = if q12.abs() <= 1e-15 {
        [1.0, 0.0]
    } else {
        let direction = [q12, l1 - q11];
        let length = direction[0].hypot(direction[1]);
        [direction[0] / length, direction[1] / length]
    };
    let axis2 = [-axis1[1], axis1[0]];
    let semi1 = (-constant / l1).sqrt();
    let semi2 = (-constant / l2).sqrt();
    let (major, e1, minor, e2) = if semi1 >= semi2 {
        (semi1, axis1, semi2, axis2)
    } else {
        (semi2, axis2, semi1, axis1)
    };
    if !(major.is_finite() && minor.is_finite() && major > 0.0 && minor > 0.0) {
        return None;
    }
    Some(ConicRegion {
        conic: ConicSection {
            kind: ConicKind::Ellipse {
                major,
                minor,
                e1,
                e2,
            },
        },
        center,
    })
}

pub(crate) fn dot3(a: Point3, b: Point3) -> f64 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross3(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.y * b.z - a.z * b.y,
        y: a.z * b.x - a.x * b.z,
        z: a.x * b.y - a.y * b.x,
    }
}

fn length3(v: Point3) -> f64 {
    v.x.hypot(v.y).hypot(v.z)
}

fn unit3(v: Point3) -> Option<Point3> {
    let length = length3(v);
    (length.is_finite() && length > 1e-12).then(|| Point3 {
        x: v.x / length,
        y: v.y / length,
        z: v.z / length,
    })
}

/// Signed shoelace area of one projected loop.
fn signed_area(loop_: &[[f64; 2]]) -> f64 {
    let mut sum = 0.0;
    for index in 0..loop_.len() {
        let a = loop_[index];
        let b = loop_[(index + 1) % loop_.len()];
        sum += a[0] * b[1] - b[0] * a[1];
    }
    sum * 0.5
}

/// `∫ t dA` for a CCW loop, with `t = p · direction`.
fn first_moment(loop_: &[[f64; 2]], direction: [f64; 2]) -> f64 {
    let mut sum = 0.0;
    for index in 0..loop_.len() {
        let a = loop_[index];
        let b = loop_[(index + 1) % loop_.len()];
        let cross = a[0] * b[1] - b[0] * a[1];
        let ta = a[0] * direction[0] + a[1] * direction[1];
        let tb = b[0] * direction[0] + b[1] * direction[1];
        sum += (ta + tb) * cross;
    }
    sum / 6.0
}

/// Clip one CCW loop by `t >= offset` or `t <= offset`.
fn clip_loop(
    loop_: &[[f64; 2]],
    direction: [f64; 2],
    offset: f64,
    keep_above: bool,
) -> Vec<[f64; 2]> {
    let mut out = Vec::with_capacity(loop_.len() + 1);
    if loop_.len() < 3 {
        return out;
    }
    let coordinate = |p: [f64; 2]| p[0] * direction[0] + p[1] * direction[1];
    let inside = |p: [f64; 2]| {
        let t = coordinate(p);
        if keep_above {
            t >= offset
        } else {
            t <= offset
        }
    };
    for index in 0..loop_.len() {
        let current = loop_[index];
        let next = loop_[(index + 1) % loop_.len()];
        let current_in = inside(current);
        let next_in = inside(next);
        if current_in {
            out.push(current);
        }
        if current_in != next_in {
            let tc = coordinate(current);
            let tn = coordinate(next);
            let denominator = tn - tc;
            if denominator.abs() > 1e-15 {
                let fraction = (offset - tc) / denominator;
                out.push([
                    current[0] + (next[0] - current[0]) * fraction,
                    current[1] + (next[1] - current[1]) * fraction,
                ]);
            }
        }
    }
    out
}

/// Area of the sign-weighted loops above `offset` along `direction`.
fn area_above(loops: &[(Vec<[f64; 2]>, f64)], direction: [f64; 2], offset: f64) -> f64 {
    loops
        .iter()
        .map(|(loop_, sign)| *sign * signed_area(&clip_loop(loop_, direction, offset, true)))
        .sum()
}

/// Plastic section modulus about the axis at `direction`'s perpendicular.
///
/// `direction` is the distance coordinate (the extreme-fibre direction): for
/// bending about the u axis it is `[0, 1]`, and the equal-area axis is the line
/// `t = s` where `t = p · direction`. Every loop must be positively wound; holes
/// and mixed winding return `None` instead of a guessed value.
pub(crate) fn plastic_modulus(loops: &[(Vec<[f64; 2]>, f64)], direction: [f64; 2]) -> Option<f64> {
    // Normalise every loop to CCW; its parity sign (outer `+1`, hole `-1`) keeps
    // the hole's area and first moment subtractive.
    let mut normalised: Vec<(Vec<[f64; 2]>, f64)> = Vec::with_capacity(loops.len());
    for (loop_, sign) in loops {
        if !sign.is_finite() || *sign == 0.0 {
            return None;
        }
        let area = signed_area(loop_);
        let ccw: Vec<[f64; 2]> = if area < 0.0 {
            loop_.iter().rev().copied().collect()
        } else {
            loop_.clone()
        };
        let positive = signed_area(&ccw);
        if !(positive.is_finite() && positive > 0.0) {
            return None;
        }
        normalised.push((ccw, *sign));
    }
    let area: f64 = normalised
        .iter()
        .map(|(loop_, sign)| *sign * signed_area(loop_))
        .sum();
    if !(area.is_finite() && area > 0.0) {
        return None;
    }
    let mut min_t = f64::INFINITY;
    let mut max_t = f64::NEG_INFINITY;
    for (loop_, _) in &normalised {
        for point in loop_ {
            let t = point[0] * direction[0] + point[1] * direction[1];
            min_t = min_t.min(t);
            max_t = max_t.max(t);
        }
    }
    if max_t <= min_t {
        return None;
    }
    let mut low = min_t;
    let mut high = max_t;
    for _ in 0..80 {
        let mid = (low + high) * 0.5;
        if area_above(&normalised, direction, mid) > area * 0.5 {
            low = mid;
        } else {
            high = mid;
        }
    }
    let split = (low + high) * 0.5;
    let mut above = 0.0;
    let mut below = 0.0;
    for (loop_, sign) in &normalised {
        above += sign * first_moment(&clip_loop(loop_, direction, split, true), direction);
        below += sign * first_moment(&clip_loop(loop_, direction, split, false), direction);
    }
    let z = above - below;
    (z.is_finite() && z > 0.0).then_some(z)
}
