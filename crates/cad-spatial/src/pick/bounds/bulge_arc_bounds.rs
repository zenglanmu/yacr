#![allow(unused_imports, unused_macros)]
use super::*;

/// A conservative local box for one bulge arc `a -> b`.
///
/// The arc lies on a circle of radius `radius_abs` about a 3D centre (matching
/// the tessellator's construction in `plane_normal`), so the ball about that
/// centre contains the whole arc. This is correct even when the chord is not in
/// the plane (a non-planar 3D polyline), where the arc can leave the chord box
/// by far more than the sagitta.
pub(crate) fn bulge_arc_bounds(
    a: Point3,
    b: Point3,
    bulge: f64,
    plane_normal: Point3,
) -> Option<(Point3, Point3)> {
    if !is_finite_point(a) || !is_finite_point(b) || !bulge.is_finite() {
        return None;
    }
    let chord = sub(b, a);
    let chord_len = length3(chord);
    if chord_len < 1e-12 {
        return Some((a, a));
    }
    let theta = 4.0 * bulge.atan();
    let half = theta * 0.5;
    let half_chord = chord_len * 0.5;
    let sagitta = bulge * half_chord;
    if sagitta.abs() < 1e-12 {
        return Some((min_point(a, b), max_point(a, b)));
    }
    let radius_abs = (half_chord * half_chord + sagitta * sagitta) / (2.0 * sagitta.abs());
    if !radius_abs.is_finite() {
        return None;
    }
    let (ax, ay, _) = cad_geometry::arbitrary_axis(plane_normal);
    let d2 = [dot3(chord, ax), dot3(chord, ay)];
    let chord2_len = (d2[0] * d2[0] + d2[1] * d2[1]).sqrt();
    if chord2_len < 1e-12 {
        return Some((min_point(a, b), max_point(a, b)));
    }
    let dir2 = [d2[0] / chord2_len, d2[1] / chord2_len];
    let left2 = [-dir2[1], dir2[0]];
    let u2 = if sagitta >= 0.0 {
        left2
    } else {
        [-left2[0], -left2[1]]
    };
    let mid2 = [d2[0] * 0.5, d2[1] * 0.5];
    // Same construction as `cad_geometry`'s tessellator: `+u2 * r * cos(theta/2)`.
    let center2 = [
        mid2[0] + u2[0] * radius_abs * half.cos(),
        mid2[1] + u2[1] * radius_abs * half.cos(),
    ];
    let center3 = add(a, add(scale3(ax, center2[0]), scale3(ay, center2[1])));
    if !is_finite_point(center3) {
        return None;
    }
    let (center_min, center_max) = expand_box(center3, center3, radius_abs);
    Some((
        min_point(min_point(a, b), center_min),
        max_point(max_point(a, b), center_max),
    ))
}
pub(crate) fn min_point(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x.min(b.x),
        y: a.y.min(b.y),
        z: a.z.min(b.z),
    }
}
pub(crate) fn max_point(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x.max(b.x),
        y: a.y.max(b.y),
        z: a.z.max(b.z),
    }
}
/// Slab test against an AABB expanded by the precise pick tolerance. Invalid
/// arithmetic returns `true` (exhaustive fallback), never a false miss.
pub(crate) fn ray_intersects_expanded_bounds(
    ray: &Ray3,
    min: Point3,
    max: Point3,
    tolerance: f64,
) -> bool {
    let mut near: f64 = 0.0;
    let mut far = f64::INFINITY;
    for (origin, direction, low, high) in [
        (
            ray.origin.x,
            ray.direction.x,
            min.x - tolerance,
            max.x + tolerance,
        ),
        (
            ray.origin.y,
            ray.direction.y,
            min.y - tolerance,
            max.y + tolerance,
        ),
        (
            ray.origin.z,
            ray.direction.z,
            min.z - tolerance,
            max.z + tolerance,
        ),
    ] {
        if ![origin, direction, low, high].iter().all(|v| v.is_finite()) {
            return true;
        }
        if direction == 0.0 {
            if origin < low || origin > high {
                return false;
            }
        } else {
            let a = (low - origin) / direction;
            let b = (high - origin) / direction;
            if !a.is_finite() || !b.is_finite() {
                return true;
            }
            near = near.max(a.min(b));
            far = far.min(a.max(b));
            if near > far {
                return false;
            }
        }
    }
    far >= 0.0
}
