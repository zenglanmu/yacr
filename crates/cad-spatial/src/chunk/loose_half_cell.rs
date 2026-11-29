#![allow(unused_imports, unused_macros)]
use super::*;

/// Loose factor: a cell is expanded by this fraction of the cell size on every
/// side when an entry is assigned to it (2x loose bounds). A primitive whose
/// size is at most the cell size always fits in exactly one loose cell.
pub(crate) const LOOSE_HALF_CELL: f64 = 0.5;
/// Target number of entries per chunk for the pick grid. The chunk count is
/// derived from the entry count and this target instead of the fixed 65 536-cell
/// cap `GridSpatialIndex` uses: a chunk must be a meaningful unit, and a fine
/// grid pushes too many cell-straddling entries into the always-scanned
/// oversized list. Swept in the pick-index evidence note.
pub(crate) const TARGET_ENTRIES_PER_CHUNK: usize = 512;
/// Floor on the derived chunk count, so a tiny scene still gets a grid with
/// empty chunks instead of a degenerate single cell.
pub(crate) const MIN_CHUNKS: usize = 16;
/// Upper bound on the derived chunk count, so a pathological extent cannot
/// allocate an unbounded grid.
pub(crate) const MAX_CHUNKS: usize = 65536;
/// Upper bound per grid dimension.
pub(crate) const MAX_GRID_DIM: usize = 1024;
/// One indexed entry: its caller payload and its conservative world AABB.
#[derive(Clone, Copy)]
pub(crate) struct ChunkEntry {
    pub(crate) payload: u32,
    pub(crate) min: Point3,
    pub(crate) max: Point3,
}
impl ChunkEntry {
    pub(crate) fn new(payload: u32, bounds: &Bounds3) -> Self {
        ChunkEntry {
            payload,
            min: bounds.min,
            max: bounds.max,
        }
    }
}
/// The X/Y envelope the per-chunk R-tree indexes. The pick grid is planar, so
/// the local tree is 2D; the exact test then runs on the full 3D box.
impl RTreeObject for ChunkEntry {
    type Envelope = AABB<[f64; 2]>;

    fn envelope(&self) -> Self::Envelope {
        AABB::from_corners([self.min.x, self.min.y], [self.max.x, self.max.y])
    }
}
/// rstar node-size parameters for a chunk's local tree (ADR-0012 §7).
///
/// `bulk_load` (OMT) builds the tree with this fan-out; `MAX_SIZE` trades query
/// branching for cache locality. The library default (`MIN_SIZE = 3`,
/// `MAX_SIZE = 6`) pays per-node overhead a chunk-sized tree cannot earn back
/// here (the pick tolerance is comparable to the entry spacing, so the tree
/// barely prunes), and a **larger** node is measurably better on every axis:
/// build, RSS and warm pick all improve up to `MAX_SIZE ≈ 512`, then flatten.
/// `(256, 1024)` was the best balanced point in the sweep; it brings warm pick
/// to parity with the flat list while roughly halving the build/RSS regression
/// of the default parameters. `REINSERTION_COUNT` only affects incremental
/// `insert`, which the build-once snapshot never calls. Numbers live in the
/// pick-index evidence note (`docs/validation-pick-index-2026-10-17.md`).
pub(crate) struct PickTreeParams;
impl RTreeParams for PickTreeParams {
    const MIN_SIZE: usize = 256;
    const MAX_SIZE: usize = 1024;
    const REINSERTION_COUNT: usize = 256;
    type DefaultInsertionStrategy = RStarInsertionStrategy;
}
/// A chunk's local R-tree: built once with `bulk_load`, immutable afterwards.
pub(crate) type ChunkTree = RTree<ChunkEntry, PickTreeParams>;
/// Build one chunk's immutable local R-tree.
pub(crate) fn build_chunk_tree(entries: Vec<ChunkEntry>) -> ChunkTree {
    RTree::bulk_load_with_params(entries)
}
/// A two-level chunk-grid broad phase keyed by opaque `u32` payloads.
///
/// The payload is whatever the caller uses to identify an entry (here: the
/// item's expansion ordinal). Payloads are returned in ascending order so the
/// caller's stable tie handling is preserved.
pub struct ChunkGridIndex {
    /// Shared X/Y grid arithmetic (see [`crate::grid`]); empty when the index
    /// has no entries.
    pub(crate) layout: GridLayout,
    /// Chunk ordinal (`row * cols + col`) -> its local R-tree. An empty chunk is
    /// `None` so it allocates nothing (rstar's empty `RTree` still allocates a
    /// root node, and a coarse grid leaves most chunks empty).
    pub(crate) chunks: Vec<Option<ChunkTree>>,
    /// Entries too large for a single loose cell, tested directly on every
    /// query (the ADR-0012 §7 oversized-primitive rule).
    pub(crate) oversized: Vec<ChunkEntry>,
    /// Number of indexed (bounded) entries, whether placed or oversized.
    pub(crate) entry_count: usize,
    pub(crate) built: bool,
}
impl Default for ChunkGridIndex {
    fn default() -> Self {
        Self::new()
    }
}
