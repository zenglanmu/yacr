//! Two-level spatial index for tolerance-expanded ray queries (ADR-0012 §7).
//!
//! Top level: a uniform, **loose** X/Y chunk grid over the drawing extent. An
//! entry is assigned to exactly one chunk — the chunk whose *loose* cell (the
//! cell expanded by half a cell on every side, i.e. a 2x loose factor) contains
//! the entry's AABB. The loose factor makes a primitive no larger than the cell
//! size fit in exactly one cell ([`ChunkGridIndex::chunk_placements`] is then
//! 1). A primitive that does not fit any single loose cell (a very long line, a
//! large hatch: its size exceeds the cell size) is **not** copied into every
//! cell it crosses; it goes to the separate `oversized` list, tested directly on
//! every query. That is the ADR-0012 §7 / spec §8.1 rule against a
//! city-block-sized fill being replicated across thousands of cells.
//!
//! The grid is sized **coarsely** on purpose: the chunk count is derived from
//! the entry count and a target entries-per-chunk
//! `TARGET_ENTRIES_PER_CHUNK` rather than the fixed 65 536-cell cap
//! [`crate::GridSpatialIndex`] uses. A fine grid gives each chunk only a handful
//! of entries and — because the loose single-cell rule cannot place an entry
//! that straddles a cell boundary — pushes a large fraction of the drawing into
//! the always-scanned oversized list. Coarsening the cells cuts the oversized
//! list by orders of magnitude on the measured fixture and makes the visited
//! chunk a meaningful unit (see the pick-index evidence note).
//!
//! Bottom level: each chunk holds a local **`rstar` R-tree** (ADR-0012 §7),
//! built once with [`rstar::RTree::bulk_load`] and immutable afterwards. A query
//! walks the top-level grid, then each visited chunk's local tree, and returns
//! the candidate payloads.
//!
//! # Per-chunk R-tree (landed, with its measured cost)
//!
//! ADR-0012 §7 specifies the per-chunk `rstar` R-tree. It was implemented and
//! measured against a flat per-chunk list on the committed `complex-test.dwg`
//! fixture and was a **net regression** there — build time, warm pick
//! median/max and RSS were all worse, with candidate counts identical. The
//! reason is structural: the pick tolerance is comparable to the entry spacing,
//! so a visited chunk's query envelope covers most of that chunk and the tree
//! has little to prune while still paying its per-tree overhead.
//!
//! The dependency was nevertheless landed on an explicit product decision
//! ("全面落地 rstar") because ADR conformance is required; the measured cost is
//! accepted and recorded, not hidden. The two-level shape and every other §7
//! requirement are unchanged: loose grid, single-cell placement (no
//! duplication), a separate oversized list, an immutable build-once snapshot,
//! `Revision`-keyed versioning and the conservative-superset /
//! exhaustive-fallback semantics. The cell-size sweep, the node-size tuning and
//! the before/after numbers live in the pick-index evidence note
//! (`docs/validation-pick-index-2026-10-17.md`).
//!
//! # Query (conservative broad phase)
//!
//! The query clips the ray's X/Y projection to the grid rectangle expanded by
//! the pick tolerance, expands that rectangle by the loose margin to get the
//! chunks to visit, and applies the **same** tolerance-expanded slab test the
//! precise stage uses ([`crate::pick::ray_intersects_expanded_bounds`]) to every
//! entry the local structure hands back. Oversized entries are tested directly.
//!
//! The result is conservative by construction: the test only rejects an entry
//! when the ray stays further than the tolerance from its AABB, and
//! non-finite arithmetic falls through to a candidate. A rejected entry can
//! therefore never have been hit, so the broad phase can never turn a hit into
//! a miss. `[BBox intersects query] ⟹ hit` is never assumed (ADR-0012 §2).

#![allow(unused_imports, unused_macros)]
use cad_domain::*;
use rstar::{RStarInsertionStrategy, RTree, RTreeObject, RTreeParams, AABB};

use crate::grid::{self, GridLayout, GridSizing, MIN_CELL_EXTENT};
use crate::pick::{ray_intersects_expanded_bounds, validate_ray, MIN_RAY_DIRECTION};

mod loose_half_cell;
pub(crate) mod new;
#[cfg(test)]
mod tests;
pub use loose_half_cell::ChunkGridIndex;
pub(crate) use loose_half_cell::{
    build_chunk_tree, ChunkEntry, ChunkTree, PickTreeParams, LOOSE_HALF_CELL, MAX_CHUNKS,
    MAX_GRID_DIM, MIN_CHUNKS, TARGET_ENTRIES_PER_CHUNK,
};
pub(crate) use new::validate_bounds;
