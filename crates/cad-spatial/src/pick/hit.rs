#![allow(unused_imports, unused_macros)]
use cad_domain::*;
use cad_geometry::{tessellate_geometry, TessellationParams};

use crate::PickHit;

use super::bounds::{
    bounds_culling_enabled, cached_local_pick_bounds, conservative_world_bounds,
    ray_intersects_expanded_bounds, PickBoundsCache,
};
use super::math::{add, scale3};
use super::ray::{ray_segment_closest, ray_triangle, validate_ray};
use super::types::{
    GeometryHit, PickItem, PickOptions, PickOutcome, PickReport, SkippedGeometry,
    MAX_PICK_SEGMENTS, REASON_FACE_SOURCES_ABSENT, REASON_FACE_SOURCE_MISSING,
    REASON_FACE_SOURCE_OUT_OF_RANGE,
};

mod family_line;
mod hit_validated;
mod pick_closest;
#[cfg(test)]
pub(crate) use family_line::geometry_family_name;
pub use family_line::hit_geometry;
pub(crate) use family_line::{
    geometry_family, pick_profile_enabled, PickProfile, FAMILY_ARC, FAMILY_BODY, FAMILY_CIRCLE,
    FAMILY_COMPOUND, FAMILY_ELLIPSE, FAMILY_IMAGE, FAMILY_INSERT, FAMILY_LINE, FAMILY_MASK,
    FAMILY_MESH, FAMILY_OPAQUE, FAMILY_POINT, FAMILY_POINTCLOUD, FAMILY_POLYLINE, FAMILY_SHAPE,
    FAMILY_SPLINE, FAMILY_TEXT, PICK_FAMILIES,
};
pub(crate) use hit_validated::hit_validated;
pub(crate) use pick_closest::{
    hit, mesh_has_edge_key, mesh_hit, mesh_sub_element, nearest_triangle_edge,
    point_segment_distance, polyline_hit, segment_hit, stored_edge_sub_element,
    tessellation_precision, transform_polyline,
};
pub use pick_closest::{pick_closest, pick_closest_borrowed};
