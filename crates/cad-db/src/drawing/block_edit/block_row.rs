#![allow(unused_imports, unused_macros)]
use super::*;

/// One block table row as a writable unit.
///
/// [`BlockDefinition`] keeps its two-field shape; the optional name/base point
/// lives beside it exactly as it does in the database (see
/// [`BlockMetadata`]), so an unnamed block is representable and no zero base
/// point is invented.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockRow {
    pub definition: BlockDefinition,
    pub metadata: Option<BlockMetadata>,
}
/// A before/after record of one block row.
///
/// `None` means the row did not exist (`before`) / no longer exists (`after`).
/// Nothing in this build produces one yet — the atomic apply path is ready for
/// the future `BLOCK` history patch — but the type is public so the history
/// layer does not have to invent a second, divergent row shape.
#[derive(Debug, Clone, PartialEq)]
pub struct BlockPatch {
    pub id: BlockId,
    pub before: Option<BlockRow>,
    pub after: Option<BlockRow>,
}
impl DrawingDatabase {
    /// The next id [`Self::allocate_block_id`] will return.
    pub fn next_block_id(&self) -> BlockId {
        BlockId(self.next_block_id)
    }

    /// Allocate a fresh, unused block id.
    ///
    /// Monotonic like [`Self::allocate_entity_id`]: a delete never rewinds it, so
    /// a deleted block id is never handed out again and a stale reference cannot
    /// alias a new definition. Allocation is not a content write, so it does not
    /// raise the revision.
    pub fn allocate_block_id(&mut self) -> BlockId {
        let id = BlockId(self.next_block_id);
        self.next_block_id = self.next_block_id.saturating_add(1);
        self.invalidate_bounds_cache();
        id
    }

    /// The single validated write path for a **combined** block + entity batch.
    ///
    /// Convenience wrapper over
    /// [`Self::apply_drawing_changes_with_blocks_and_display`] with no staged
    /// display states; see that method for the validation/mutation contract.
    pub fn apply_drawing_changes_with_blocks(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        block_changes: &[(BlockId, Option<BlockRow>)],
        changes: Vec<(EntityId, Option<DbEntity>)>,
    ) -> CadResult<ChangeSet> {
        self.apply_drawing_changes_with_blocks_and_display(
            reason,
            transaction,
            block_changes,
            changes,
            &[],
        )
    }

    /// [`Self::apply_drawing_changes_with_blocks`] plus per-entity display
    /// states, committed as **one** revision and **one** [`ChangeSet`].
    ///
    /// `block_changes` maps a block id to its new row (`None` = delete), `changes`
    /// is the ordinary entity batch accepted by [`Self::apply_drawing_changes`],
    /// and `display` lists the [`EntityDisplayState`] to restore for an entity
    /// (render attributes plus block/visibility membership). A display state is
    /// applied **after** the entity rows exist, so staging one for an entity the
    /// same batch inserts is supported.
    ///
    /// Validation happens before any mutation, so every refusal listed below
    /// leaves the tables, the entity rows, the display maps, the allocators and
    /// the revision exactly as they were:
    ///
    /// * duplicate ids inside either batch, or a display id staged twice;
    /// * a display state for an id the batch deletes, or for an entity that
    ///   neither exists nor is inserted by the batch;
    /// * a display state that references a block missing from the **post-batch**
    ///   block table (absent, or deleted by this batch), a block with no
    ///   dynamic-visibility descriptor when the placement asks for membership,
    ///   or a visibility state name that block does not have — the display write
    ///   is additive, so an unresolvable part would otherwise be skipped
    ///   silently;
    /// * a block create whose id already exists, whose name is empty or spans
    ///   several lines, whose base point is non-finite, whose name already
    ///   resolves ([`Self::block_by_name`] semantics), that carries a
    ///   dynamic-visibility descriptor, or that repeats a member id;
    /// * a block row whose member list is not *exactly* the post-batch entities
    ///   in its space, ordered by `draw_order` (phantom/orphan member);
    /// * a block delete with no stored row, or one still referenced by a
    ///   post-batch entity (space or `INSERT`);
    /// * any entity failure the plain path reports, including the layer-lock
    ///   rule (checked before the block batch is even inspected).
    ///
    /// Block creates/updates are applied before the entity batch, the display
    /// states after it, and block deletes last, so no intermediate state is
    /// observable: a created definition exists before its members arrive, a
    /// re-inserted entity exists before its display state is written, and a
    /// deleted definition disappears after its last reference leaves. The
    /// revision advances by one for a non-empty batch (block rows, entity rows or
    /// display states) and does not move for an empty one.
    ///
    /// # Model-space bounds stay exact for insert-only batches
    ///
    /// The model-space bounds memo ([`Self::bounds`]) is keyed by [`Revision`].
    /// For a batch that only **adds** model-space entities (no block rows, no
    /// display states, no update or delete) and whose memo is valid for the
    /// pre-write revision, the write path rewrites the memo at the new revision
    /// with the exact union of the old extent and the inserted rows — insertion
    /// is monotone, so this is O(inserted) and cannot drift from a full
    /// recompute. Every other shape leaves the memo stale; the next
    /// [`Self::bounds`] then recomputes from scratch (update/delete shrinking is
    /// deliberately not incrementalised).
    ///
    /// # ChangeSet is entity-scoped
    ///
    /// There is no block object-change kind, so the published [`ChangeSet`]
    /// lists only entity changes (in caller order); a block-only batch bumps the
    /// revision with an empty change list, exactly like the layer-table writes.
    /// A block create that moves members and inserts a reference produces the
    /// member `Update`s and the reference `Insert`, which is what drives
    /// representation invalidation.
    ///
    /// Every display state is a style change: the id's `Update` is unioned with
    /// [`ChangeMask::STYLE`] so its representation is rebuilt, and an id without
    /// an `Update` (an `Insert` of a new entity) gets one added. A display state
    /// whose lists already contained the entity is still announced, because the
    /// caller staged it deliberately.
    pub fn apply_drawing_changes_with_blocks_and_display(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        block_changes: &[(BlockId, Option<BlockRow>)],
        changes: Vec<(EntityId, Option<DbEntity>)>,
        display: &[(EntityId, EntityDisplayState)],
    ) -> CadResult<ChangeSet> {
        self.apply_drawing_changes_combined(
            reason,
            transaction,
            block_changes,
            changes,
            display,
            &[],
            &[],
            StyleTableChanges::default(),
            &[],
            &[],
            &[],
            EntityGeometryCheck::NewWrite,
        )
    }
}
