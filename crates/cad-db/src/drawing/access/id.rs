#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabase {
    pub fn id(&self) -> DatabaseId {
        self.id
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    /// The source drawing's declared text code page, if it declared one.
    ///
    /// `None` means the drawing did not declare a code page; callers must treat
    /// the text locale as unknown (the platform maps it to its Latin default),
    /// never as an implied Chinese/Japanese/Korean page.
    pub fn code_page(&self) -> Option<&str> {
        self.code_page.as_deref()
    }

    /// Content identity used to decide whether a render/scene cache is stale.
    ///
    /// A bare `DatabaseId` is not enough: hosts may reuse the same id for a
    /// different drawing, which would leave old GPU batches on screen (audit
    /// B04). The identity therefore mixes the id, revision, structural counts
    /// and the database's construction nonce.
    ///
    /// This is **O(1)**: it reads no geometry and, in particular, does not
    /// consult [`Self::bounds`]. Bounds change on every edit, so including them
    /// forced a full model-space rescan per edit just to compare identities; the
    /// nonce distinguishes drawings without touching content.
    pub fn scene_identity(&self) -> SceneIdentity {
        SceneIdentity {
            database: self.id,
            revision: self.revision,
            entities: self.entities.len() as u64,
            layers: self.layers.len() as u64,
            construction_nonce: self.construction_nonce,
        }
    }

    pub fn entity(&self, id: EntityId) -> Option<&DbEntity> {
        self.entities.get(&id)
    }

    /// Display attributes the importer resolved for an entity.
    ///
    /// Missing entries mean "fully opaque analytic geometry", so a database
    /// built without an importer (tests, hand-built fixtures) keeps working.
    pub fn entity_render_attributes(&self, id: EntityId) -> EntityRenderAttributes {
        self.render_attributes.get(&id).cloned().unwrap_or_default()
    }

    /// Dynamic-visibility membership of `id`, captured before a delete so a
    /// later undo can restore it.
    pub fn entity_visibility_membership(&self, id: EntityId) -> VisibilityMembership {
        let mut membership = VisibilityMembership::default();
        for definition in self.blocks.values() {
            if definition.entities.contains(&id) {
                membership.blocks.push(definition.id);
            }
            if let Some(visibility) = definition.dynamic_visibility.as_ref() {
                let member = visibility.member_entities.contains(&id);
                let states: Vec<String> = visibility
                    .states
                    .iter()
                    .filter(|state| state.entities.contains(&id))
                    .map(|state| state.name.clone())
                    .collect();
                if member || !states.is_empty() {
                    membership.visibility.push(VisibilityStateMembership {
                        block: definition.id,
                        member,
                        states,
                    });
                }
            }
        }
        membership
    }

    /// Capture the full display state (render attributes + dynamic-visibility
    /// membership) of `id`.
    ///
    /// An undo of a delete re-inserts the [`DbEntity`] but the delete pruned
    /// these side structures, so the caller must snapshot and restore them.
    pub fn entity_display_state(&self, id: EntityId) -> EntityDisplayState {
        EntityDisplayState {
            attributes: self.entity_render_attributes(id),
            visibility: self.entity_visibility_membership(id),
            construct_line: self.entity_construct_lines.get(&id).cloned(),
        }
    }

    /// The retained true semantics of an `AcDbXline` / `AcDbRay` entity, if it
    /// has one.
    ///
    /// `None` means "no construct record": the row is an ordinary finite line
    /// (or an old archive entry). The display/pick geometry is always the
    /// entity row's finite [`SemanticGeometry::Line`](cad_domain::SemanticGeometry);
    /// this record is the source definition used by export and transforms.
    pub fn entity_construct_line(&self, id: EntityId) -> Option<&cad_domain::ConstructLine> {
        self.entity_construct_lines.get(&id)
    }

    /// Restore a display state captured by [`Self::entity_display_state`].
    ///
    /// `pub(crate)`: display state belongs to the drawing, so it may only be
    /// written by the crate's validated write path
    /// ([`Self::apply_drawing_changes_with_blocks_and_display`]) in the **same**
    /// revision and [`ChangeSet`](crate::ChangeSet) as the entity row. An app
    /// crate can no longer apply it after a commit, which used to change the
    /// drawing while publishing nothing.
    ///
    /// Infallible: it writes the same map/vector entries the delete removed, so
    /// a re-inserted entity again carries its resolved colour/linetype/lineweight
    /// and its dynamic-visibility membership.
    pub(crate) fn restore_entity_display_state(
        &mut self,
        id: EntityId,
        state: &EntityDisplayState,
    ) {
        self.apply_entity_display_state(id, state);
    }

    /// The single place that writes both halves of an [`EntityDisplayState`]:
    /// the per-entity render attributes **and** its block/visibility membership
    /// (including the governed `member_entities` list and every named state's
    /// `entities` list).
    ///
    /// Only additive: an entry is pushed when it is missing, so applying a state
    /// whose membership was already present is a no-op for the lists. The
    /// revision-keyed bounds cache is cleared here because membership changes the
    /// model-space extent; the write path raises the revision in the same batch.
    ///
    /// Private: [`Self::restore_entity_display_state`] is the only caller, and
    /// that wrapper is `pub(crate)`, so nothing in an app crate can reach the
    /// write at all.
    fn apply_entity_display_state(&mut self, id: EntityId, state: &EntityDisplayState) {
        self.invalidate_bounds_cache();
        self.render_attributes.insert(id, state.attributes.clone());
        // Additive: a state without a construct record leaves an existing
        // record untouched, so a colour/linetype update never erases the
        // retained `XLINE`/`RAY` semantics. Removal is `remove_entity`'s job;
        // restore (undo/redo) carries `Some(record)`.
        if let Some(construct) = &state.construct_line {
            self.entity_construct_lines.insert(id, construct.clone());
        }
        for block in &state.visibility.blocks {
            if let Some(definition) = self.blocks.get_mut(block) {
                if !definition.entities.contains(&id) {
                    definition.entities.push(id);
                }
            }
        }
        for placement in &state.visibility.visibility {
            if let Some(definition) = self.blocks.get_mut(&placement.block) {
                if let Some(visibility) = definition.dynamic_visibility.as_mut() {
                    if placement.member && !visibility.member_entities.contains(&id) {
                        visibility.member_entities.push(id);
                    }
                    for state_entry in &mut visibility.states {
                        if placement.states.contains(&state_entry.name)
                            && !state_entry.entities.contains(&id)
                        {
                            state_entry.entities.push(id);
                        }
                    }
                }
            }
        }
    }

    pub fn entities(&self) -> impl Iterator<Item = &DbEntity> {
        self.entities.values()
    }

    /// Every entity in reverse id order, for `ORDER BY id DESC` fast paths.
    pub fn entities_rev(&self) -> impl Iterator<Item = &DbEntity> {
        self.entities.values().rev()
    }

    pub fn entity_count(&self) -> usize {
        self.entities.len()
    }

    /// Every document-owned base-colour texture, in key order (ADR-0038 D3).
    ///
    /// The bytes belong to the document, not to a file reference: a mesh's
    /// `texture` names one of these keys and nothing outside the database is
    /// consulted to resolve it.
    pub fn textures(&self) -> impl Iterator<Item = (&str, &Arc<[u8]>)> {
        self.textures
            .iter()
            .map(|(key, bytes)| (key.as_str(), bytes))
    }

    /// The bytes of one texture, or `None` when this document does not carry it.
    ///
    /// `None` is the honest "not in this document" answer — never an empty or
    /// placeholder image — so a renderer can report the missing asset instead of
    /// sampling something invented.
    pub fn texture(&self, key: &str) -> Option<&Arc<[u8]>> {
        self.textures.get(key)
    }

    /// Every bundled external resource, in `(kind, key)` order (ADR-0040 D5).
    ///
    /// The bytes belong to the document: a font, an `IMAGE` raster or an xref
    /// source resolves from here first (ADR-0040 D9), never from a host path.
    pub fn resources(&self) -> impl Iterator<Item = (BundledKind, &str, &Arc<[u8]>)> {
        self.resources
            .iter()
            .map(|((kind, key), bytes)| (*kind, key.as_str(), bytes))
    }

    /// The bytes of one bundled resource, or `None` when this document does not
    /// carry it.
    pub fn resource(&self, kind: BundledKind, key: &str) -> Option<&Arc<[u8]>> {
        self.resources.get(&(kind, key.to_string()))
    }

    /// The logical name a bundled resource is referenced by (ADR-0040 D4).
    pub fn resource_name(&self, kind: BundledKind, key: &str) -> Option<&str> {
        self.resource_names
            .get(&(kind, key.to_string()))
            .map(String::as_str)
    }

    /// The `(kind, key)` a logical resource name resolves to (ADR-0040 D9).
    ///
    /// A linear scan over the document's resources: the table is small (tens of
    /// entries), and keeping a reverse index in sync with two maps that can be
    /// dropped independently would be the more expensive choice. `None` means
    /// "this document does not embed that name", which a resolver must report
    /// (`resource.unavailable`) rather than guess a path from.
    pub fn resource_key_for_name(&self, kind: BundledKind, name: &str) -> Option<&str> {
        self.resource_names
            .iter()
            .find(|((existing_kind, _), existing_name)| {
                *existing_kind == kind && existing_name.as_str() == name
            })
            .map(|((_, key), _)| key.as_str())
    }

    /// The collection-time source path of a bundled resource, when one was
    /// recorded (ADR-0040 D4: diagnostics only).
    pub fn resource_source(&self, kind: BundledKind, key: &str) -> Option<&str> {
        self.resource_sources
            .get(&(kind, key.to_string()))
            .and_then(|source| source.as_deref())
    }

    /// Whether this document embeds external resources (ADR-0040 D3).
    pub fn embed_resources(&self) -> bool {
        self.embed_resources
    }

    /// The interface domain this document names (ADR-0053 D2), if any.
    pub fn application_domain(&self) -> Option<ApplicationDomain> {
        self.application_domain
    }

    /// The domain the chrome must render for this document.
    ///
    /// A named value wins verbatim. An unnamed document is derived
    /// conservatively: BIM data implies the BIM profile (the only other
    /// fully-modelled one), everything else is two-dimensional drafting. This is
    /// a display default, not a claim that the document was imported from a DWG.
    pub fn effective_application_domain(&self) -> ApplicationDomain {
        self.application_domain
            .unwrap_or_else(|| self.derived_application_domain())
    }

    /// The conservative interface domain implied by the drawing's own content.
    ///
    /// Used when the live document slot names no domain. This is a display
    /// default, not a claim that the document came from a particular connector.
    pub fn derived_application_domain(&self) -> ApplicationDomain {
        if !self.bim_elements.is_empty() || !self.bim_definitions.is_empty() {
            ApplicationDomain::Bim
        } else {
            ApplicationDomain::Cad2d
        }
    }

    pub fn layer(&self, id: LayerId) -> Option<&Layer> {
        self.layers.get(&id)
    }

    pub fn layers(&self) -> impl Iterator<Item = &Layer> {
        self.layers.values()
    }

    /// Resolved attributes of a layer table row.
    ///
    /// Missing entries resolve to [`LayerAttributes::default`] — on, thawed,
    /// unlocked, plottable, ACI 7 white, `Continuous`, ByLayer weight, opaque —
    /// so a hand-built database (tests, fixtures, imported drawings that carried
    /// no layer attributes) keeps working without a migration. Mirroring
    /// [`Self::entity_render_attributes`], the value is cloned rather than
    /// borrowed so callers do not hold a borrow of the database.
    pub fn layer_attributes(&self, id: LayerId) -> LayerAttributes {
        self.layer_attributes.get(&id).cloned().unwrap_or_default()
    }

    /// Borrowing variant of [`Self::layer_attributes`], for callers that only
    /// need to read one field (the exporter loops the whole table).
    ///
    /// `None` when this database has no recorded attributes for `id`; the caller
    /// then uses `LayerAttributes::default()` semantics explicitly rather than
    /// receiving a silently fabricated row.
    pub fn layer_attributes_ref(&self, id: LayerId) -> Option<&LayerAttributes> {
        self.layer_attributes.get(&id)
    }

    pub fn block(&self, id: BlockId) -> Option<&BlockDefinition> {
        self.blocks.get(&id)
    }

    /// The dynamic-block visibility descriptor of a block, if it has one.
    pub fn block_dynamic_visibility(&self, id: BlockId) -> Option<&DynamicBlockVisibility> {
        self.blocks.get(&id)?.dynamic_visibility.as_ref()
    }

    /// The read-only dynamic-block parameter descriptors of a block, if any
    /// were projected at import time.
    ///
    /// `None` for an ordinary block and for a dynamic block whose only
    /// parameter is visibility (that descriptor stays in
    /// [`Self::block_dynamic_visibility`]). The slice is in source order; it is
    /// informational and never drives geometry, selection or actions.
    pub fn block_dynamic_parameters(&self, id: BlockId) -> Option<&[DynamicBlockParameter]> {
        // The block must still exist: a removed block's side-table entry is
        // never exposed as if the definition were still addressable.
        self.blocks.get(&id)?;
        self.block_dynamic_parameters.get(&id).map(Vec::as_slice)
    }

    /// The read-only dynamic-block parameter values of one `INSERT` reference,
    /// if any were projected at import time.
    ///
    /// `None` for an ordinary block reference and for a dynamic reference whose
    /// source exposed no scalar property state. The slice is in source order;
    /// it is informational and never drives geometry, selection or actions.
    pub fn entity_dynamic_parameters(&self, id: EntityId) -> Option<&[DynamicBlockParameter]> {
        // The entity must still exist: a deleted reference's side-table entry
        // is never exposed as if the row were still addressable.
        self.entities.get(&id)?;
        self.entity_dynamic_parameters.get(&id).map(Vec::as_slice)
    }

    /// Whether an entity is effectively hidden for display.
    ///
    /// Two independent reasons:
    ///
    /// 1. The source baked it `invisible` (`EntityCommon::invisible`), recorded
    ///    in `hidden_entities`.
    /// 2. The entity is an `INSERT` whose target block belongs to an external
    ///    reference whose recorded status is **not loaded**. An unloaded (or
    ///    otherwise non-loaded) reference keeps its row, block definitions and
    ///    members, but its instances are not displayed as if the content were
    ///    loaded. `-XREF UNLOAD` therefore needs no entity rewrite: changing
    ///    the row status to `unloaded` hides the instances, and undo/reopen
    ///    restore the display through the same rule.
    ///
    /// This is the authoritative display predicate for top-level model/paper
    /// space entities; display and plot callers must skip such an entity.
    /// Block members are judged by [`Self::block_member_visible`] instead,
    /// because a resolved visibility state may override the baked flag (the
    /// non-loaded-reference rule still applies to a member `INSERT`).
    ///
    /// Picking/selection deliberately does **not** consult this: a hidden
    /// entity keeps the pre-existing trade-off of remaining selectable.
    pub fn entity_hidden(&self, id: EntityId) -> bool {
        if self.hidden_entities.contains(&id) {
            return true;
        }
        let Some(entity) = self.entities.get(&id) else {
            return false;
        };
        let SemanticGeometry::Insert { block, .. } = &entity.geometry else {
            return false;
        };
        self.external_reference_for_block(*block)
            .is_some_and(|reference| !reference.status.is_loaded())
    }

    /// Whether `member` of `block` is visible in the block's display state.
    ///
    /// Two authorities, in priority order:
    ///
    /// 1. A **resolved** dynamic-visibility active state: the state's entity set
    ///    decides for governed members, so switching states keeps working (a
    ///    member hidden in the file but visible in the new state becomes visible).
    ///    A member outside the governed `member_entities` set follows rule 2.
    /// 2. The source file's baked `invisible` flags (`hidden_entities`). This is
    ///    real file data, not a guess: evaluated anonymous dynamic blocks keep the
    ///    unused states' geometry and flag it invisible, so drawing it stacks
    ///    hidden members on the visible ones. With no descriptor, or a descriptor
    ///    whose active state could not be resolved, the baked flags are the only
    ///    honest answer.
    pub(crate) fn block_member_visible(&self, block: BlockId, member: EntityId) -> bool {
        let hidden = self.entity_hidden(member);
        match self
            .blocks
            .get(&block)
            .and_then(|definition| definition.dynamic_visibility.as_ref())
        {
            Some(visibility) => match visibility.active_entities() {
                Some(state) => {
                    if visibility.member_entities.contains(&member) {
                        state.contains(&member)
                    } else {
                        !hidden
                    }
                }
                None => !hidden,
            },
            None => !hidden,
        }
    }

    /// Member entities the block's active visibility state makes visible.
    ///
    /// `None` when the block carries no visibility descriptor. When a
    /// descriptor exists but its active state is unknown, the source file's
    /// baked `invisible` flags decide instead (see
    /// [`Self::block_member_visible`]); a block without such flags still returns
    /// every member, so an unresolved state never hides geometry on a guess.
    pub fn block_visible_entities(&self, id: BlockId) -> Option<Vec<EntityId>> {
        let block = self.blocks.get(&id)?;
        block.dynamic_visibility.as_ref()?;
        let visible: Vec<EntityId> = block
            .entities
            .iter()
            .copied()
            .filter(|e| self.block_member_visible(id, *e))
            .collect();
        Some(visible)
    }

    pub fn blocks(&self) -> impl Iterator<Item = &BlockDefinition> {
        self.blocks.values()
    }

    /// The stored name/base-point metadata of a block, when it has any.
    ///
    /// `None` means the block is unnamed (or was built without the importer's
    /// metadata): callers must not invent a zero base point.
    pub fn block_metadata(&self, id: BlockId) -> Option<&BlockMetadata> {
        self.block_metadata.get(&id)
    }

    /// Resolve a block definition by the DWG object handle it was imported from.
    ///
    /// This is what a vendor derived representation uses: the plugin sees only
    /// the handle stored in the TCH object, never the block table name. `None`
    /// means the handle names no imported block; callers must report that
    /// instead of expanding an empty block.
    pub fn block_by_source_handle(&self, handle: u64) -> Option<BlockId> {
        self.block_source_handles.get(&handle).copied()
    }

    /// The registered table name of a block, when it has one.
    pub fn block_name(&self, id: BlockId) -> Option<&str> {
        self.block_metadata(id)
            .map(|metadata| metadata.name.as_str())
    }

    /// The insertion base point of a block, when it has metadata.
    pub fn block_base_point(&self, id: BlockId) -> Option<Point3> {
        self.block_metadata(id).map(|metadata| metadata.base_point)
    }

    /// Every block that has metadata, with its id.
    pub fn block_metadata_entries(&self) -> impl Iterator<Item = (BlockId, &BlockMetadata)> {
        self.block_metadata
            .iter()
            .map(|(id, metadata)| (*id, metadata))
    }

    /// External-reference metadata, in xref-name order.
    ///
    /// Empty for a drawing with no xrefs. The rows start as import provenance;
    /// `-XREF DETACH` and `-XREF UNLOAD` update them through the combined
    /// drawing-changes path (one revision / one ChangeSet per command).
    pub fn external_references(&self) -> impl Iterator<Item = &ExternalReference> {
        self.external_references.values()
    }
}
