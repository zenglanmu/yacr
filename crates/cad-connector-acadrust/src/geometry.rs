//! Entity geometry helpers (OCS, splines, paper viewports, transforms).

#![allow(unused_imports, unused_macros)]
use super::*;

mod clip_boundary;
pub(crate) use clip_boundary::*;

// ---- small helpers ----

mod p3;
mod polyline_normal;
#[cfg(test)]
pub(crate) use p3::world_z;
pub(crate) use p3::{
    add_viewport_reason, ellipse_semantics, is_finite_point, is_negative_world_z, is_world_z,
    normalize_sweep, ocs_to_wcs, p3, paper_viewport, polyline_completeness, polyline_ocs_bulges,
    polyline_ocs_points, polyline_uniform_width, quad_mesh, spline_semantics, text_ocs_placement,
    viewport_is_off, viewport_property_overrides, viewport_reason, viewport_shade_plot_unsupported,
    ViewportPropertyOverrideKind,
};
pub(crate) use polyline_normal::{
    block_placement, dimension_transform, insert_array_transform, ocs_to_wcs_transform,
    placement_transform, polyline_normal, referenced_blocks, solid_mesh_semantics,
};
