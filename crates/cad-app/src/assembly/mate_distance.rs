//! Distance mate placement deltas for the sub-element pairs that are not
//! face/face, axis/axis or edge/edge: a planar face with a spherical centre
//! (either order), two spherical centres, a planar face with a parallel
//! linear reference (a cylindrical/conical face axis or a linear mesh edge,
//! either order), and a linear reference (a cylindrical/conical face axis or
//! a linear mesh edge) with a spherical centre (either order).
//! An axis/axis or edge/edge pair keeps its own shortest-supporting-line
//! formula in `assembly_mate.rs`; an axis/edge pair reuses that same formula
//! here (`axis_edge_distance_delta`), with the second component translating
//! along the common perpendicular.
//!
//! A face/centre pair is a side-aware signed centre-to-plane separation: the
//! second component translates along the plane normal to the requested value
//! on the current side, and `flipped` mirrors the target to the other side. A
//! planar-face/linear-reference pair uses the line anchor's signed distance to
//! the plane when the line is parallel to it (a line not parallel to the plane
//! has no single line-to-plane distance and returns `None`); the second
//! component translates along the plane normal, and `flipped` mirrors the
//! target to the other side. A centre/centre pair is a point-point distance
//! along the current centre line (the second centre moves, no rotation);
//! coincident centres have no direction yet and use `+X` deterministically,
//! matching the sphere-sphere `MATE TANGENT` formula, and there is no other
//! side, so a flipped solve returns `None` (the `MATEFLIP` command refuses the
//! row without writing).
//! A line/centre pair is the perpendicular point-to-line distance: the centre
//! moves along the current radial direction (or the line anchor moves by the
//! opposite shift) so the perpendicular distance is the value; `flipped`
//! targets the other side of the line once. A centre already on the line uses
//! the same deterministic perpendicular as the sphere/axis tangent (`cross(d,
//! X)` unless `d` is nearly parallel to X, then `cross(d, Y)`), and a zero
//! value puts the centre on the line.

use super::assembly_mate::{cross, dot, line_pair_distance_delta, normalized, MateRef};
use cad_domain::{Point3, Transform3};

fn sub(a: Point3, b: Point3) -> Point3 {
    Point3 {
        x: a.x - b.x,
        y: a.y - b.y,
        z: a.z - b.z,
    }
}

/// A deterministic unit direction perpendicular to the unit `reference`:
/// `cross(reference, X)` unless `reference` is nearly parallel to X, then
/// `cross(reference, Y)`. Matches the sphere/axis tangent fallback, so a `+Z`
/// axis yields `+Y`.
fn perpendicular_to(reference: Point3) -> Option<Point3> {
    let helper = if reference.x.abs() < 0.9 {
        Point3 {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    } else {
        Point3 {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }
    };
    normalized(cross(reference, helper))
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
        ) => face_line_distance_delta(pa, pn, aa, direction, 1.0, value, flipped),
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
        ) => face_line_distance_delta(pa, pn, aa, direction, -1.0, value, flipped),
        _ => None,
    }
}

/// The placement delta for a planar-face/linear-edge distance mate (both
/// orders): the edge anchor's signed distance to the plane along the plane
/// normal. An edge parallel to the plane (`|dot(edge_direction, plane_normal)|
/// <= 1e-9`) has that distance; any other edge returns `None`. Only the second
/// component translates (no rotation), and `flipped` mirrors the target to the
/// other side.
pub(crate) fn face_edge_distance_delta(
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
            MateRef::Edge {
                anchor: ea,
                direction,
            },
        ) => face_line_distance_delta(pa, pn, ea, direction, 1.0, value, flipped),
        (
            MateRef::Edge {
                anchor: ea,
                direction,
            },
            MateRef::Face {
                anchor: pa,
                normal: pn,
            },
        ) => face_line_distance_delta(pa, pn, ea, direction, -1.0, value, flipped),
        _ => None,
    }
}

