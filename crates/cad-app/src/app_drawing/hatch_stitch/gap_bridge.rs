//! `HPGAPTOL` gap bridging: greedy nearest-endpoint matching for open chains.
//!
//! Both creation paths (`stitch_edges` for the pre-selection `LINE`/`ARC` chain
//! and `walk_faces` for internal-point discovery) share this one rule:
//!
//! * Only **free endpoints** take part: nodes of degree exactly one in the
//!   endpoint-clustered graph (a node of degree two is an interior join; a
//!   branch node of degree three or more was already refused by the selection
//!   stitcher or is handled by the face walk fan). Endpoints already within
//!   the absolute [`STITCH_TOLERANCE`] are the same node and need no bridge.
//! * Every unordered pair of free nodes whose distance is
//!   `<= gap_tolerance` is a candidate.
//! * Candidates are processed greedily from the **smallest gap** up (ties by
//!   the lower node index pair, ascending). A pair is accepted when both
//!   endpoints are still free; both become used and no later pair may reuse
//!   them. This is a deterministic maximal matching, not a global optimum: a
//!   long gap can lose its endpoint to a shorter gap that was processed first.
//! * A gap is closed by a **straight segment between the two free endpoints**
//!   (bulge 0); neither source edge is moved, extended, trimmed or modified.
//!   The bridged segment is part of the derived hatch loop only and never
//!   becomes a drawing entity or an association source.
//! * `gap_tolerance <= 0.0` (the default `HPGAPTOL 0`) matches nothing, so the
//!   pre-`HPGAPTOL` behaviour is bit-for-bit unchanged.
//! * A tolerance larger than the drawing can pair endpoints the user did not
//!   intend: the nearest pairs win, and any resulting self-intersecting,
//!   degenerate or unfillable loop is refused by the creation validator
//!   (`HatchGeometry::new`) with zero writes instead of being repaired.
//!
//! The node indices are the caller's clustered endpoint nodes, so the same
//! helper drives the world-space 3D stitcher and the projected 2D face walk
//! through the supplied `distance` closure.

#![allow(unused_imports, unused_macros)]
use super::*;

/// One accepted bridge between two free endpoint nodes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct GapBridge {
    /// The lower node index (candidate order never depends on endpoint order).
    pub(crate) from: usize,
    /// The higher node index.
    pub(crate) to: usize,
}

/// Pair free endpoints (degree-one nodes) into bridges under `gap_tolerance`.
///
/// Returns the accepted bridges in acceptance order (ascending gap, then node
/// indices). An empty result means no free endpoint pair was within the
/// tolerance — including every call with `gap_tolerance <= 0.0`.
pub(crate) fn bridge_free_endpoints<P: Copy>(
    nodes: &[P],
    ends: &[(usize, usize)],
    gap_tolerance: f64,
    distance: impl Fn(P, P) -> f64,
) -> Vec<GapBridge> {
    if !gap_tolerance.is_finite() || gap_tolerance <= 0.0 {
        return Vec::new();
    }
    let mut degree = vec![0usize; nodes.len()];
    for (start, end) in ends {
        degree[*start] += 1;
        degree[*end] += 1;
    }
    let free: Vec<usize> = (0..nodes.len()).filter(|node| degree[*node] == 1).collect();
    let mut candidates: Vec<(f64, usize, usize)> = Vec::new();
    for (index, from) in free.iter().copied().enumerate() {
        for to in free.iter().copied().skip(index + 1) {
            let gap = distance(nodes[from], nodes[to]);
            if gap > STITCH_TOLERANCE && gap <= gap_tolerance {
                candidates.push((gap, from, to));
            }
        }
    }
    candidates.sort_by(|left, right| {
        left.0
            .total_cmp(&right.0)
            .then(left.1.cmp(&right.1))
            .then(left.2.cmp(&right.2))
    });
    let mut used = vec![false; nodes.len()];
    let mut bridges = Vec::new();
    for (_, from, to) in candidates {
        if used[from] || used[to] {
            continue;
        }
        used[from] = true;
        used[to] = true;
        bridges.push(GapBridge { from, to });
    }
    bridges
}
