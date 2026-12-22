#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    /// The next id [`Self::create_layout`] will allocate.
    ///
    /// Allocated from a per-database monotonic counter (initialised by the
    /// builder to `max(existing) + 1`), never from "largest existing id + 1" at
    /// call time: that would reuse the id of a just-deleted layout.
    pub fn next_layout_id(&self) -> LayoutId {
        LayoutId(self.next_layout_id)
    }

    /// Create a new paper layout.
    ///
    /// Returns the allocated [`LayoutId`] plus the [`ChangeSet`] that publishes
    /// the revision bump. The new layout has no viewports and no plot settings
    /// row; its page resolves to the documented default through
    /// [`Self::plot_settings_for`].
    ///
    /// Refusals (nothing written, revision unchanged): an invalid name (see the
    /// module docs) and a name that duplicates an existing layout
    /// case-insensitively.
    pub fn create_layout(
        &mut self,
        name: &str,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<(LayoutId, ChangeSet)> {
        // Phase 1: validate. Nothing below mutates until this passes.
        let name = validated_layout_name(name)?;
        self.reject_duplicate_layout_name(&name, None)?;

        // Phase 2: mutate. `max(1)` keeps `LayoutId(0)` (the reserved synthetic
        // model row) out of the allocator even if the counter were ever 0.
        let id = LayoutId(self.next_layout_id.max(1));
        self.next_layout_id = id.0.saturating_add(1);
        self.layouts.insert(
            id,
            Layout {
                id,
                name,
                viewports: Vec::new(),
            },
        );
        // A new row plus a moved layout allocator: `document.json` must carry the
        // advanced high-water mark.
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Layouts);
        scope.header();
        let change_set = self.publish_layout_change(scope, transaction, reason);
        Ok((id, change_set))
    }

    /// Rename an existing layout.
    ///
    /// Same validation as [`Self::create_layout`] for the new name, with
    /// uniqueness excluding the renamed row itself (so a pure case change
    /// `sheet` -> `SHEET` is allowed).
    ///
    /// The plot settings row is keyed by id, so a rename leaves it untouched.
    /// Exactly one revision bump per accepted call.
    ///
    /// Refusals (nothing written, revision unchanged): an unknown layout id and
    /// any invalid/duplicate name.
    pub fn rename_layout(
        &mut self,
        id: LayoutId,
        name: &str,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        // Phase 1: validate.
        self.layouts.get(&id).ok_or_else(|| unknown_layout(id))?;
        let name = validated_layout_name(name)?;
        self.reject_duplicate_layout_name(&name, Some(id))?;

        // Phase 2: mutate.
        if let Some(layout) = self.layouts.get_mut(&id) {
            layout.name = name;
        }
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Layouts);
        Ok(self.publish_layout_change(scope, transaction, reason))
    }

    /// Delete a layout and its plot settings row atomically.
    ///
    /// Refused when it would remove a reserved row or leave a dangling entity
    /// reference:
    ///
    /// * `LayoutId(0)` (the reserved synthetic model row);
    /// * an unknown id;
    /// * a layout that any entity still lives in (`space == SpaceId::Paper(id)`).
    ///   The refusal names the referencing count; entities are never
    ///   re-pointed to another layout.
    pub fn delete_layout(
        &mut self,
        id: LayoutId,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        // Phase 1: validate.
        if id == LayoutId(0) {
            return Err(reserved_layout_id());
        }
        let layout = self.layouts.get(&id).ok_or_else(|| unknown_layout(id))?;
        let referencing = paper_entity_count(self, id);
        if referencing > 0 {
            return Err(in_use(id, &layout.name, referencing));
        }

        // Phase 2: mutate. The plot row is keyed by layout id and must not
        // outlive its layout: both removals happen before the one revision bump.
        let had_plot = self.plot_settings.contains_key(&id);
        self.layouts.remove(&id);
        self.plot_settings.remove(&id);
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Layouts);
        if had_plot {
            // The page-setup row is its own persisted row and disappeared with
            // the layout.
            scope.table(TableKind::PlotSettings);
        }
        Ok(self.publish_layout_change(scope, transaction, reason))
    }

    /// Replace a layout's paper viewports.
    ///
    /// The rows are stored as given; the only structural rules enforced here are
    /// that the layout exists and that every viewport is usable geometry: each
    /// clip point and every `model_to_paper` matrix entry must be finite. A
    /// non-finite value would poison every derived paper representation, so it
    /// is refused instead of stored.
    pub fn set_layout_viewports(
        &mut self,
        id: LayoutId,
        viewports: Vec<PaperViewport>,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        // Phase 1: validate.
        if !self.layouts.contains_key(&id) {
            return Err(unknown_layout(id));
        }
        for viewport in &viewports {
            for point in &viewport.clip {
                if !finite_point(point) {
                    return Err(CadError::InvalidInput(format!(
                        "layout.non_finite_viewport: a clip point of layout {} is not finite",
                        id.0
                    )));
                }
            }
            if !finite_matrix(&viewport.model_to_paper.matrix) {
                return Err(CadError::InvalidInput(format!(
                    "layout.non_finite_viewport: the model_to_paper matrix of layout {} is not \
                     finite",
                    id.0
                )));
            }
        }
        // Frame links are a 1:1 lifecycle link: every linked frame must already
        // exist as an `AcDbViewport` in this layout's paper space and no other
        // viewport (in this or any layout) may name it. The replacement rows are
        // validated against the current entity table as the effective table.
        let effective: Vec<(LayoutId, &[PaperViewport])> = self
            .layouts
            .iter()
            .map(|(layout, row)| {
                if *layout == id {
                    (*layout, viewports.as_slice())
                } else {
                    (*layout, row.viewports.as_slice())
                }
            })
            .collect();
        let entity_lookup = |entity: EntityId| {
            self.entity(entity)
                .map(|row| (row.object.type_key.clone(), row.space.clone()))
        };
        validate_viewport_frames(effective, &entity_lookup)?;

        // Phase 2: mutate.
        if let Some(layout) = self.layouts.get_mut(&id) {
            layout.viewports = viewports;
        }
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Layouts);
        Ok(self.publish_layout_change(scope, transaction, reason))
    }

    /// Store one validated page setup for an existing layout.
    ///
    /// This is the post-import `PAGESETUP`/`PSETUPIN`/`LAYOUTWIZARD` write path:
    /// the record replaces (or creates) the layout's plot settings row exactly as
    /// given and raises the revision once with an empty [`ChangeSet`], matching
    /// [`Self::set_layout_viewports`] and [`Self::publish_layout_change`].
    ///
    /// Validation (nothing mutates until all of it passes): the layout exists;
    /// `record.layout` is that layout; the paper name is non-empty after
    /// trimming (it is stored trimmed); paper width/height are finite and
    /// strictly positive; the custom-scale numerator/denominator are finite and
    /// strictly positive. Rotation, plot type and paper units are already typed
    /// enums, so they need no extra check.
    pub fn set_plot_settings(
        &mut self,
        id: LayoutId,
        record: PlotSettingsRecord,
        transaction: TransactionId,
        reason: &str,
    ) -> CadResult<ChangeSet> {
        // Phase 1: validate.
        if !self.layouts.contains_key(&id) {
            return Err(unknown_layout(id));
        }
        if record.layout != id {
            return Err(CadError::Invariant(format!(
                "layout.plot_mismatch: plot settings for layout {:?} are keyed to layout {:?}",
                id, record.layout
            )));
        }
        let paper_name = record.paper_size_name.trim().to_string();
        if paper_name.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "layout.invalid_paper: layout {} needs a non-empty paper-size name",
                id.0
            )));
        }
        if !record.paper_width.is_finite()
            || !record.paper_height.is_finite()
            || record.paper_width <= 0.0
            || record.paper_height <= 0.0
        {
            return Err(CadError::InvalidInput(format!(
                "layout.invalid_paper: paper width and height of layout {} must be finite and > 0",
                id.0
            )));
        }
        if !record.scale_numerator.is_finite()
            || !record.scale_denominator.is_finite()
            || record.scale_numerator <= 0.0
            || record.scale_denominator <= 0.0
        {
            return Err(CadError::InvalidInput(format!(
                "layout.invalid_scale: the scale of layout {} must be finite and > 0",
                id.0
            )));
        }
        if let Some(bound) = &record.page_setup_name {
            crate::validate_page_setup_name(bound)?;
        }

        // Phase 2: mutate. The name is stored trimmed, exactly like a layout
        // name in `create_layout`/`install_layout_row`.
        let mut record = record;
        record.paper_size_name = paper_name;
        self.plot_settings.insert(id, record);
        // Only the page-setup row changed; the layout row is untouched.
        let mut scope = ChangeScope::default();
        scope.table(TableKind::PlotSettings);
        Ok(self.publish_layout_change(scope, transaction, reason))
    }

    /// Apply a layout-only batch as **one** revision and **one** [`ChangeSet`].
    ///
    /// This is the undo/redo apply entry: `changes` maps a layout id to its new
    /// [`LayoutRow`] (`None` = delete). There are no entity changes in this
    /// entry, so the current entity table is the post-batch view.
    ///
    /// Validation, in order (nothing mutates until all of it passes):
    ///
    /// 1. no id appears twice; a row's `layout.id` equals the change key;
    /// 2. names are trimmed, valid and unique case-insensitively across the
    ///    **final** layout set (a name freed by a delete in the same batch is
    ///    available);
    /// 3. `LayoutId(0)` may be updated but never created by a patch;
    /// 4. a row that carries `plot` must keep `plot.layout == id`;
    /// 5. every delete names an existing layout, is not `LayoutId(0)`, and has no
    ///    entity in `SpaceId::Paper(id)`.
    ///
    /// Then upserts land first (upserting the row and storing/removing its plot
    /// settings together), deletes last (layout **and** plot row), and the
    /// revision is raised once.
    pub fn apply_layout_changes(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        changes: &[(LayoutId, Option<LayoutRow>)],
    ) -> CadResult<ChangeSet> {
        // Phase 1: validate. There are no entity changes in this entry, so the
        // **current** entity table is the post-batch view.
        validate_layout_batch(self, changes, |id| paper_entity_count(self, id))?;
        {
            let entity_lookup = |entity: EntityId| {
                self.entity(entity)
                    .map(|row| (row.object.type_key.clone(), row.space.clone()))
            };
            validate_viewport_frames_after_batch(self, changes, &entity_lookup)?;
        }

        let watermarks_before = self.identity_watermarks();
        let mut scope = self.layout_batch_scope(changes);

        // Phase 2: mutate. Upserts first, deletes last; one revision bump.
        for (id, change) in changes {
            if let Some(row) = change {
                self.install_layout_row(*id, row);
            }
        }
        for (id, change) in changes {
            if change.is_none() {
                self.remove_layout_row(*id);
            }
        }
        // A replayed row at or above the stored watermark moves the allocator,
        // which is persisted in `document.json`.
        if watermarks_before != self.identity_watermarks() {
            scope.header();
        }
        Ok(self.publish_layout_change(scope, transaction, reason))
    }

    /// [`Self::apply_drawing_changes_with_blocks_display_and_layers`] plus a
    /// layout batch, committed as **one** revision and **one** [`ChangeSet`].
    ///
    /// `layout_changes` maps a layout id to its new [`LayoutRow`] (`None` =
    /// delete); the other batches keep the layer variant's contract. The layout
    /// batch uses exactly the rules of [`Self::apply_layout_changes`], but its
    /// delete safety counts the **post-batch** entity view, so a record that
    /// moves the last paper entity out of a layout and deletes that layout is
    /// accepted in one revision. Layout upserts land before the entity batch, so
    /// an entity may be restored into a layout the same batch restores; layout
    /// deletes land last, once the entity deletes have left.
    ///
    /// The combined path also applies the layer/block/display batches (see
    /// `drawing::layer_patch` and `drawing::block_edit`).
    // The batch shape is the contract: every table is one argument so a caller
    // cannot silently omit a half of an atomic write.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_drawing_changes_with_blocks_display_layers_and_layouts(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        block_changes: &[(BlockId, Option<BlockRow>)],
        entity_changes: Vec<(EntityId, Option<DbEntity>)>,
        display_changes: &[(EntityId, Option<EntityDisplayState>)],
        layer_changes: &[(LayerId, Option<LayerRow>)],
        layout_changes: &[(LayoutId, Option<LayoutRow>)],
    ) -> CadResult<ChangeSet> {
        let display: Vec<(EntityId, EntityDisplayState)> = display_changes
            .iter()
            .filter_map(|(id, state)| state.clone().map(|state| (*id, state)))
            .collect();
        self.apply_drawing_changes_combined(
            reason,
            transaction,
            block_changes,
            entity_changes,
            &display,
            layer_changes,
            layout_changes,
            super::super::style_edit::StyleTableChanges::default(),
            &[],
            &[],
            &[],
            super::super::EntityGeometryCheck::NewWrite,
        )
    }

    /// Store one validated layout row and its plot settings, keeping the id
    /// allocator ahead.
    ///
    /// Validation already proved the name is legal and unique in the final set;
    /// it is re-trimmed here because the stored spelling is always trimmed
    /// ([`Self::create_layout`] does the same). A row with no stored page setup
    /// removes any previous plot row, so the table never disagrees with the
    /// record.
    pub(crate) fn install_layout_row(&mut self, id: LayoutId, row: &LayoutRow) {
        let name = row.layout.name.trim().to_string();
        self.layouts.insert(
            id,
            Layout {
                id,
                name,
                viewports: row.layout.viewports.clone(),
            },
        );
        match &row.plot {
            Some(plot) => {
                self.plot_settings.insert(id, plot.clone());
            }
            None => {
                self.plot_settings.remove(&id);
            }
        }
        self.next_layout_id = self.next_layout_id.max(id.0.saturating_add(1));
    }

    /// Remove a layout row and its plot settings together.
    ///
    /// The plot row is keyed by layout id and must not outlive its layout (see
    /// [`Self::delete_layout`]); the id allocator is not rewound, so a deleted id
    /// is never handed out again.
    pub(crate) fn remove_layout_row(&mut self, id: LayoutId) {
        self.layouts.remove(&id);
        self.plot_settings.remove(&id);
    }

    /// Raise the revision exactly once and build the revision-tagged change set.
    ///
    /// The only mutation step shared by the layout writes: after this the table
    /// change is authoritative and every revision-bound projection is stale by
    /// construction.
    fn publish_layout_change(
        &mut self,
        scope: ChangeScope,
        transaction: TransactionId,
        reason: &str,
    ) -> ChangeSet {
        let before = self.revision;
        let after = Revision(before.0 + 1);
        self.revision = after;
        // A layout edit is not a geometry change, but it raises the revision, so
        // the revision-keyed bounds cache is already stale; clearing it makes the
        // invalidation explicit (the same defensive rule the layer writes use).
        self.invalidate_bounds_cache();
        ChangeSet {
            database: self.id,
            before,
            after,
            transaction,
            reason: reason.to_string(),
            // No entity changed: see the module docs. The table row is still
            // dirty, which is what `scope` records.
            changes: Vec::new(),
            scope,
        }
    }

    /// The dirty scope of one validated layout batch, read before the mutation.
    fn layout_batch_scope(&self, changes: &[(LayoutId, Option<LayoutRow>)]) -> ChangeScope {
        let mut scope = ChangeScope::default();
        scope.table(TableKind::Layouts);
        for (id, change) in changes {
            let had_plot = self.plot_settings.contains_key(id);
            let writes_plot = change.as_ref().is_some_and(|row| row.plot.is_some());
            if had_plot || writes_plot {
                scope.table(TableKind::PlotSettings);
            }
            if change.is_some() && !self.layouts.contains_key(id) {
                scope.header();
            }
        }
        scope
    }

    /// Refuse `name` when another layout already uses it case-insensitively.
    ///
    /// `except` is the row being renamed, so a rename may keep its own name
    /// (including a pure case change). The comparison folds with
    /// [`str::to_lowercase`], the same rule the layer table uses; it is a
    /// superset of the app's ASCII-only lookup, so this entry can never accept
    /// two names the resolver would treat as distinct only by accident.
    fn reject_duplicate_layout_name(&self, name: &str, except: Option<LayoutId>) -> CadResult<()> {
        let folded = name.to_lowercase();
        if let Some(existing) = self
            .layouts
            .values()
            .find(|layout| Some(layout.id) != except && layout.name.to_lowercase() == folded)
        {
            return Err(CadError::InvalidInput(format!(
                "layout.duplicate_name: this drawing already has a layout named '{}' (names are \
                 unique case-insensitively)",
                existing.name
            )));
        }
        Ok(())
    }
}