/// A planar face and a parallel linear reference (axis or edge): the signed
/// line-anchor-to-plane distance along the normal. `dir` is `+1` when the face
/// is first (the line component moves) and `-1` when the line is first (the
/// plane component moves).
fn face_line_distance_delta(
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

/// The placement delta for a distance mate between a linear reference (the
/// infinite line through `line_anchor` along `line_direction`) and a spherical
/// centre: the perpendicular point-to-line distance is the value, only
/// translation (no rotation). `center_moves` is `true` when the centre is the
/// second reference (the centre's component moves) and `false` when the line is
/// the second reference (the line component's anchor moves). A centre already
/// on the line uses the deterministic perpendicular from `perpendicular_to`.
/// `flipped` targets `-value` along the current radial direction once (the
/// other side of the line), and a zero value puts the centre on the line.
pub(crate) fn line_center_distance_delta(
    line_anchor: Point3,
    line_direction: Point3,
    center_anchor: Point3,
    value: Option<f64>,
    center_moves: bool,
    flipped: bool,
) -> Option<Transform3> {
    let d = normalized(line_direction)?;
    let value = value.filter(|v| v.is_finite() && *v >= 0.0)?;
    let offset = sub(center_anchor, line_anchor);
    let along = dot(offset, d);
    let perpendicular = Point3 {
        x: offset.x - d.x * along,
        y: offset.y - d.y * along,
        z: offset.z - d.z * along,
    };
    let distance = perpendicular
        .x
        .hypot(perpendicular.y)
        .hypot(perpendicular.z);
    if !distance.is_finite() {
        return None;
    }
    let radial = if distance > 1e-12 {
        Point3 {
            x: perpendicular.x / distance,
            y: perpendicular.y / distance,
            z: perpendicular.z / distance,
        }
    } else {
        perpendicular_to(d)?
    };
    let target = if flipped { -value } else { value };
    let shift = if center_moves {
        target - distance
    } else {
        distance - target
    };
    Some(Transform3::translation(Point3 {
        x: radial.x * shift,
        y: radial.y * shift,
        z: radial.z * shift,
    }))
}

/// The placement delta for a distance mate between a linear reference (axis or
/// edge) and a spherical centre, either order: a `Center` second reference
/// moves the centre, an `Axis`/`Edge` second reference moves the line's
/// component. Every other reference pair returns `None`.
pub(crate) fn line_center_pair_distance_delta(
    first: MateRef,
    second: MateRef,
    value: Option<f64>,
    flipped: bool,
) -> Option<Transform3> {
    match (first, second) {
        (
            MateRef::Center { anchor, .. },
            MateRef::Axis {
                anchor: line_anchor,
                direction,
                ..
            },
        ) => line_center_distance_delta(line_anchor, direction, anchor, value, false, flipped),
        (
            MateRef::Axis {
                anchor: line_anchor,
                direction,
                ..
            },
            MateRef::Center { anchor, .. },
        ) => line_center_distance_delta(line_anchor, direction, anchor, value, true, flipped),
        (
            MateRef::Center { anchor, .. },
            MateRef::Edge {
                anchor: line_anchor,
                direction,
            },
        ) => line_center_distance_delta(line_anchor, direction, anchor, value, false, flipped),
        (
            MateRef::Edge {
                anchor: line_anchor,
                direction,
            },
            MateRef::Center { anchor, .. },
        ) => line_center_distance_delta(line_anchor, direction, anchor, value, true, flipped),
        _ => None,
    }
}

/// The placement delta for a distance mate between a cylindrical/conical face
/// axis and a linear mesh edge, either order: the same shortest
/// supporting-line formula as axis/axis and edge/edge, so the second
/// reference's component translates along the common perpendicular (for
/// parallel lines, along their perpendicular separation) and the line
/// directions stay put. A coincident/collinear pair has no unique separation
/// direction and returns `None`; every other reference pair returns `None`.
pub(crate) fn axis_edge_distance_delta(
    first: MateRef,
    second: MateRef,
    value: Option<f64>,
    flipped: bool,
) -> Option<Transform3> {
    match (first, second) {
        (
            MateRef::Axis {
                anchor: fa,
                direction: fd,
                ..
            },
            MateRef::Edge {
                anchor: sa,
                direction: sd,
            },
        )
        | (
            MateRef::Edge {
                anchor: fa,
                direction: fd,
            },
            MateRef::Axis {
                anchor: sa,
                direction: sd,
                ..
            },
        ) => line_pair_distance_delta(fa, fd, sa, sd, value, flipped),
        _ => None,
    }
}
