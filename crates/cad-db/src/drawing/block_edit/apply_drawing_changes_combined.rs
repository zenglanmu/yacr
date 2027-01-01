#![allow(unused_imports, unused_macros)]
// file-size-exempt: single impl function exceeds the limit; splitting requires refactoring that function body
use super::*;

impl DrawingDatabase {
    /// The shared implementation of the combined write paths.
    ///
    /// [`Self::apply_drawing_changes_with_blocks_and_display`] passes no layer or
    /// layout rows,
    /// [`Self::apply_drawing_changes_with_blocks_display_and_layers`] passes the
    /// layer batch, and
    /// [`Self::apply_drawing_changes_with_blocks_display_layers_and_layouts`]
    /// passes both; see `drawing::layer_patch` and `drawing::layout_edit` for the
    /// table halves of the contract. The style batch is validated/applied by
    /// `drawing::style_edit` and the linetype batch (row rename + cascade) by
    /// `drawing::linetype_edit`.
    ///
    /// `geometry_check` selects the entity geometry rule: [`EntityGeometryCheck::NewWrite`]
    /// for every command/transaction commit, [`EntityGeometryCheck::RestoreStored`]
    /// only for history replay (see the module docs). It changes **nothing** else:
    /// the identity, reference, display-state, membership and table-batch checks
    /// are the same in both modes.
    // The batch shape is the contract: every table is one argument so a caller
    // cannot silently omit a half of an atomic write.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn apply_drawing_changes_combined(
        &mut self,
        reason: &str,
        transaction: TransactionId,
        block_changes: &[(BlockId, Option<BlockRow>)],
        mut changes: Vec<(EntityId, Option<DbEntity>)>,
        display: &[(EntityId, EntityDisplayState)],
        layer_changes: &[(LayerId, Option<LayerRow>)],
        layout_changes: &[(LayoutId, Option<LayoutRow>)],
        style_changes: StyleTableChanges<'_>,
        linetype_changes: &[(LinetypeId, Option<LineType>)],
        bim_changes: &[(EntityId, Option<BimElement>)],
        xref_changes: &[(String, Option<crate::ExternalReference>)],
        geometry_check: EntityGeometryCheck,
    ) -> CadResult<ChangeSet> {
        let before = self.revision;
        if block_changes.is_empty()
            && changes.is_empty()
            && display.is_empty()
            && layer_changes.is_empty()
            && layout_changes.is_empty()
            && style_changes.is_empty()
            && linetype_changes.is_empty()
            && bim_changes.is_empty()
            && xref_changes.is_empty()
        {
            // Nothing staged: no revision bump, no fabricated change.
            return Ok(ChangeSet {
                database: self.id,
                before,
                after: before,
                transaction,
                reason: reason.to_string(),
                changes: Vec::new(),
                scope: ChangeScope::default(),
            });
        }

        // Associative HATCH rebuild (S5 P0): a real write (never a history
        // replay, which uses `RestoreStored`) that edits/moves/trims/deletes or
        // explodes an associated boundary entity appends the rebuilt or
        // degraded hatch rows to this same batch, so the whole update lands in
        // one revision / ChangeSet (and one undo step by construction). A hatch
        // that is itself part of the batch is skipped by the hook.
        if geometry_check == EntityGeometryCheck::NewWrite {
            let gap_tolerance = self.hatch_gap_tolerance();
            super::super::hatch_rebind::append_hatch_updates(self, &mut changes, gap_tolerance);
            // Bounded associative dimensions (R58): a real write that edits,
            // moves, stretches, grips or deletes an associated dimension's
            // source CIRCLE/ARC appends the rebuilt or degraded dimension row
            // to this same batch, so the update lands in one revision /
            // ChangeSet (and one undo step by construction).
            super::super::dimension_rebind::append_dimension_updates(self, &mut changes);
        }

        // Phase 1a: entity identity + the layer-lock chokepoint. The lock rule
        // runs first so a locked member refuses before the block batch is
        // inspected (and nothing has mutated either way).
        let mut seen_entities = BTreeSet::new();
        for (id, change) in &changes {
            if !seen_entities.insert(*id) {
                return Err(CadError::Invariant(format!(
                    "transaction {transaction:?} modifies entity {id:?} twice"
                )));
            }
            self.ensure_change_allowed_on_locked_layer(*id, change.as_ref())?;
        }

        // Phase 1a': display-state targets and their block/visibility references.
        // A state may only be applied to an entity the batch inserts or that
        // already exists, and never to one the same batch deletes — the display
        // write would outlive the row it belongs to. Every block/state reference
        // the state names must also resolve in the **post-batch** block table
        // (the same view delete-safety uses), so a hand-made or history-replayed
        // state is refused instead of being partially applied.
        let mut seen_display = BTreeSet::new();
        for (id, state) in display {
            if !seen_display.insert(*id) {
                return Err(CadError::Invariant(format!(
                    "transaction {transaction:?} modifies entity {id:?} display state twice"
                )));
            }
            match changes.iter().find(|(changed, _)| changed == id) {
                Some((_, None)) => {
                    return Err(CadError::Invariant(format!(
                        "entity {id:?} cannot be deleted and have its display state replaced in \
                         one transaction"
                    )));
                }
                Some((_, Some(_))) => {}
                None if self.entities.contains_key(id) => {}
                None => {
                    return Err(CadError::Invariant(format!("entity {id:?} does not exist")));
                }
            }
            validate_display_state_blocks(self, block_changes, *id, state)?;
        }

        // Phase 1a'': BIM element rows. A create/replace must name an entity
        // that exists **after** this batch (an inserted row or one already
        // stored); a delete must name a row that exists now. Both rules keep
        // the side table consistent with the entity table in either direction,
        // which is what makes a create+delete pair in one undo step legal.
        let mut seen_bim = BTreeSet::new();
        for (id, element) in bim_changes {
            if !seen_bim.insert(*id) {
                return Err(CadError::Invariant(format!(
                    "transaction {transaction:?} modifies entity {id:?} BIM data twice"
                )));
            }
            let exists_after = match changes.iter().find(|(changed, _)| changed == id) {
                Some((_, Some(_))) => true,
                Some((_, None)) => false,
                None => self.entities.contains_key(id),
            };
            match element {
                Some(element) => {
                    if !exists_after {
                        return Err(CadError::InvalidInput(format!(
                            "{}: entity {} has no row in this batch and does not exist, so no \
                             `bim` block can be attached",
                            crate::bim::BIM_DANGLING_REFERENCE,
                            id.0
                        )));
                    }
                    validate_bim_element(element).map_err(|error| {
                        CadError::InvalidInput(format!("{}: {error}", crate::bim::BIM_INVALID))
                    })?;
                }
                None => {
                    if !self.bim_elements.contains_key(id) {
                        return Err(CadError::InvalidInput(format!(
                            "{}: entity {} has no `bim` block to remove",
                            crate::bim::BIM_INVALID,
                            id.0
                        )));
                    }
                }
            }
        }

        // Phase 1b: the layer batch, then the block batch (shape, names,
        // membership, deletes).
        //
        // The post-batch entity view exists only for this validation: building it
        // clones every non-batch row into a `Vec` and sorts the **whole resident
        // scene** by `draw_order` (plus the batch map allocation). A normal
        // entity-only edit has no block or layer rows at all, so the view is not
        // built and the pass is skipped instead of paying a scene-sized
        // `O(N log N)` cost per commit. Phase 1c (`validate_entity_in`) is
        // unaffected and still runs for every batch with empty staged sets.
        //
        // The layer batch is validated before the entity batch so the staged
        // layer ids it returns are available to `validate_entity_in`: an undo
        // record that restores a layer and its entities must be expressible in
        // one revision.
        let (staged_layers, staged_blocks, staged_layouts) =
            if block_changes.is_empty() && layer_changes.is_empty() && layout_changes.is_empty() {
                (BTreeSet::new(), BTreeSet::new(), BTreeSet::new())
            } else {
                let batch: BTreeMap<EntityId, Option<&DbEntity>> = changes
                    .iter()
                    .map(|(id, change)| (*id, change.as_ref()))
                    .collect();
                let post_batch = post_batch_entities(self, &batch);
                let staged_layers = if layer_changes.is_empty() {
                    BTreeSet::new()
                } else {
                    validate_layer_batch(
                        self,
                        layer_changes,
                        &post_batch,
                        geometry_check == EntityGeometryCheck::RestoreStored,
                    )?
                };
                let staged_blocks = if block_changes.is_empty() {
                    BTreeSet::new()
                } else {
                    validate_block_batch(self, block_changes, &post_batch)?
                };
                // The layout batch validates against the same post-batch entity
                // view: deleting a layout after moving/removing its last paper
                // entity in this record is legal, while a surviving reference is
                // still refused.
                let staged_layouts = if layout_changes.is_empty() {
                    BTreeSet::new()
                } else {
                    validate_layout_batch(self, layout_changes, |layout| {
                        post_batch
                            .iter()
                            .filter(|entity| entity.space == SpaceId::Paper(layout))
                            .count()
                    })?
                };
                (staged_layers, staged_blocks, staged_layouts)
            };
        // Viewport frame links are validated against the **post-batch** entity
        // view even when no layout row changes: deleting a linked frame without
        // also removing (or re-pointing) its viewport row would leave a dangling
        // link, and adding a frame entity in the same batch as its layout row
        // must be accepted. The lookup stages inserts and deletes over the
        // current table without cloning the scene.
        {
            let entity_lookup =
                |id: EntityId| match changes.iter().find(|(changed, _)| *changed == id) {
                    Some((_, Some(entity))) => {
                        Some((entity.object.type_key.clone(), entity.space.clone()))
                    }
                    Some((_, None)) => None,
                    None => self
                        .entities
                        .get(&id)
                        .map(|entity| (entity.object.type_key.clone(), entity.space.clone())),
                };
            crate::drawing::validate_viewport_frames_after_batch(
                self,
                layout_changes,
                &entity_lookup,
            )?;
        }

        // Phase 1c: entity rows, with the same batch's block, layer **and
        // layout** ids staged as valid references (`SpaceId::Block(new)`,
        // `Insert { block: new }`, `layer: new` and `SpaceId::Paper(new)`).
        //
        // `geometry_check` decides the only difference between a new write and a
        // history replay: a new write must pass `validate_geometry`, while a
        // replayed row is restored byte-for-byte (the database already held it;
        // see the module docs). Identity and every reference check below are
        // unchanged in both modes.
        for (id, change) in &changes {
            match change {
                Some(entity) => validate_entity_in(
                    self,
                    *id,
                    entity,
                    &staged_blocks,
                    &staged_layers,
                    &staged_layouts,
                    geometry_check,
                )?,
                None => {
                    if !self.entities.contains_key(id) {
                        return Err(CadError::Invariant(format!("entity {id:?} does not exist")));
                    }
                    // P2/P3 rows still naming this element refuse the delete
                    // before anything mutates (no cascade rule exists).
                    self.ensure_delete_allowed(*id)?;
                }
            }
        }

        // Phase 1b': the style tables (name uniqueness, deletes and references).
        // They are independent of entity identity; validating here keeps the
        // whole batch all-or-nothing.
        if !style_changes.is_empty() {
            // The batch validators live in `style_edit` and are reused by the
            // public entry, so this path cannot drift from it.
            self.validate_style_batches_for_combined(style_changes, &changes)?;
        }

        // Phase 1b'': the linetype batch (row existence, the default-name
        // protection, names and the final-set uniqueness). It has no entity
        // reference to validate: the mutation cascades every stored name
        // reference itself, so a rename can never leave a dangling one.
        if !linetype_changes.is_empty() {
            super::super::linetype_edit::validate_linetype_batch(
                self,
                linetype_changes,
                layer_changes,
                &changes,
            )?;
        }

        // Phase 1b''': the external-reference table batch. A row upsert must
        // name its own key and its provenance block must exist **after** the
        // batch (the same block view the block/entity validators use), and a
        // delete must name an existing row. The whole post-batch xref table is
        // then checked for dangling provenance blocks whenever the batch
        // touches blocks or xref rows, so a block delete that another reference
        // still points at is refused all-or-nothing (no ChangeSet, no revision).
        if !xref_changes.is_empty() || !block_changes.is_empty() {
            let block_exists_after = |id: BlockId| -> bool {
                match block_changes.iter().find(|(changed, _)| *changed == id) {
                    Some((_, Some(_))) => true,
                    Some((_, None)) => false,
                    None => self.blocks.contains_key(&id),
                }
            };
            if !xref_changes.is_empty() {
                let mut seen_xrefs = BTreeSet::new();
                for (name, change) in xref_changes {
                    if !seen_xrefs.insert(name.as_str()) {
                        return Err(CadError::Invariant(format!(
                            "transaction {transaction:?} modifies external reference {name:?} \
                             twice"
                        )));
                    }
                    if name.trim().is_empty() {
                        return Err(CadError::InvalidInput(
                            "xref.name_empty: an external-reference row cannot have an empty name"
                                .into(),
                        ));
                    }
                    match change {
                        Some(reference) => {
                            if reference.name != *name {
                                return Err(CadError::InvalidInput(format!(
                                    "xref.name_mismatch: row key {name:?} does not match the \
                                     reference name {:?}",
                                    reference.name
                                )));
                            }
                            if let Some(block) = reference.block {
                                if !block_exists_after(block) {
                                    return Err(CadError::InvalidInput(format!(
                                        "xref.block_missing: external reference '{name}' names \
                                         block {} which does not exist after this batch",
                                        block.0
                                    )));
                                }
                            }
                        }
                        None => {
                            if !self.external_references.contains_key(name) {
                                return Err(CadError::InvalidInput(format!(
                                    "xref.detach_unknown: cannot delete external-reference row \
                                     '{name}'; it does not exist"
                                )));
                            }
                        }
                    }
                }
            }
            // The final table must have no dangling provenance block. This also
            // runs for a block-only batch (for example a block purge/replay):
            // deleting a block an external reference still names is refused
            // before any mutation.
            for (name, reference) in self.external_references.iter() {
                let final_row = match xref_changes.iter().find(|(changed, _)| changed == name) {
                    Some((_, change)) => change.as_ref(),
                    None => Some(reference),
                };
                let Some(final_reference) = final_row else {
                    continue;
                };
                if let Some(block) = final_reference.block {
                    if !block_exists_after(block) {
                        return Err(CadError::InvalidInput(format!(
                            "xref.block_missing: external reference '{name}' would keep a \
                             dangling provenance block {} after this batch",
                            block.0
                        )));
                    }
                }
            }
        }

        // Phase 1d: the insert-only bounds fast path.
        //
        // Insertion is monotone, so a batch that only adds model-space rows can
        // extend the revision-tagged bounds memo exactly, without re-scanning the
        // scene. `None` means "not this shape" (update, delete, block rows,
        // display states, non-model space, or an already-stale memo): the memo
        // then stays invalid and the next `bounds()` recomputes. Computed before
        // the mutation because it needs the batch's rows; the block table it
        // expands against is unchanged by this path.
        let incremental_bounds =
            if block_changes.is_empty() && display.is_empty() && xref_changes.is_empty() {
                self.insert_only_bounds(before, &changes)
            } else {
                None
            };

        // Phase 1e: the dirty scope of this batch, read **before** the first
        // mutation (a moved entity needs its stored shard as well as its new
        // one). See `scope::DrawingDatabase::combined_change_scope`.
        let watermarks_before = self.identity_watermarks();
        let mut scope = self.combined_change_scope(
            block_changes,
            &changes,
            layer_changes,
            layout_changes,
            style_changes,
            linetype_changes,
        );
        if !xref_changes.is_empty() {
            scope.table(crate::scope::TableKind::ExternalReferences);
        }

        // Phase 2: mutate. The batch is known-valid; keep the caller's order.
        let mut ordered = Vec::with_capacity(changes.len());

        // 2a-pre: style-table upserts. They do not affect entity identity, but
        // they are applied before the entity batch so a record that restores a
        // style and a text row in one revision never exposes a dangling style
        // name in between.
        self.install_style_batches(style_changes);

        // 2a-pre-2: linetype-table upserts, with their name cascade. The cascade
        // rewrites the stored layer/entity name references in this same mutation
        // (see `drawing::linetype_edit`); the ids it retargeted are announced as
        // `STYLE` updates below, once the entity batch and display states exist.
        let linetype_touched = self.install_linetype_batch(linetype_changes);

        // 2a: layout creates/updates **first**, so an entity restored in the
        // same record already has its layout row when it lands.
        for (id, change) in layout_changes {
            if let Some(row) = change {
                self.install_layout_row(*id, row);
            }
        }

        // 2b: layer creates/updates next, so an entity restored in the same
        // record already has its layer row (and the derived `visible` flag) when
        // it lands.
        for (id, change) in layer_changes {
            if let Some(row) = change {
                self.install_layer_row(*id, row);
            }
        }

        // 2c: block creates/updates next, so a member can attach to its row.
        for (id, change) in block_changes {
            if let Some(row) = change {
                self.install_block_row(*id, row);
                self.bump_block_allocator(*id);
            }
        }

        // 2d: the entity batch (the existing membership attach/detach).
        for (id, change) in changes {
            match change {
                Some(entity) => {
                    let mask = match self.entities.get(&id) {
                        Some(previous) => ChangeMask::for_entity_update(previous, &entity),
                        None => ChangeMask::GEOMETRY.union(ChangeMask::STYLE),
                    };
                    let existed = self.entities.contains_key(&id);
                    if self
                        .entities
                        .get(&id)
                        .is_some_and(|previous| previous.space != entity.space)
                    {
                        self.detach_block_membership(id);
                    }
                    self.entities.insert(id, entity);
                    // Keep the allocator ahead of any explicitly supplied id so
                    // a later allocation can never collide.
                    self.next_entity_id = self.next_entity_id.max(id.0.saturating_add(1));
                    self.attach_block_membership(id);
                    if existed {
                        ordered.push(ObjectChange::Update(ObjectId(id.0), mask));
                    } else {
                        ordered.push(ObjectChange::Insert(ObjectId(id.0)));
                    }
                }
                None => {
                    self.remove_entity(id);
                    ordered.push(ObjectChange::Delete(ObjectId(id.0)));
                }
            }
        }

        // 2d-2: BIM element rows, once every entity row they describe exists.
        // A create/replace writes the optional `bim` block; a delete removes
        // it. The row lives in the element's own shard, so the id is announced
        // as a METADATA update (a no-op for an entity the batch already
        // inserted: the Insert change above already dirties the shard).
        for (id, element) in bim_changes {
            match element {
                Some(element) => {
                    self.bim_elements.insert(*id, element.clone());
                }
                None => {
                    self.bim_elements.remove(id);
                }
            }
            match ordered.iter_mut().find(
                |change| matches!(change, ObjectChange::Update(object, _) if object.0 == id.0),
            ) {
                Some(ObjectChange::Update(_, mask)) => *mask = mask.union(ChangeMask::METADATA),
                Some(ObjectChange::Insert(_)) => {}
                _ => ordered.push(ObjectChange::Update(ObjectId(id.0), ChangeMask::METADATA)),
            }
            if let Some(entity) = self.entities.get(id) {
                scope.element(&entity.space, id.0);
            }
        }

        // 2e: display states, once the entity rows they belong to exist. Applied
        // through the crate's single display writer, which also clears the
        // revision-keyed bounds cache (membership changes the extent).
        for (id, state) in display {
            self.restore_entity_display_state(*id, state);
            match ordered.iter_mut().find(
                |change| matches!(change, ObjectChange::Update(object, _) if object.0 == id.0),
            ) {
                Some(ObjectChange::Update(_, mask)) => *mask = mask.union(ChangeMask::STYLE),
                _ => ordered.push(ObjectChange::Update(ObjectId(id.0), ChangeMask::STYLE)),
            }
        }

        // 2e-2: the entities the linetype cascade retargeted are style changes
        // too. Their row did not change, so the batch has no `Update` for them
        // unless one was staged; announce each exactly once. Their **element
        // payload** (the render attributes) did change, so the shard is dirty.
        for id in &linetype_touched {
            match ordered.iter_mut().find(
                |change| matches!(change, ObjectChange::Update(object, _) if object.0 == id.0),
            ) {
                Some(ObjectChange::Update(_, mask)) => *mask = mask.union(ChangeMask::STYLE),
                _ => ordered.push(ObjectChange::Update(ObjectId(id.0), ChangeMask::STYLE)),
            }
            if let Some(entity) = self.entities.get(id) {
                scope.element(&entity.space, id.0);
            }
        }

        // 2f: block deletes, once nothing references them any more.
        for (id, change) in block_changes {
            if change.is_none() {
                self.blocks.remove(id);
                self.block_metadata.remove(id);
                self.block_dynamic_parameters.remove(id);
                self.block_name_order.retain(|(_, existing)| existing != id);
                self.bump_block_allocator(*id);
            }
        }

        // 2g: layer deletes next, once the same batch's entity deletes have
        // removed every reference (delete safety was checked against the
        // post-batch entity view, so this order is what makes it true).
        for (id, change) in layer_changes {
            if change.is_none() {
                self.layers.remove(id);
                // The attributes row is keyed by layer id and must not outlive
                // its layer (see `delete_layer`).
                self.layer_attributes.remove(id);
                self.next_layer_id = self.next_layer_id.max(id.0.saturating_add(1));
            }
        }

        // 2h: layout deletes **last**, after the entity deletes above (and any
        // entity still in `SpaceId::Paper(id)` was refused in phase 1b). The
        // plot settings row is removed with its layout, exactly like
        // `delete_layout`.
        for (id, change) in layout_changes {
            if change.is_none() {
                self.remove_layout_row(*id);
            }
        }

        // 2h-2: external-reference table rows last, after the structural rows
        // they describe. The batch was validated against the post-batch block
        // view, so a deleted xref row and its deleted block land together.
        for (name, change) in xref_changes {
            match change {
                Some(reference) => {
                    self.external_references
                        .insert(name.clone(), reference.clone());
                }
                None => {
                    self.external_references.remove(name);
                }
            }
        }

        // The revision bump keeps the model-space bounds memo exact for the
        // insert-only shape (Phase 1d) instead of leaving it stale. Layer and
        // layout edits are not geometry changes, but they raise the revision, so
        // the memo is invalidated explicitly (the same defensive rule
        // `layer_edit`/`layout_edit` use).
        // 2i: style-table deletes last, after every upsert above (a rename is one
        // update, never delete+create, so this order only matters for a batch
        // that frees a name and stages it in the same table).
        self.remove_style_batches(style_changes);

        let after = Revision(before.0 + 1);
        self.revision = after;
        if !layer_changes.is_empty()
            || !layout_changes.is_empty()
            || !style_changes.is_empty()
            || !linetype_changes.is_empty()
            || !xref_changes.is_empty()
        {
            self.invalidate_bounds_cache();
        }
        if let Some(bounds) = incremental_bounds {
            self.store_insert_only_bounds(after, bounds);
        }
        // A display state lives in the element payload, so the row's shard must
        // be rewritten even when the caller staged no entity row for it.
        for (id, _) in display {
            if let Some(entity) = self.entities.get(id) {
                scope.element(&entity.space, id.0);
            }
        }
        // Safety net for ids supplied explicitly at or above the stored
        // watermark (a replayed higher id). A new row already set `header`, so
        // this only catches values the allocators moved without a new row.
        if watermarks_before != self.identity_watermarks() {
            scope.header();
        }
        Ok(ChangeSet {
            database: self.id,
            before,
            after,
            transaction,
            reason: reason.to_string(),
            changes: ordered,
            scope,
        })
    }
}
