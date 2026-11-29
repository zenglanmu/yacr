//! HATCH boundary tessellation, pattern/gradient translation and source edges.

#![allow(unused_imports, unused_macros)]
use super::*;

mod hatch_eps;
mod pattern_row_source;
pub(crate) use hatch_eps::{
    append_boundary_edge, append_polyline_edge, append_spline_edge, arc_steps,
    boundary_arc_parameter, boundary_arc_sweep, dedup_loop, distance, extent, hatch_pattern_type,
    hatch_style, hatch_tolerance, push_bulge_segment, push_hatch_point, sample_boundary_path,
    BoundaryJoinReport, HATCH_EPS, MAX_JOIN_GAP_FRACTION,
};
pub(crate) use pattern_row_source::{
    import_gradient, import_pattern, import_source_edges, pattern_row_source,
    unevaluated_pattern_row, PatternRowSource,
};
