//! HATCH boundary classification, stitching glue, plane resolution and loop
//! construction (ADR 0018 decision D).
//!
//! Split out of `hatch.rs` to keep every file under the 1000-line gate. The
//! command (`create_hatch`) lives in the parent module; this module owns the
//! boundary half: which kinds are accepted, how `LINE`/`ARC` edges are stitched
//! into closed loops ([`super::hatch_stitch`]), how one shared plane/normal is
//! resolved, and how each accepted loop is written as a closed bulged polyline in
//! the hatch plane's 2D frame.

#![allow(unused_imports, unused_macros)]
use super::*;

use super::hatch_stitch::{
    stitch_edges, StitchEdge, StitchedLoop, DEGENERATE_SWEEP, STITCH_TOLERANCE,
};

mod ellipse_segments;
mod non_finite_refusal;
pub(crate) use ellipse_segments::{
    boundary_shapes, degenerate_edge_refusal, plane_tolerance, stitch_boundary, BoundaryShape,
    StitchedBoundary, ELLIPSE_SEGMENTS,
};
pub(crate) use non_finite_refusal::{
    add, boundary_loop, boundary_loops, boundary_loops_and_sources, coplanar_refusal, cross, dot,
    length, newell_normal, non_finite_refusal, plane_projection, resolve_plane, scale,
    segment_bulge, stitched_loop, sub, unit,
};
