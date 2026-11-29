//! Candidate generation for each semantic geometry kind.

#![allow(unused_imports, unused_macros)]
use cad_domain::*;
use cad_geometry::{
    add, arbitrary_axis, distance, dot, is_xy_parallel, length, normalize, scale, sub,
    tessellate_spline, TessellationParams,
};

use super::{Raw, SnapKind, EPS, FRAC_PI_2, TAU};

// ---- candidate generation -------------------------------------------------

mod ellipse_candidates;
mod generate_2;
pub(crate) use ellipse_candidates::{
    bulge_arc_params, ellipse_candidates, ellipse_minor_dir, nearest_ellipse_param,
    normalize_sweep, polyline_plane_normal, sample_midpoint, spline_candidates, BulgeArc,
};
pub(crate) use generate_2::{
    arc_candidates, circle_candidates, foot_on_segment, generate, generate_body_edges,
    line_candidates, midpoint, midpoint_key, nearest_on_circle, polyline_candidates, push_point,
    vertex_key,
};
