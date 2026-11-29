#![allow(unused_imports, unused_macros)]
use std::cmp::Ordering;

use cad_domain::*;

use crate::ConicSegment;

use super::clip_reason;
use super::polygon::PaperClip;
use super::selection::ClipRefusal;
use super::view::finite_point;

mod clip_vertices_to_window;
mod same;
mod tau;
pub(crate) use clip_vertices_to_window::{
    clip_vertices_to_edge, clip_vertices_to_window, intersect_clip_vertices_line,
};
pub(crate) use same::{clip_clip_vertices, intersect_clip_vertices, lerp_channel, ClippedMesh};
pub use same::{clip_mesh_to_polygon, clip_mesh_to_rect};
pub(crate) use tau::{
    arc_domain, axis_intervals, clip_points_half_plane, clip_segment, cosine_interval_set,
    dedupe_points, intersect_axis, intersect_intervals, normalize_intervals, shift_intervals,
    total_length, ClipVertex, Intervals, ANGLE_EPS, TAU,
};
pub use tau::{clip_conic_to_rect, clip_polygon_to_rect, clip_polyline_to_rect};
