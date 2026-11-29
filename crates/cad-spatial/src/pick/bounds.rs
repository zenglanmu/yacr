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
pub(crate) use pick_bounds_cache::{
    cached_local_pick_bounds, conservative_world_bounds, include_bound_point, local_pick_bounds,
    PickBoundsCache,
};
