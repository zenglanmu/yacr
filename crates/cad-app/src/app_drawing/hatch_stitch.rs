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
//!    tolerance the nodes stay distinct and the chain ends there; with the
//!    default `HPGAPTOL 0` the loop set is refused as open — nothing is ever
//!    bridged by extrapolation. A positive `HPGAPTOL` opts into the explicit
//!    straight-segment bridge rule below.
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
//! # Gap tolerance (`HPGAPTOL`)
//!
//! When the session `HPGAPTOL` is positive, the stitcher first pairs **free
//! endpoints** (nodes of degree one) whose distance is at most `HPGAPTOL`:
//! candidates are taken greedily from the smallest gap up (ties by ascending
//! node-index pair), each free endpoint is used at most once, and every accepted
//! pair becomes a straight **bridge** segment (bulge `0`) between the two
//! endpoints — no source edge is moved, extended or trimmed. A bridge has no
//! source entity, so it never enters the recorded boundary association and is
//! not counted as a selected edge. Bridging is per gap, so a chain with one gap
//! closes into one loop and several chains may join into one loop; a free
//! endpoint left without a partner within `HPGAPTOL` keeps its chain open and the
//! command refuses `hatch.boundary_open` (with the open chain count), exactly as
//! before. `HPGAPTOL = 0` (the default) performs no matching, so the pre-gap
//! behaviour and messages are unchanged. A tolerance large enough to pair
//! endpoints the user did not intend follows the same nearest-gap rule; if the
//! resulting loop is self-intersecting, degenerate or cannot be filled,
//! `HatchGeometry::new` refuses the whole command by name with zero writes
//! (never repaired). The same rule (`gap_bridge`) drives the face walk below.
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
//! * when `HPGAPTOL > 0`, free endpoints (degree one) within the tolerance are
//!   bridged by straight segments **before** the dangling-chain pruning, so a
//!   nearly closed loop (or two open chains) becomes a face; the bridge rule is
//!   the selection stitcher's (greedy nearest gap, one bridge per endpoint,
//!   no source entity, bulge 0);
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
mod gap_bridge;
mod prepare_edges;
mod stitch_tolerance;
pub(crate) use dot_2d::{angle_delta, cross_2d, distance_2d, dot_2d, unit_2d};
pub(crate) use gap_bridge::{bridge_free_endpoints, GapBridge};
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
