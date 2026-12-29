//! `SWEEP` selection planning, curved-chain sampling, guide curves and the
//! station/ring chain the exact B-rep builder consumes.
//!
//! Split out of `app_sweep.rs` to keep both files inside the code-size gate.
//!
//! The selection is classified into one closed profile plus one or two open
//! chains: the first open chain is the path and the second is the optional guide.
//! The profile may instead be one planar B-rep face sub-element
//! (`brep:face:<shell>/<face>`): its single straight boundary loop becomes the
//! section ring. A curved, non-planar or compound (multi-loop) face is refused by
//! name.
//! An ARC/SPLINE/open bulged LWPOLYLINE is sampled into short straight segments.
//! The guide carries exactly one point per **profile vertex**; it must lie in the
//! profile plane. At every station each profile vertex is linearly morphed toward
//! its corresponding guide vertex, so the end section is the guide ring and the
//! intermediate sections interpolate. This is a per-vertex guide approximation
//! (not a solved surface constraint) and the command labels it
//! `sweep.guide_mapped`.
//!
//! Construction geometry (`render_attributes.construction`) is never a profile,
//! but a construction LINE or open chain is a legal path/guide candidate: only
//! the profile role skips construction rows. When an explicit closed profile and
//! an open chain are selected together, all-construction LINE rows are ignored
//! instead of competing with the chain for the path role; any ordinary LINE row
//! mixed with an open chain remains `sweep.ambiguous`.

#![allow(unused_imports, unused_macros)]
use super::*;
use crate::app_extrude::geometry_name;
use crate::app_follow_me::{
    add, close_line_ring, cross, dot, length, mul, normalize, open_line_chain, plane_basis,
    profile_plane, sample_circle, sub, SweepInput,
};
use crate::draw_tool::{
    SWEEP_TWIST_LAW_EASED, SWEEP_TWIST_LAW_LINEAR, SWEEP_TWIST_LAW_PER_SEGMENT,
};
use cad_geometry::{arbitrary_axis, bulge_arc_geometry, NurbsCurve, TessellationParams};
include!("invalid_reframe.rs");
include!("sample_curved.rs");
