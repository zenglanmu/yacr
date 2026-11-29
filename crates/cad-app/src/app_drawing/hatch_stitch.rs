//! LINE/ARC boundary stitching for HATCH (ADR 0018 decision D, extension).
//!
//! The HATCH selection snapshot may contain `LINE` and `ARC` entities. One such
//! entity is **not** a loop, so the command chains the selected edges into closed
//! loops here and hands each loop to the rest of the module as a closed bulged
//! polyline: every `ARC` edge becomes one **exact** bulge segment
//! (`bulge = tan(sweep / 4)`, the same convention the circle loop uses) and every
//! `LINE` edge a bulge-0 segment. Arcs are never sampled — the ellipse path is the
//! only sampled boundary in this command.
//!
//! The algorithm is deliberately small and predictable:
//!
//! 1. **Node clustering.** Each edge endpoint is assigned to a node: the first
//!    endpoint within [`STITCH_TOLERANCE`] becomes that node's position and later
//!    endpoints are moved onto it. The tolerance is **absolute** (world units)
//!    because the selection comes from model space in world coordinates and this
//!    layer has no drawing scale, no unit context and no view scale to derive a
//!    relative epsilon from; inventing one would silently accept larger gaps in
//!    large drawings. `1e-6` world units is the DXF/`WCS` chaining magnitude: a
//!    genuine endpoint match is exact (or differs by double-rounding noise, many
//!    orders below it), while a visible gap is refused. When a gap exceeds the
//!    tolerance the nodes stay distinct, the chain ends there and the loop set is
//!    refused as open — nothing is ever bridged by extrapolation.
//! 2. **Branch check.** A node where more than two edge ends meet has no unique
//!    pairing, so the whole command refuses it (`hatch.boundary_branch`, naming
//!    the node and how many edges meet there). A pairing is never guessed.
//! 3. **Chain walk.** From an unused edge, walk out of each node through its only
//!    other unused edge. A walk that returns to the node it started at is one
//!    closed loop; a walk that dead-ends is an open chain. Edges are **undirected
//!    for matching but directed for geometry**: an edge may be consumed in either
//!    direction (`start→end` or `end→start`), so a selection whose LINEs/ARCs were
//!    drawn in mixed orientations still stitches. The traversal direction decides
//!    the segment's bulge sign (`tan(+sweep/4)` forward, `tan(-sweep/4)` when the
//!    arc is consumed backwards), which is what keeps the arcs exact.
//! 4. **Coverage.** Every selected edge must be consumed by exactly one loop.
//!    Leftover edges are an open chain and are refused by name
//!    (`hatch.boundary_open`) together with the number of unconsumed edges.
//!
//! Degenerate input (a zero-length `LINE`, a zero-sweep `ARC`) is refused **by
//! name before stitching** by the classifier in the parent module
//! (`hatch.boundary_degenerate`); the stitcher itself only sees edges with a real
//! extent.
//!
//! # Planar face walk (`HATCHPOINT`, v1)
//!
//! HATCH's pre-selection path only needs closed chains; the HATCHPOINT picker has
//! to find the **smallest region that contains a point**, so it also needs the
//! planar subdivision the `LINE`/`ARC` edges form. [`walk_faces`] builds that
//! subdivision exactly:
//!
//! * every visible, in-plane `LINE`/`ARC` is one undirected edge with two
//!   half-edges; endpoints cluster at the same absolute [`STITCH_TOLERANCE`];
//! * dangling chains (a node of degree 1) bound no face and are pruned, so an
//!   unrelated spur — attached or not — never changes the result;
//! * at each node the incident half-edges are sorted by their outgoing **tangent**
//!   angle (`atan2` in the seed plane). A `LINE` tangent is its unit direction; an
//!   `ARC` tangent is perpendicular to the radius in the sweep direction, so both
//!   sweeps and any normal direction are exact and never sampled;
//! * a face is walked by the classic "keep the region on the left" rule: from the
//!   incoming half-edge, take the outgoing half-edge that is the **clockwise
//!   neighbour of its reverse** (the predecessor in the CCW-sorted fan). Walking
//!   every unvisited half-edge enumerates **all** faces, so nested islands are
//!   found, and branch nodes are handled by the fan instead of being refused;
//! * the face that contains the seed is located analytically: a ray from the seed
//!   takes the nearest crossing (line/arc intersection, both exact) and the
//!   half-edge whose left side holds the seed is walked. A ray that hits a vertex
//!   retries another direction. The region's outer boundary is then the
//!   smallest-area positive (counter-clockwise) face whose ring contains the seed —
//!   a region with holes has several boundary cycles, so its outer cycle is
//!   resolved from the enumeration, not guessed;
//! * a face becomes one closed bulged loop: a `LINE` is bulge `0`, an `ARC` is
//!   `tan(sweep / 4)` signed by the traversal direction — exactly the convention
//!   [`stitch_edges`] uses. Nothing is sampled for the topology or the bulge.
//!
//! Declared v1 limits: only `LINE`/`ARC` edges (no `SPLINE` or ellipse-arc edges),
//! only edges on the seed's `+Z` plane at the seed elevation, model space only, no
//! nested block-instance edges, no self-intersecting faces (the
//! `HatchGeometry::new` validator refuses them), and an `ARC` with
//! `|sweep| > 2π` (or a degenerate sweep) is refused as an edge — it is skipped,
//! never sampled or approximated. An edge whose projected endpoints/circle do not
//! agree within the stitching tolerance is likewise skipped; auto-discovery never
//! fails a command because of unrelated or unrepresentable geometry.

#![allow(unused_imports, unused_macros)]
use super::hatch_boundary::plane_projection;

use super::*;

mod dot_2d;
mod prepare_edges;
mod stitch_tolerance;
pub(crate) use dot_2d::{angle_delta, cross_2d, distance_2d, dot_2d, unit_2d};
pub(crate) use prepare_edges::{
    angle_within, degenerate_face_refusal, exact_signed_area, face_loop, face_ring, finite_2d,
    locate_half, next_half_edge, node_index_2d, prepare_edges, prune_dangling, ray_hits,
    remove_spikes, sub_2d,
};
pub(crate) use stitch_tolerance::{
    node_index, stitch_edges, walk_component, walk_faces, EdgeCurve, FaceLoop, PlanarEdge,
    PlanarFaces, PreparedCurve, PreparedEdge, RayHit, StitchEdge, StitchSegment, StitchedLoop,
    ARC_ENDPOINT_TOLERANCE, ARC_RANGE_TOLERANCE, DEGENERATE_SWEEP, RAY_DIRECTIONS,
    RAY_MIN_DISTANCE, STITCH_TOLERANCE,
};
