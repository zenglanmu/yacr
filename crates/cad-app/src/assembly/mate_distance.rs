//! Distance mate placement deltas for the sub-element pairs that are not
//! face/face, axis/axis or edge/edge: a planar face with a spherical centre
//! (either order), two spherical centres, and a planar face with a parallel
//! axis (either order).
//!
//! A face/centre pair is a side-aware signed centre-to-plane separation: the
//! second component translates along the plane normal to the requested value
//! on the current side, and `flipped` mirrors the target to the other side. A
//! planar-face/axis pair uses the axis anchor's signed distance to the plane
//! when the axis is parallel to it (an axis not parallel to the plane has no
//! single axis-to-plane distance and returns `None`); the second component
//! translates along the plane normal, and `flipped` mirrors the target to the
//! other side. A centre/centre pair is a point-point distance along the current
//! centre line (the second centre moves, no rotation); coincident centres have
//! no direction yet and use `+X` deterministically, matching the sphere-sphere
//! `MATE TANGENT` formula, and there is no other side, so a flipped solve
//! returns `None` (the `MATEFLIP` command refuses the row without writing).

use super::assembly_mate::{dot, normalized, MateRef};
use cad_domain::{Point3, Transform3};

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

/// The placement delta for a planar-face/spherical-centre distance mate (both
/// orders) or a spherical-centre/spherical-centre distance mate; `None` for
/// every other reference pair or an invalid value. Only the second component
/// translates (no rotation), along the plane normal or the centre line.
pub(crate) fn face_or_center_distance_delta(
    first: MateRef,
    second: MateRef,
    value: Option<f64>,
    flipped: bool,
) -> Option<Transform3> {
    match (first, second) {
        (
            MateRef::Face {
                anchor: pa,
                normal: pn,
            },
            MateRef::Center { anchor: ca, .. },
        ) => face_center_distance_delta(pa, pn, ca, 1.0, value, flipped),
        (
            MateRef::Center { anchor: ca, .. },
            MateRef::Face {
                anchor: pa,
                normal: pn,
            },
        ) => face_center_distance_delta(pa, pn, ca, -1.0, value, flipped),
        (
            MateRef::Center {
                anchor: first_anchor,
                ..
            },
            MateRef::Center {
                anchor: second_anchor,
                ..
            },
        ) => center_pair_distance_delta(first_anchor, second_anchor, value, flipped),
        _ => None,
    }
}

/// A planar face and a spherical centre: the signed centre-to-plane distance
/// along the normal. `dir` is `+1` when the face is first (the sphere moves)
/// and `-1` when the centre is first (the plane moves).
fn face_center_distance_delta(
    pa: Point3,
    pn: Point3,
    ca: Point3,
    dir: f64,
    value: Option<f64>,
    flipped: bool,
) -> Option<Transform3> {
    let n = normalized(pn)?;
    let v = value.filter(|v| v.is_finite() && *v >= 0.0)?;
    let s = dot(sub(ca, pa), n);
    let side = if s < -1e-12 { -1.0 } else { 1.0 };
    let target = if flipped { -side * v } else { side * v };
    let k = dir * (target - s);
    Some(Transform3::translation(Point3 {
        x: n.x * k,
        y: n.y * k,
        z: n.z * k,
    }))
}

/// The placement delta for a planar-face/axis distance mate (both orders): the
/// axis anchor's signed distance to the plane along the plane normal. An axis
/// parallel to the plane (`|dot(axis_direction, plane_normal)| <= 1e-9`) has
/// that distance; any other axis returns `None`. Only the second component
/// translates (no rotation), and `flipped` mirrors the target to the other
/// side.
pub(crate) fn face_axis_distance_delta(
    first: MateRef,
    second: MateRef,
    value: Option<f64>,
    flipped: bool,
) -> Option<Transform3> {
    match (first, second) {
        (
            MateRef::Face {
                anchor: pa,
                normal: pn,
            },
            MateRef::Axis {
                anchor: aa,
                direction,
                ..
            },
        ) => face_axis_delta(pa, pn, aa, direction, 1.0, value, flipped),
        (
            MateRef::Axis {
                anchor: aa,
                direction,
                ..
            },
            MateRef::Face {
                anchor: pa,
                normal: pn,
            },
        ) => face_axis_delta(pa, pn, aa, direction, -1.0, value, flipped),
        _ => None,
    }
}

/// A planar face and a parallel axis: the signed axis-anchor-to-plane distance
/// along the normal. `dir` is `+1` when the face is first (the axis component
/// moves) and `-1` when the axis is first (the plane component moves).
fn face_axis_delta(
    pa: Point3,
    pn: Point3,
    aa: Point3,
    direction: Point3,
    dir: f64,
    value: Option<f64>,
    flipped: bool,
) -> Option<Transform3> {
    let n = normalized(pn)?;
    let d = normalized(direction)?;
    if dot(d, n).abs() > 1e-9 {
        return None;
    }
    let v = value.filter(|v| v.is_finite() && *v >= 0.0)?;
    let s = dot(sub(aa, pa), n);
    let side = if s < -1e-12 { -1.0 } else { 1.0 };
    let target = if flipped { -side * v } else { side * v };
    let k = dir * (target - s);
    Some(Transform3::translation(Point3 {
        x: n.x * k,
        y: n.y * k,
        z: n.z * k,
    }))
}

/// Two spherical centres: translate the second centre along the line from the
/// first so the centre distance becomes `value`. `flipped` has no second side
/// and returns `None`.
fn center_pair_distance_delta(
    first_anchor: Point3,
    second_anchor: Point3,
    value: Option<f64>,
    flipped: bool,
) -> Option<Transform3> {
    if flipped {
        return None;
    }
    let value = value.filter(|v| v.is_finite() && *v >= 0.0)?;
    let separation = sub(second_anchor, first_anchor);
    let distance = separation.x.hypot(separation.y).hypot(separation.z);
    if !distance.is_finite() {
        return None;
    }
    // Coincident centres have no direction yet. Use +X deterministically so
    // the first separation is solvable; every later solve keeps the direction
    // the moved centre now has, so the distance is a fixed point.
    let direction = if distance <= 1e-12 {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        Point3 {
            x: separation.x / distance,
            y: separation.y / distance,
            z: separation.z / distance,
        }
    };
    let shift = value - distance;
    Some(Transform3::translation(Point3 {
        x: direction.x * shift,
        y: direction.y * shift,
        z: direction.z * shift,
    }))
}
