#![allow(unused_imports, unused_macros)]
use super::*;

impl<'a> ImporterBuilder<'a> {
    pub(crate) fn read_entities(&mut self) -> CadResult<()> {
        let total = self.entity_total_expected();
        // Report in bounded batches so a large drawing streams progress without
        // one tick per entity (and without pretending the count is finer than it
        // is). Cancellation is polled at each batch boundary.
        let batch = ENTITY_PROGRESS_BATCH;
        let mut since_report = 0usize;
        // Every imported entity the source flagged `invisible`, across block
        // members and top-level model/paper-space rows. Written to the database
        // once, after all rows exist, so the builder can validate the whole set.
        let mut hidden_entities: Vec<EntityId> = Vec::new();

        // Block definitions first, so model-space INSERTs can resolve the
        // display status of the block they reference (audit B15/B20).
        for block in self.acad.block_records.iter() {
            if is_space_block_name(&block.name) {
                continue;
            }
            let Some(id) = self.block_ids.get(&block.name).copied() else {
                continue;
            };
            let mut entity_ids = Vec::new();
            // Source handle value -> entity id, and -> actual visible flag, for
            // this block's members. Used to map the dynamic visibility
            // parameter's handles onto imported entities and to resolve the
            // active state from the members' `invisible` flags.
            let mut member_ids: BTreeMap<u64, EntityId> = BTreeMap::new();
            let mut member_visible: BTreeMap<u64, bool> = BTreeMap::new();
            for entity in self.acad.entities_in_block(&block.name) {
                if let EntityType::Insert(insert) = entity {
                    self.record_insert_dynamic_visibility(insert);
                    self.record_insert_dynamic_parameters(insert);
                }
                let handle_value = entity.common().handle.value();
                let visible = !entity.common().invisible;
                if let Some(e) = self.push_entity(entity, SpaceId::Block(id), self.model_layout) {
                    entity_ids.push(e);
                    member_ids.insert(handle_value, e);
                    member_visible.insert(handle_value, visible);
                    if let EntityType::Insert(insert) = entity {
                        self.record_instance_dynamic_parameters(insert, e);
                    }
                }
                since_report += 1;
                if since_report >= batch {
                    since_report = 0;
                    self.check_cancelled()?;
                    self.report_entities(total);
                }
            }
            self.check_cancelled()?;
            self.block_entities.insert(id, entity_ids.clone());
            self.builder.insert_block(BlockDefinition {
                id,
                entities: entity_ids,
                dynamic_visibility: None,
            })?;
            // The source file's `invisible` flag is the baked display state: it
            // is what a resolved active visibility state was derived from, and
            // the only honest answer when no state could be resolved (evaluated
            // anonymous blocks keep every state's geometry, flagging the unused
            // ones invisible). Collect the hidden member ids; the database write
            // happens once after every space has been walked.
            hidden_entities.extend(
                member_visible
                    .iter()
                    .filter(|(_, visible)| !**visible)
                    .filter_map(|(handle, _)| member_ids.get(handle).copied()),
            );
            // A parameter owned directly by this definition (no evaluated
            // representation object) resolves against this block's members.
            self.record_dynamic_visibility(block.handle, id, &member_ids, &member_visible);
            // Read-only scalar parameters (radial/diameter/angular/linear
            // constraints, numeric/point/lookup properties) project from the
            // same definition; visibility stays on its own path above.
            self.record_dynamic_parameters(block.handle, id, &block.name);
            self.block_member_ids.insert(id, member_ids);
            self.block_member_visible.insert(id, member_visible);
        }

        // Model space: the primary drawable set.
        let model_space = self.model_space_id();
        for entity in self.acad.model_space_entities() {
            if let EntityType::Insert(insert) = entity {
                self.record_insert_dynamic_visibility(insert);
                self.record_insert_dynamic_parameters(insert);
            }
            // The top-level `invisible` flag is baked display state too: a hidden
            // model-space entity must not be drawn, bounded or plotted.
            let invisible = entity.common().invisible;
            if let Some(id) = self.push_entity(entity, SpaceId::Model, model_space) {
                if invisible {
                    hidden_entities.push(id);
                }
                if let EntityType::Insert(insert) = entity {
                    self.record_instance_dynamic_parameters(insert, id);
                }
            }
            since_report += 1;
            if since_report >= batch {
                since_report = 0;
                self.check_cancelled()?;
                self.report_entities(total);
            }
        }
        // Paper space.
        for (name, layout) in self.layout_ids.clone() {
            for entity in self.acad.entities_in_block(&name) {
                if let EntityType::Insert(insert) = entity {
                    self.record_insert_dynamic_visibility(insert);
                    self.record_insert_dynamic_parameters(insert);
                }
                let invisible = entity.common().invisible;
                if let Some(id) = self.push_entity(entity, SpaceId::Paper(layout), layout) {
                    if invisible {
                        hidden_entities.push(id);
                    }
                    if let EntityType::Insert(insert) = entity {
                        self.record_instance_dynamic_parameters(insert, id);
                    }
                }
                since_report += 1;
                if since_report >= batch {
                    since_report = 0;
                    self.check_cancelled()?;
                    self.report_entities(total);
                }
            }
        }
        // One whole-set write now that every entity row exists; `finish()` then
        // validates that no collected id dangles.
        self.builder.set_hidden_entities(hidden_entities)?;
        // Final tick for the tail of the last batch (never a zero-work tick when
        // the drawing was empty: that boundary was already reported by `run`).
        if since_report > 0 {
            self.check_cancelled()?;
            self.report_entities(total);
        }
        Ok(())
    }

