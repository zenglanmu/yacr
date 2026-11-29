//! tessellate module.

#![allow(unused_imports, unused_macros)]
use super::*;

mod tessellate_bspline;
mod tessellate_geometry;
pub use tessellate_bspline::{arbitrary_axis, tessellate_bspline, tessellate_spline};
pub(crate) use tessellate_geometry::{append_bulge_arc, ends_at, polyline_with_bulges};
pub use tessellate_geometry::{
    arc_segments_for_tolerance, is_xy_parallel, polyline_plane_normal, tessellate_geometry,
};
