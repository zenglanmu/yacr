//! Shared corner geometry for the 2D `SKETCHFILLET` and `SKETCHCHAMFER`
//! commands.
//!
//! Both commands select two top-level model-space LINEs. The lines either
//! share an endpoint (the legacy connected corner) or share no endpoint at
//! all. For a shared endpoint the corner is that endpoint and each line is
//! trimmed back along its own ray from the corner. Without a shared endpoint
//! the two infinite 2D lines are intersected: the intersection `P` is the
//! corner, the endpoint of each segment nearer to `P` is the replaced
//! ("near") endpoint and the farther endpoint is the kept ("far") endpoint.
//! The line may therefore be extended or trimmed, but the cut point always
//! has to stay strictly before `far`.
//!
//! The resolved geometry is:
//!
//! * `corner` — `P`;
//! * `dir_a`/`dir_b` — unit ray directions from `P` toward the kept ("far")
//!   endpoint of each line;
//! * `arm_a`/`arm_b` — `|far_a - P|` and `|far_b - P|`, the strict upper bound
//!   for the fillet tangent length / chamfer distances;
//! * `trim_a_start`/`trim_b_start` — whether the replaced ("near") endpoint of
//!   each stored segment is its `start`.
//!
//! The shared-endpoint resolution is the legacy one, unchanged: `P` is the
//! midpoint of the matching endpoints, the shared endpoint is the replaced
//! endpoint and each ray points from `P` to the other endpoint. For a pair
//! without a shared endpoint, the endpoint match tolerance is `1e-9`, a line
//! with length `<= 1e-12` is degenerate, and a tie between the two endpoint
//! distances keeps the stored `start` as the replaced endpoint (after the
//! crossing refusal a tie cannot occur for a non-degenerate segment).
//!
//! Refusals are mapped to command-prefixed stable codes by the callers:
//!
//! * `Degenerate` → `collinear` (a line has no direction or no usable angle);
//! * `Collinear` → `collinear` (the shared rays have no corner angle, or the
//!   supporting lines coincide, including overlapping collinear segments);
//! * `Parallel` → `parallel` (the supporting lines are parallel and distinct,
//!   or the computed intersection is not finite — a near-parallel pair whose
//!   corner cannot be represented);
//! * `Crossing` → `crossing` (the intersection is strictly inside at least one
//!   segment: a full crossing or a T-junction; the corner is ambiguous).

use super::super::{is_finite_point, Point3};

const CORNER_TOL: f64 = 1e-9;
const CORNER_DEGENERATE: f64 = 1e-12;

/// Resolved corner `P` and the two rays that the commands trim or extend.
pub(crate) struct CornerGeometry {
    pub(crate) corner: Point3,
    pub(crate) dir_a: (f64, f64),
    pub(crate) dir_b: (f64, f64),
    pub(crate) theta: f64,
    pub(crate) arm_a: f64,
    pub(crate) arm_b: f64,
    pub(crate) trim_a_start: bool,
    pub(crate) trim_b_start: bool,
}

/// Why two selected LINEs have no usable corner.
pub(crate) enum CornerRefusal {
    /// A segment has (near-)zero length; there is no direction or angle.
    Degenerate,
    /// The supporting lines coincide, or the shared-endpoint rays have no
    /// corner angle (`theta ~= 0` or `theta ~= pi`).
    Collinear,
    /// The supporting lines are parallel and distinct, or their intersection
    /// is not finite (near-parallel / overflow).
    Parallel,
    /// The intersection lies strictly inside at least one segment (a crossing
    /// or a T-junction), so the corner to modify is ambiguous.
    Crossing,
}

/// Find the one shared endpoint of two segments within the corner tolerance.
///
/// Returns `(P, first_start_is_shared, second_start_is_shared)`. The first
/// matching endpoint pair wins; a degenerate pair sharing both endpoints then
/// reaches the collinear refusal. This is the legacy connected-corner lookup,
/// unchanged.
fn shared_corner(
    first: (Point3, Point3),
    second: (Point3, Point3),
) -> Option<(Point3, bool, bool)> {
    let tol2 = CORNER_TOL * CORNER_TOL;
    for (pa, a_is_start) in [(first.0, true), (first.1, false)] {
        for (pb, b_is_start) in [(second.0, true), (second.1, false)] {
            let dx = pa.x - pb.x;
            let dy = pa.y - pb.y;
            let dz = pa.z - pb.z;
            if dx * dx + dy * dy + dz * dz <= tol2 {
                return Some((
                    Point3 {
                        x: (pa.x + pb.x) * 0.5,
                        y: (pa.y + pb.y) * 0.5,
                        z: (pa.z + pb.z) * 0.5,
                    },
                    a_is_start,
                    b_is_start,
                ));
            }
        }
    }
    None
}

fn angle_between(dir_a: (f64, f64), dir_b: (f64, f64)) -> f64 {
    let dot = (dir_a.0 * dir_b.0 + dir_a.1 * dir_b.1).clamp(-1.0, 1.0);
    dot.acos()
}

fn plane_distance(a: Point3, b: Point3) -> f64 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    dx.hypot(dy)
}

fn point_segment_distance(point: Point3, start: Point3, end: Point3) -> f64 {
    let abx = end.x - start.x;
    let aby = end.y - start.y;
    let length_squared = abx * abx + aby * aby;
    if length_squared <= 0.0 {
        return plane_distance(point, start);
    }
    let offset_x = point.x - start.x;
    let offset_y = point.y - start.y;
    let projection = (offset_x * abx + offset_y * aby) / length_squared;
    let t = projection.clamp(0.0, 1.0);
    let closest = Point3 {
        x: start.x + abx * t,
        y: start.y + aby * t,
        z: start.z,
    };
    plane_distance(point, closest)
}

