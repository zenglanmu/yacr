#![allow(unused_imports, unused_macros)]
use std::collections::HashMap;

use cad_domain::*;

use super::math::{add, dot3, is_finite_point, length3, scale3, sub};

mod bulge_arc_bounds;
mod index_local_bounds;
mod pick_bounds_cache;
pub(crate) use bulge_arc_bounds::{
    bulge_arc_bounds, max_point, min_point, ray_intersects_expanded_bounds,
};
pub(crate) use index_local_bounds::{
    expand_box, include_bound_box, index_local_bounds, polyline_plane_normal,
};
#[cfg(not(test))]
pub(crate) use pick_bounds_cache::bounds_culling_enabled;
#[cfg(test)]
pub(crate) use pick_bounds_cache::bounds_culling_enabled;
pub use pick_bounds_cache::pick_world_bounds;

/// Conservative AABB of a local box mapped through an affine transform (the
/// eight transformed corners). Used by point-cloud bounds and picking.
pub(crate) fn transformed_box_corners(
    transform: &Transform3,
    min: Point3,
    max: Point3,
) -> Option<(Point3, Point3)> {
    let mut bounds: Option<(Point3, Point3)> = None;
    for index in 0..8 {
        let corner = Point3 {
            x: if index & 1 == 0 { min.x } else { max.x },
            y: if index & 2 == 0 { min.y } else { max.y },
            z: if index & 4 == 0 { min.z } else { max.z },
        };
        if !include_bound_point(&mut bounds, transform.apply_point(corner)) {
            return None;
        }
    }
    bounds
}
pub(crate) use pick_bounds_cache::{
    cached_local_pick_bounds, conservative_world_bounds, include_bound_point, local_pick_bounds,
    PickBoundsCache,
};
