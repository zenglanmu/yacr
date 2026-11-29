#![allow(unused_imports, unused_macros)]
use super::*;

/// Cached model-space bounds, tagged with the [`Revision`] they describe.
///
/// `bounds()` is called on every transient-overlay rebuild, which happens on
/// every pan/zoom step; recomputing it from scratch is O(#entities) and was
/// ~99% of the per-step CPU cost on large drawings. Keying the cache on the
/// revision means every sanctioned write path (which raises the revision)
/// invalidates it. The display-state writer
/// ([`DrawingDatabase::restore_entity_display_state`], crate-private) also clears
/// it explicitly, so the cache can never serve a pre-write extent even inside a
/// single batch.
///
/// An **insert-only** model-space write is the one exception to "invalidate":
/// insertion is monotone, so the write path rewrites this memo at the new
/// revision with the exact union of the old box and the inserted rows instead of
/// leaving it stale. See
/// [`DrawingDatabase::insert_only_bounds`] / `store_insert_only_bounds`. Every
/// other write (update, delete, block/paper-space/display changes) leaves the
/// memo stale and the next `bounds()` recomputes.
#[derive(Debug, Default)]
pub(crate) struct BoundsCache {
    /// Visible to the sibling `test_support` module, which reads the tag only.
    pub(crate) revision: Option<Revision>,
    pub(crate) bounds: Option<(Point3, Point3)>,
}
/// Height and cycle summary of one block's INSERT subgraph.
///
/// Used to decide whether a block's contribution can be summarized as a single
/// local-space box: a cyclic block, or one whose nesting reaches
/// [`MAX_INSTANCE_DEPTH`], depends on where it is expanded from and is never
/// summarized.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct BlockGraphMeta {
    /// Maximum INSERT nesting below the block (0 = no nested inserts), capped
    /// at [`MAX_INSTANCE_DEPTH`].
    pub(crate) height: usize,
    /// Whether the subgraph reachable from the block contains a cycle.
    pub(crate) cyclic: bool,
}
/// A block's bounds in its own local frame, valid only when the block is
/// acyclic and shallower than [`MAX_INSTANCE_DEPTH`].
#[derive(Debug, Clone, Copy)]
pub(crate) struct LocalExpansion {
    pub(crate) bounds: Option<(Point3, Point3)>,
    pub(crate) height: usize,
}
/// Per-`bounds()`-call block metadata and memoized local expansions.
#[derive(Default)]
pub(crate) struct BoundsComputation {
    meta: BTreeMap<BlockId, BlockGraphMeta>,
    /// Whether `meta` has been filled. The graph summary is only needed once a
    /// block is actually expanded, so it is computed on first use: an
    /// insert-only batch of plain geometry must not pay an O(#blocks) DFS.
    meta_ready: bool,
    pub(crate) memo: BTreeMap<BlockId, LocalExpansion>,
}
impl BoundsComputation {
    /// The block graph summary, computed at most once per computation.
    pub(crate) fn block_meta(
        &mut self,
        db: &DrawingDatabase,
    ) -> &BTreeMap<BlockId, BlockGraphMeta> {
        if !self.meta_ready {
            self.meta = db.block_graph_meta();
            self.meta_ready = true;
        }
        &self.meta
    }
}
/// One block on [`DrawingDatabase::block_graph_meta`]'s explicit DFS stack.
pub(crate) struct BlockFrame {
    pub(crate) block: BlockId,
    pub(crate) dependencies: Vec<BlockId>,
    pub(crate) index: usize,
    pub(crate) height: usize,
    pub(crate) child_cyclic: bool,
}
impl BlockFrame {
    pub(crate) fn new(block: BlockId, dependencies: Vec<BlockId>) -> Self {
        BlockFrame {
            block,
            dependencies,
            index: 0,
            height: 0,
            child_cyclic: false,
        }
    }
}
/// Whether `transform` maps every axis-aligned box exactly to an axis-aligned
/// box, i.e. has an identity linear part (pure translation).
///
/// Only under such a transform may a memoized block box be translated directly;
/// any rotation/scale would make a transformed box conservative rather than
/// exact, so those instances always re-expand the block.
pub(crate) fn is_pure_translation(transform: &Transform3) -> bool {
    let matrix = &transform.matrix;
    for (row, values) in matrix.iter().take(3).enumerate() {
        for (column, value) in values.iter().take(3).enumerate() {
            let expected = if row == column { 1.0 } else { 0.0 };
            if *value != expected {
                return false;
            }
        }
    }
    true
}
