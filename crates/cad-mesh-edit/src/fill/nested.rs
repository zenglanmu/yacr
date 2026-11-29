//! Coplanar nested boundary-loop (annulus) filling for P-MESH-3.
//!
//! A boundary loop nested inside another coplanar loop is not an independent
//! cap: filling both would cover the hole between them. This module groups the
//! loops by containment depth, bridges each direct child into the outer polygon
//! with a keyhole cut, and ear-clips the resulting annulus.

#![allow(unused_imports, unused_macros)]
use cad_domain::Point3;

use super::{basis, cross2, diagonal, dot, point_in_triangle, self_intersects, signed_area};
use crate::topology::newell_normal;

mod bridge_visible;
mod loop_shape;
pub(crate) use bridge_visible::{
    bridge_visible, ear_clip_merged, point_in_polygon, point_on_segment, proper_cross, same_point,
};
pub(crate) use loop_shape::{
    deviates_from_plane, fill_group, merge_hole, GroupFill, LoopShape, Nesting, ProjectedVertex,
};