    /// Resolve each block's render status from its children, iterating to a
    /// fixpoint so nested INSERTs are accounted for. Cycles settle at
    /// `Unverified` instead of looping.
    pub(crate) fn resolve_block_status(&mut self) {
        // Xref blocks with no source-owned members still need a status: an
        // unresolved reference must weaken every INSERT that reaches it. The
        // set is deduplicated so an xref block with members is visited once.
        let ids: Vec<BlockId> = self
            .block_members
            .keys()
            .chain(self.xref_block_status.keys())
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        for _ in 0..=ids.len() {
            let mut changed = false;
            for id in &ids {
                let members = self.block_members.get(id).cloned().unwrap_or_default();
                // Seed from the xref's own terminal state before folding its
                // children. `Loaded` (and a normal block) starts at Verified;
                // every other xref status is an explicit loss.
                let mut status = match self.xref_block_status.get(id) {
                    Some(reference_status) if !reference_status.is_loaded() => {
                        xref_support_status(*reference_status)
                    }
                    _ => SupportStatus::Verified,
                };
                for member in &members {
                    // A member that references blocks inherits the weakest of
                    // its dependencies; a plain member uses its own status.
                    let child = if member.insert_blocks.is_empty() {
                        member.render
                    } else {
                        member
                            .insert_blocks
                            .iter()
                            .map(|block| {
                                self.block_status
                                    .get(block)
                                    .copied()
                                    .unwrap_or(SupportStatus::Unverified)
                            })
                            .fold(SupportStatus::Verified, weaker)
                    };
                    status = weaker(status, child);
                }
                if self.block_status.get(id).copied() != Some(status) {
                    self.block_status.insert(*id, status);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
    }

    pub(crate) fn model_space_id(&self) -> LayoutId {
        self.layout_ids
            .get("*Model_Space")
            .copied()
            .unwrap_or(self.model_layout)
    }

    /// Entities the builder is expected to walk, from the parsed document.
    ///
    /// Matches the walk in [`ImporterBuilder::read_entities`] (user blocks, then
    /// model space, then paper space). This is a *real* count from the parsed
    /// document, never a fabricated total; it excludes block/end markers only
    /// indirectly because they are skipped during the walk itself.
    pub(crate) fn entity_total_expected(&self) -> usize {
        let mut total = 0usize;
        for block in self.acad.block_records.iter() {
            if is_space_block_name(&block.name) {
                continue;
            }
            total += self.acad.entities_in_block(&block.name).count();
        }
        total += self.acad.model_space_entities().count();
        for block in self.acad.block_records.iter() {
            if is_paper_space_name(&block.name) {
                total += self.acad.entities_in_block(&block.name).count();
            }
        }
        total
    }
}
