#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// World bounds of model-space geometry, expanding INSERT instances.
    ///
    /// The result is memoized per database and tagged with the current
    /// [`Revision`], so a camera move (which changes no content) costs O(1)
    /// after the first call instead of re-scanning every entity. Every mutation
    /// either raises the revision or clears the cache explicitly, so a stale
    /// value can never be served.
    pub fn bounds(&self) -> Option<(Point3, Point3)> {
        self.bounds_with_source().0
    }

    /// Like [`Self::bounds`], but also says whether this read hit the memo.
    ///
    /// `Cached` means the box came from the revision-tagged memo without
    /// scanning any entity; `Computed` means it was (re)built from the current
    /// geometry and then stored. Instrumentation and the SQL `drawing_bounds`
    /// projection use this instead of guessing from timing.
    pub fn bounds_with_source(&self) -> (Option<(Point3, Point3)>, BoundsSource) {
        {
            let cache = self
                .bounds_cache
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if cache.revision == Some(self.revision) {
                return (cache.bounds, BoundsSource::Cached);
            }
        }
        let computed = self.compute_bounds();
        {
            let mut cache = self
                .bounds_cache
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            cache.revision = Some(self.revision);
            cache.bounds = computed;
        }
        (computed, BoundsSource::Computed)
    }

    /// Clear the cached bounds.
    ///
    /// Needed by the crate-private display-state writer
    /// ([`Self::restore_entity_display_state`]) because it changes block
    /// membership in the middle of a batch, before the revision advances; the
    /// batch's own revision bump then invalidates the revision-keyed cache again
    /// on its own.
    ///
    /// `pub(super)`: called from the sibling `access`/`edit` impl blocks, which
    /// are separate files of this same module.
    pub(crate) fn invalidate_bounds_cache(&self) {
        let mut cache = self
            .bounds_cache
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cache.revision = None;
        cache.bounds = None;
    }

    /// The bounds an **insert-only** batch leaves behind, or `None` when that
    /// batch cannot extend the extent monotonically.
    ///
    /// Insertion never shrinks a box, so for a batch that only *adds* model-space
    /// rows the new extent is exactly `union(cached, bounds(inserted))`. This
    /// returns `Some(bounds)` only when all of the following hold:
    ///
    /// * the memo is valid for the **pre-write** revision (`before`), so the
    ///   cached box really describes the pre-write content;
    /// * every entry in `changes` is an insert (`Some(entity)` for an id that
    ///   does not exist yet), never an update or a delete;
    /// * every inserted entity is model-space (paper space and block members do
    ///   not contribute to [`Self::bounds`]).
    ///
    /// `Update`, `Delete`, block-row batches and display-state writes can all
    /// shrink or otherwise rewrite the extent, so for those the caller gets
    /// `None` and the memo stays invalid: the next [`Self::bounds`] recomputes
    /// from scratch. That is deliberate — there is no exact decremental
    /// structure yet, and a loose box would be a bug.
    ///
    /// The union itself is written by [`Self::store_insert_only_bounds`] after
    /// the revision advances.
    pub(crate) fn insert_only_bounds(
        &self,
        before: Revision,
        changes: &[(EntityId, Option<DbEntity>)],
    ) -> Option<Option<(Point3, Point3)>> {
        let cached = {
            let cache = self
                .bounds_cache
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            if cache.revision != Some(before) {
                return None;
            }
            cache.bounds
        };
        let mut inserted: Vec<&DbEntity> = Vec::with_capacity(changes.len());
        for (id, change) in changes {
            let entity = change.as_ref()?;
            if self.entities.contains_key(id) {
                return None;
            }
            if !matches!(entity.space, SpaceId::Model) {
                return None;
            }
            inserted.push(entity);
        }
        Some(union_bounds(cached, self.bounds_of_entities(inserted)))
    }

    /// Publish bounds proven by [`Self::insert_only_bounds`] at `revision`.
    ///
    /// Kept beside the cache it writes: the fast path must not leave it stale or
    /// write a tag the content does not match.
    pub(crate) fn store_insert_only_bounds(
        &self,
        revision: Revision,
        bounds: Option<(Point3, Point3)>,
    ) {
        let mut cache = self
            .bounds_cache
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cache.revision = Some(revision);
        cache.bounds = bounds;
    }

    /// Recompute bounds from scratch; the cacheable work behind [`Self::bounds`].
    ///
    /// Model-space entities are read directly rather than through
    /// [`Self::model_space`]: bounds accumulation is order-independent, so that
    /// accessor's allocate-and-sort would be wasted work on a hot path. Entities
    /// the source file baked hidden are skipped (they are not drawn either), so
    /// a hidden far-away row cannot stretch the view to fit invisible geometry.
    fn compute_bounds(&self) -> Option<(Point3, Point3)> {
        self.bounds_of_entities(
            self.entities
                .values()
                .filter(|entity| matches!(entity.space, SpaceId::Model))
                .filter(|entity| !self.entity_hidden(entity.id)),
        )
    }

    /// Fold `entities` into one box exactly the way [`Self::compute_bounds`]
    /// folds the resident model space.
    ///
    /// This is the single per-entity geometry-to-AABB routine: identity
    /// transform, depth 0, block expansions resolved from the current block
    /// table. The insert-only fast path calls it with just the inserted rows, so
    /// it cannot drift from a from-scratch recompute.
    fn bounds_of_entities<'a>(
        &self,
        entities: impl IntoIterator<Item = &'a DbEntity>,
    ) -> Option<(Point3, Point3)> {
        let mut acc = BoundsAccumulator::new();
        let mut stack: Vec<BlockId> = Vec::new();
        let mut context = BoundsComputation::default();
        for entity in entities {
            self.accumulate_bounds(
                &mut acc,
                entity,
                &Transform3::identity(),
                0,
                &mut stack,
                &mut context,
            );
        }
        acc.finish()
    }

    /// Fold one entity (and any INSERTs it carries) into `acc`.
    ///
    /// Nesting is bounded and cycles are cut so a malformed block graph cannot
    /// loop forever; a truncated/cyclic branch simply contributes no bounds.
    fn accumulate_bounds(
        &self,
        acc: &mut BoundsAccumulator,
        entity: &DbEntity,
        transform: &Transform3,
        depth: usize,
        stack: &mut Vec<BlockId>,
        context: &mut BoundsComputation,
    ) {
        if let SemanticGeometry::Insert {
            block,
            transform: insert,
            attributes,
        } = &entity.geometry
        {
            if depth >= MAX_INSTANCE_DEPTH || stack.contains(block) {
                return;
            }
            let composed = transform.matrix_mul(insert);
            // ADR-0055: a value's text is stored in the block's local frame, so
            // it folds under the composed instance transform. This happens even
            // when the block expansion itself is cut (depth/cycle), because the
            // value belongs to this reference, not to the block's members.
            for value in attributes {
                acc.add_geometry_transformed(&value.text.as_text(&value.value), &composed);
            }
            self.accumulate_block_bounds(acc, *block, &composed, depth, stack, context);
        } else {
            acc.add_geometry_transformed(&entity.geometry, transform);
        }
    }

    /// Fold one block instance into `acc`.
    ///
    /// When the instance transform is a pure translation and the block's whole
    /// expansion fits the depth budget, the block's memoized local bounds are
    /// translated as a box — exact for translations — instead of re-scanning the
    /// block's members for each INSERT instance.
    ///
    /// Under nested translated blocks the memo composes the offsets as
    /// `(local + inner) + outer` where the recursive path composes
    /// `local + (inner + outer)`; the two agree except for floating-point
    /// rounding (sub-ULP), which cannot change the containment, only the last
    /// bit of a coordinate.
    fn accumulate_block_bounds(
        &self,
        acc: &mut BoundsAccumulator,
        block: BlockId,
        transform: &Transform3,
        depth: usize,
        stack: &mut Vec<BlockId>,
        context: &mut BoundsComputation,
    ) {
        if depth >= MAX_INSTANCE_DEPTH || stack.contains(&block) {
            return;
        }
        if is_pure_translation(transform) {
            if let Some(expansion) = self.block_local_bounds(block, context) {
                if depth + expansion.height < MAX_INSTANCE_DEPTH {
                    if let Some((min, max)) = expansion.bounds {
                        acc.add_point(transform.apply_point(min));
                        acc.add_point(transform.apply_point(max));
                    }
                    return;
                }
            }
        }
        stack.push(block);
        self.expand_block_members(acc, block, transform, depth + 1, stack, context);
        stack.pop();
    }

    /// Fold the visible members of `block` into `acc` with `transform`.
    ///
    /// Members are read from the block's own list rather than
    /// [`Self::block_entities`]: bounds are order-independent, so the sort and
    /// allocation that accessor performs are unnecessary here.
    fn expand_block_members(
        &self,
        acc: &mut BoundsAccumulator,
        block: BlockId,
        transform: &Transform3,
        member_depth: usize,
        stack: &mut Vec<BlockId>,
        context: &mut BoundsComputation,
    ) {
        let Some(definition) = self.blocks.get(&block) else {
            return;
        };
        for member in &definition.entities {
            if !self.block_member_visible(block, *member) {
                continue;
            }
            if let Some(entity) = self.entities.get(member) {
                self.accumulate_bounds(acc, entity, transform, member_depth, stack, context);
            }
        }
    }

    /// Bounds of `block` in its own local frame, memoized for this computation.
    ///
    /// `None` when the block's expansion is cyclic or reaches
    /// [`MAX_INSTANCE_DEPTH`] from the origin: such a block's contribution
    /// depends on where it is expanded from, so it is never summarized.
    fn block_local_bounds(
        &self,
        block: BlockId,
        context: &mut BoundsComputation,
    ) -> Option<LocalExpansion> {
        if let Some(expansion) = context.memo.get(&block) {
            return Some(*expansion);
        }
        let meta = context
            .block_meta(self)
            .get(&block)
            .copied()
            .unwrap_or_default();
        if meta.cyclic || meta.height >= MAX_INSTANCE_DEPTH {
            return None;
        }
        let mut acc = BoundsAccumulator::new();
        let mut stack: Vec<BlockId> = vec![block];
        self.expand_block_members(
            &mut acc,
            block,
            &Transform3::identity(),
            1,
            &mut stack,
            context,
        );
        stack.pop();
        let expansion = LocalExpansion {
            bounds: acc.finish(),
            height: meta.height,
        };
        context.memo.insert(block, expansion);
        Some(expansion)
    }

    /// Height and cycle summary of every block's INSERT subgraph.
    ///
    /// Traversed iteratively so a pathologically deep block chain cannot
    /// overflow the stack. A back edge marks every block on the current path as
    /// cyclic; a finished child's summary propagates its height and cycle flag.
    pub(crate) fn block_graph_meta(&self) -> BTreeMap<BlockId, BlockGraphMeta> {
        let mut meta: BTreeMap<BlockId, BlockGraphMeta> = BTreeMap::new();
        // 0 = unvisited, 1 = on the current DFS path, 2 = finished.
        let mut color: BTreeMap<BlockId, u8> = BTreeMap::new();
        let mut cyclic: BTreeSet<BlockId> = BTreeSet::new();

        for start in self.blocks.keys().copied() {
            if color.get(&start).copied().unwrap_or(0) == 2 {
                continue;
            }
            let mut frames: Vec<BlockFrame> =
                vec![BlockFrame::new(start, self.block_dependencies(start))];
            color.insert(start, 1);
            while let Some(top) = frames.len().checked_sub(1) {
                let next = {
                    let frame = &mut frames[top];
                    if frame.index < frame.dependencies.len() {
                        let child = frame.dependencies[frame.index];
                        frame.index += 1;
                        Some(child)
                    } else {
                        None
                    }
                };
                match next {
                    Some(child) => match color.get(&child).copied().unwrap_or(0) {
                        0 => {
                            color.insert(child, 1);
                            frames.push(BlockFrame::new(child, self.block_dependencies(child)));
                        }
                        1 => {
                            // Back edge: every block from `child` down the current
                            // path is part of a cycle.
                            if let Some(position) = frames.iter().position(|f| f.block == child) {
                                for frame in &frames[position..] {
                                    cyclic.insert(frame.block);
                                }
                            }
                            frames[top].child_cyclic = true;
                        }
                        _ => {
                            let child_meta = meta.get(&child).copied().unwrap_or_default();
                            let frame = &mut frames[top];
                            frame.child_cyclic |= child_meta.cyclic;
                            let height =
                                child_meta.height.saturating_add(1).min(MAX_INSTANCE_DEPTH);
                            frame.height = frame.height.max(height);
                        }
                    },
                    None => {
                        let frame = frames.pop().expect("frame is present");
                        color.insert(frame.block, 2);
                        let is_cyclic = frame.child_cyclic || cyclic.contains(&frame.block);
                        if is_cyclic {
                            cyclic.insert(frame.block);
                        }
                        let node_meta = BlockGraphMeta {
                            cyclic: is_cyclic,
                            height: if is_cyclic { 0 } else { frame.height },
                        };
                        meta.insert(frame.block, node_meta);
                        // Credit the finished child to its parent: the parent's
                        // `height` is only known once the child is popped.
                        if let Some(parent) = frames.last_mut() {
                            parent.child_cyclic |= node_meta.cyclic;
                            let height = node_meta.height.saturating_add(1).min(MAX_INSTANCE_DEPTH);
                            parent.height = parent.height.max(height);
                        }
                    }
                }
            }
        }
        meta
    }

    /// The blocks directly INSERTed by the members of `block`.
    fn block_dependencies(&self, block: BlockId) -> Vec<BlockId> {
        let Some(definition) = self.blocks.get(&block) else {
            return Vec::new();
        };
        let mut dependencies = Vec::new();
        for member in &definition.entities {
            if let Some(entity) = self.entities.get(member) {
                if let SemanticGeometry::Insert { block: child, .. } = &entity.geometry {
                    dependencies.push(*child);
                }
            }
        }
        dependencies
    }
}
