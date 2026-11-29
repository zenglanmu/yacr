#![allow(unused_imports, unused_macros)]
use super::*;

/// Even-odd point-in-polygon test on a closed 2D ring (no repeated last vertex).
///
/// This answers "is this loop nested inside that one" for the hatch's parity rule;
/// a point exactly on an edge is ambiguous by construction, which is why the
/// creation path rejects touching loops and the import path keeps the source's
/// own loop rows instead of re-deriving them.
pub(crate) fn ring_contains_point(ring: &[[f64; 2]], point: [f64; 2]) -> bool {
    let mut inside = false;
    let mut previous = ring.len().wrapping_sub(1);
    for current in 0..ring.len() {
        let a = ring[current];
        let b = ring[previous];
        if (a[1] > point[1]) != (b[1] > point[1]) {
            let t = (point[1] - a[1]) / (b[1] - a[1]);
            if point[0] < a[0] + t * (b[0] - a[0]) {
                inside = !inside;
            }
        }
        previous = current;
    }
    inside
}
/// Project world points into a ring plane's own 2D frame.
pub(crate) fn flatten_to_plane(points: &[Point3], plane: WorkPlane) -> Vec<[f64; 2]> {
    points
        .iter()
        .map(|point| {
            let delta = camera::sub(*point, plane.origin);
            [camera::dot3(delta, plane.u), camera::dot3(delta, plane.v)]
        })
        .collect()
}
/// The diagonal of the control net's axis-aligned box (a size for the sampling
/// floor; `0.0` when every control point coincides).
pub(crate) fn control_net_span(points: &[Point3]) -> f64 {
    let Some(first) = points.first() else {
        return 0.0;
    };
    let mut min = *first;
    let mut max = *first;
    for point in points {
        min = min_point(min, *point);
        max = max_point(max, *point);
    }
    camera::length3(camera::sub(max, min))
}
pub(crate) fn spline_refusal(entity: &cad_db::DbEntity, error: AreaError) -> CadError {
    let id = entity.id.0;
    match error {
        AreaError::Degenerate => CadError::InvalidInput(format!(
            "massprop.degenerate: entity {id}'s sampled spline ring has zero area"
        )),
        AreaError::TooFewPoints(count) => CadError::InvalidInput(format!(
            "massprop.degenerate: entity {id}'s sampled spline ring has {count} distinct vertices"
        )),
        AreaError::UndeterminedPlane => CadError::InvalidInput(format!(
            "massprop.degenerate: entity {id}'s sampled spline ring does not determine a plane"
        )),
        AreaError::NonPlanar => CadError::InvalidInput(format!(
            "massprop.non_planar: entity {id}'s spline is not planar within the computation \
             tolerance"
        )),
        AreaError::SelfIntersecting => CadError::InvalidInput(format!(
            "massprop.self_intersecting: entity {id}'s spline crosses itself; area is undefined"
        )),
        AreaError::BulgesMismatch { points, bulges } => CadError::InvalidInput(format!(
            "massprop.degenerate: entity {id}'s sampled ring is inconsistent ({points} vertices, \
             {bulges} bulges)"
        )),
    }
}
pub(crate) fn hatch_refusal(entity: &cad_db::DbEntity, error: AreaError) -> CadError {
    let id = entity.id.0;
    match error {
        AreaError::Degenerate => CadError::InvalidInput(format!(
            "massprop.hatch_degenerate: entity {id} has a boundary loop with zero area"
        )),
        AreaError::TooFewPoints(count) => CadError::InvalidInput(format!(
            "massprop.hatch_degenerate: entity {id} has a boundary loop with {count} distinct \
             vertices"
        )),
        AreaError::UndeterminedPlane => CadError::InvalidInput(format!(
            "massprop.hatch_degenerate: entity {id} has a boundary loop that does not determine a \
             plane"
        )),
        AreaError::NonPlanar => CadError::InvalidInput(format!(
            "massprop.hatch_non_planar: entity {id} has a boundary loop that leaves the hatch plane"
        )),
        AreaError::SelfIntersecting => CadError::InvalidInput(format!(
            "massprop.hatch_self_intersecting: entity {id} has a self-intersecting boundary loop; \
             area is undefined"
        )),
        AreaError::BulgesMismatch { points, bulges } => CadError::InvalidInput(format!(
            "massprop.hatch_degenerate: entity {id} has a corrupt boundary loop ({points} vertices, \
             {bulges} bulges)"
        )),
    }
}