fn strictly_inside_segment(point: Point3, start: Point3, end: Point3) -> bool {
    plane_distance(point, start) > CORNER_TOL
        && plane_distance(point, end) > CORNER_TOL
        && point_segment_distance(point, start, end) < CORNER_TOL
}

/// Pick the near (replaced) and far (kept) endpoints for a corner outside the
/// segment and return `(unit_dir_from_corner, arm_length, replace_start)`.
fn ray_from_corner(
    corner: Point3,
    start: Point3,
    end: Point3,
) -> Result<((f64, f64), f64, bool), CornerRefusal> {
    let start_distance = plane_distance(start, corner);
    let end_distance = plane_distance(end, corner);
    let (far, replace_start) = if start_distance <= end_distance {
        (end, true)
    } else {
        (start, false)
    };
    let dx = far.x - corner.x;
    let dy = far.y - corner.y;
    let arm = dx.hypot(dy);
    if !arm.is_finite() || arm <= CORNER_DEGENERATE {
        return Err(CornerRefusal::Degenerate);
    }
    Ok(((dx / arm, dy / arm), arm, replace_start))
}

/// Resolve the corner of two LINE segments.
///
/// Shared-endpoint pairs use the legacy corner (midpoint of the matching
/// endpoints). Pairs without a shared endpoint use the intersection of the two
/// infinite 2D lines and trim/extend each line from its near endpoint.
pub(crate) fn resolve_corner(
    first: (Point3, Point3),
    second: (Point3, Point3),
) -> Result<CornerGeometry, CornerRefusal> {
    if let Some((corner, a_start_shared, b_start_shared)) = shared_corner(first, second) {
        let far_a = if a_start_shared { first.1 } else { first.0 };
        let far_b = if b_start_shared { second.1 } else { second.0 };
        let a_dx = far_a.x - corner.x;
        let a_dy = far_a.y - corner.y;
        let b_dx = far_b.x - corner.x;
        let b_dy = far_b.y - corner.y;
        let arm_a = a_dx.hypot(a_dy);
        let arm_b = b_dx.hypot(b_dy);
        if !arm_a.is_finite()
            || arm_a <= CORNER_DEGENERATE
            || !arm_b.is_finite()
            || arm_b <= CORNER_DEGENERATE
        {
            return Err(CornerRefusal::Degenerate);
        }
        let dir_a = (a_dx / arm_a, a_dy / arm_a);
        let dir_b = (b_dx / arm_b, b_dy / arm_b);
        let theta = angle_between(dir_a, dir_b);
        if theta <= CORNER_TOL || theta >= std::f64::consts::PI - CORNER_TOL {
            return Err(CornerRefusal::Collinear);
        }
        return Ok(CornerGeometry {
            corner,
            dir_a,
            dir_b,
            theta,
            arm_a,
            arm_b,
            trim_a_start: a_start_shared,
            trim_b_start: b_start_shared,
        });
    }

    let (a_start, a_end) = first;
    let (b_start, b_end) = second;
    let ux = a_end.x - a_start.x;
    let uy = a_end.y - a_start.y;
    let vx = b_end.x - b_start.x;
    let vy = b_end.y - b_start.y;
    let length_u = ux.hypot(uy);
    let length_v = vx.hypot(vy);
    if !length_u.is_finite()
        || length_u <= CORNER_DEGENERATE
        || !length_v.is_finite()
        || length_v <= CORNER_DEGENERATE
    {
        return Err(CornerRefusal::Degenerate);
    }
    let denominator = ux * vy - uy * vx;
    let parallel_limit = CORNER_TOL * length_u * length_v;
    if !denominator.is_finite() || denominator.abs() <= parallel_limit {
        let wx = b_start.x - a_start.x;
        let wy = b_start.y - a_start.y;
        let distance = (ux * wy - uy * wx).abs() / length_u;
        if distance <= CORNER_TOL {
            return Err(CornerRefusal::Collinear);
        }
        return Err(CornerRefusal::Parallel);
    }
    let wx = b_start.x - a_start.x;
    let wy = b_start.y - a_start.y;
    let parameter = (wx * vy - wy * vx) / denominator;
    let corner = Point3 {
        x: a_start.x + ux * parameter,
        y: a_start.y + uy * parameter,
        z: a_start.z,
    };
    if !is_finite_point(corner) {
        return Err(CornerRefusal::Parallel);
    }
    if strictly_inside_segment(corner, a_start, a_end)
        || strictly_inside_segment(corner, b_start, b_end)
    {
        return Err(CornerRefusal::Crossing);
    }
    let (dir_a, arm_a, trim_a_start) = ray_from_corner(corner, a_start, a_end)?;
    let (dir_b, arm_b, trim_b_start) = ray_from_corner(corner, b_start, b_end)?;
    let theta = angle_between(dir_a, dir_b);
    if theta <= CORNER_TOL || theta >= std::f64::consts::PI - CORNER_TOL {
        return Err(CornerRefusal::Collinear);
    }
    Ok(CornerGeometry {
        corner,
        dir_a,
        dir_b,
        theta,
        arm_a,
        arm_b,
        trim_a_start,
        trim_b_start,
    })
}
