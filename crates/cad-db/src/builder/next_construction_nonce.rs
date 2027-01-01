#![allow(unused_imports, unused_macros)]
use super::*;

/// Process-global source of [`DrawingDatabase::construction_nonce`].
///
/// Starts at 1 so `0` is never a real database identity. `Relaxed` is enough:
/// only uniqueness within one process is required, not ordering between
/// constructions. A `u64` wrap would require 2^64 constructions in one process.
pub(crate) static NEXT_CONSTRUCTION_NONCE: AtomicU64 = AtomicU64::new(1);
pub(crate) fn next_construction_nonce() -> u64 {
    NEXT_CONSTRUCTION_NONCE.fetch_add(1, Ordering::Relaxed)
}
/// The sanctioned way to construct a [`DrawingDatabase`].
///
/// [`Self::finish`] rejects dangling layer/block/layout references.
pub struct DrawingDatabaseBuilder {
    /// Crate-visible so `crate::bim` owns the BIM builder methods.
    pub(crate) database: DrawingDatabase,
    pub(crate) errors: Vec<String>,
    /// Persisted counters a load path supplied (`None` on the import path).
    pub(crate) seeded_counters: Option<IdCounters>,
}
impl DrawingDatabaseBuilder {
    pub fn new(id: DatabaseId) -> Self {
        Self {
            database: DrawingDatabase {
                id,
                revision: Revision(0),
                construction_nonce: next_construction_nonce(),
                entities: BTreeMap::new(),
                layers: BTreeMap::new(),
                blocks: BTreeMap::new(),
                block_metadata: BTreeMap::new(),
                block_name_order: Vec::new(),
                block_source_handles: BTreeMap::new(),
                block_dynamic_parameters: BTreeMap::new(),
                entity_dynamic_parameters: BTreeMap::new(),
                entity_construct_lines: BTreeMap::new(),
                hidden_entities: BTreeSet::new(),
                hatch_gap_tolerance: 0.0,
                layouts: BTreeMap::new(),
                styles: BTreeMap::new(),
                style_attributes: BTreeMap::new(),
                linetypes: BTreeMap::new(),
                linetype_scale: 1.0,
                max_act_viewports: crate::DEFAULT_MAX_ACT_VIEWPORTS,
                point_display_mode: 0,
                point_display_size: 0.0,
                plot_settings: BTreeMap::new(),
                plot_style: crate::DocumentPlotStyle::default(),
                render_attributes: BTreeMap::new(),
                layer_attributes: BTreeMap::new(),
                scales: BTreeMap::new(),
                insertion_base: None,
                materials: cad_domain::material::MaterialDocument::new(),
                scenes: cad_domain::scene::SceneTable::new(),
                display: cad_domain::display::DisplaySettings::default(),
                section: None,
                rebar_cover: None,
                phasing: None,
                color_scheme: None,
                worksets: None,
                view_templates: None,
                view_filters: None,
                global_parameters: None,
                keynote_library: None,
                project_info: None,
                georeference: None,
                design_options: None,
                guides: cad_domain::guide::GuideTable::new(),
                fields: BTreeMap::new(),
                limits_min: None,
                limits_max: None,
                dim_styles: BTreeMap::new(),
                dim_style_ids_by_name: BTreeMap::new(),
                mleader_styles: BTreeMap::new(),
                mleader_style_ids_by_name: BTreeMap::new(),
                active_annotation_scale: None,
                document_metadata: crate::DocumentMetadata::default(),
                units_display: crate::UnitsDisplay::default(),
                layer_pmode: true,
                document_times: crate::DocumentTimes::default(),
                file_settings: crate::DocumentFileSettings::default(),
                named_ucs: Vec::new(),
                multiline_styles: crate::DocumentMultilineStyles::default(),
                layer_states: crate::DocumentLayerStates::default(),
                page_setups: crate::DocumentPageSetups::default(),
                code_page: None,
                next_entity_id: 1,
                next_block_id: 1,
                next_layer_id: 1,
                next_layout_id: 1,
                next_style_id: 1,
                next_dim_style_id: 1,
                next_mleader_style_id: 1,
                next_linetype_id: 1,
                next_scale_id: 1,
                external_references: BTreeMap::new(),
                textures: BTreeMap::new(),
                resources: BTreeMap::new(),
                resource_names: BTreeMap::new(),
                resource_sources: BTreeMap::new(),
                embed_resources: false,
                application_domain: None,
                bim_elements: BTreeMap::new(),
                bim_definitions: crate::bim::BimDefinitions::new(),
                bim_relations: crate::bim::BimRelations::new(),
                groups: BTreeMap::new(),
                parameters: cad_domain::param::ParamTable::new(),
                param_configs: cad_domain::param::ParamConfigTable::new(),
                active_configuration: None,
                param_bindings: BTreeMap::new(),
                param_diagnostics: Vec::new(),
                features: crate::feature::FeatureDefinitions::new(),
                relations: crate::relation::InContextRelations::new(),
                named_views: cad_domain::NamedViewTable::new(),
                source_surfaces: cad_domain::SourceSurfaceTable::new(),
                bounds_cache: Default::default(),
            },
            errors: Vec::new(),
            seeded_counters: None,
        }
    }

    /// Set the revision the finished database starts at.
    ///
    /// The import path leaves it at `Revision(0)` (a fresh document, no saves
    /// yet). A load path seeds it from `manifest.saved_revision` (ADR-0037 D2):
    /// `manifest.open_revision` is the import baseline and never advances, so
    /// without this seed an edited-then-reopened document would still satisfy
    /// the L0 predicate `revision == open_revision` and could export divergent
    /// content as "the original bytes".
    pub fn set_revision(&mut self, revision: Revision) {
        self.database.revision = revision;
    }

    /// Adopt the persisted identifier high-water marks instead of rebuilding
    /// them from `max(row id) + 1`.
    ///
    /// A **load** path must call this: the counters are document state (ADR-0037
    /// D5), and a rebuild would hand a deleted id to the next created object.
    /// The import path must not call it — an imported drawing has no persisted
    /// counters, so [`Self::finish`] rebuilds them from row maxima.
    ///
    /// [`Self::finish`] validates the seeded counters verbatim: every one must
    /// be in `1 ..= MAX_SEQ + 1` and at least `max(existing row id) + 1`. A
    /// counter that would reuse an existing id refuses the build; it is never
    /// clamped.
    pub fn seed_identifiers(&mut self, counters: IdCounters) {
        self.seeded_counters = Some(counters);
    }

    pub fn insert_entity(&mut self, entity: DbEntity) -> CadResult<()> {
        if self.database.entities.contains_key(&entity.id) {
            return Err(CadError::Invariant(format!(
                "duplicate entity id {:?} during import",
                entity.id
            )));
        }
        self.database.entities.insert(entity.id, entity);
        Ok(())
    }

    /// Read an inserted entity's semantic geometry (for a post-pass that
    /// derives a replacement from the stored value).
    pub fn entity_geometry(&self, id: EntityId) -> Option<&SemanticGeometry> {
        self.database
            .entities
            .get(&id)
            .map(|entity| &entity.geometry)
    }

    /// Replace an inserted entity's semantic geometry.
    ///
    /// Used by the importer's post-pass that resolves deferred source handles
    /// (e.g. a hatch's boundary association) after every entity has an id. The
    /// entity must already exist; an unknown id is rejected rather than
    /// silently ignored.
    pub fn set_entity_geometry(
        &mut self,
        id: EntityId,
        geometry: SemanticGeometry,
    ) -> CadResult<()> {
        let entity = self.database.entities.get_mut(&id).ok_or_else(|| {
            CadError::Invariant(format!("geometry update for unknown entity {id:?}"))
        })?;
        entity.geometry = geometry;
        Ok(())
    }

    /// Record the display attributes the importer resolved for an entity.
    ///
    /// The entity must already have been inserted; recording attributes for an
    /// unknown id is a caller bug and is rejected rather than silently lost.
    pub fn set_entity_render_attributes(
        &mut self,
        id: EntityId,
        attributes: EntityRenderAttributes,
    ) -> CadResult<()> {
        if !self.database.entities.contains_key(&id) {
            return Err(CadError::Invariant(format!(
                "render attributes for unknown entity {id:?}"
            )));
        }
        self.database.render_attributes.insert(id, attributes);
        Ok(())
    }

    pub fn insert_layer(&mut self, layer: Layer) -> CadResult<()> {
        self.database.layers.insert(layer.id, layer);
        Ok(())
    }

    /// Read an inserted layer row (the merge plans use this to keep the host
    /// row's id/name/visibility when merging selected xref properties).
    pub fn layer(&self, id: LayerId) -> Option<&Layer> {
        self.database.layer(id)
    }

    /// Read the attributes recorded for an inserted layer, if any.
    pub fn layer_attributes(&self, id: LayerId) -> Option<LayerAttributes> {
        self.database.layer_attributes_ref(id).cloned()
    }

    /// Record the attributes the importer resolved for a layer.
    ///
    /// The layer must already have been inserted; recording attributes for an
    /// unknown id is a caller bug and is rejected rather than silently lost
    /// (mirroring [`Self::set_entity_render_attributes`]).
    ///
    /// This is storage only: nothing in this build reads the flags to change
    /// behaviour, and [`Layer::visible`] is **not** recomputed here — the
    /// importer remains the authority for it.
    pub fn set_layer_attributes(
        &mut self,
        id: LayerId,
        attributes: LayerAttributes,
    ) -> CadResult<()> {
        if !self.database.layers.contains_key(&id) {
            return Err(CadError::Invariant(format!(
                "layer attributes for unknown layer {id:?}"
            )));
        }
        self.database.layer_attributes.insert(id, attributes);
        Ok(())
    }

    /// Record the extra text-style fields of an already inserted `DB.STYLE` row.
    ///
    /// The importer and the snapshot loader both go through here, so a stored
    /// row and its attributes can never disagree about which id they describe.
    /// A row outside [`StyleAttributes::is_well_formed`] is refused: this build's
    /// writer cannot produce one, so accepting it would persist a value the
    /// drawing never had. A default attribute set is dropped rather than stored,
    /// keeping "no entry" and "the defaults" the same state (an old archive and a
    /// migrated one then compare equal).
    pub fn set_style_attributes(
        &mut self,
        id: StyleId,
        attributes: StyleAttributes,
    ) -> CadResult<()> {
        if !self.database.styles.contains_key(&id) {
            return Err(CadError::Invariant(format!(
                "text-style attributes for unknown style {id:?}"
            )));
        }
        if !attributes.is_well_formed() {
            return Err(CadError::InvalidInput(format!(
                "text-style attributes for style {id:?} are outside the supported ranges"
            )));
        }
        if attributes.is_default() {
            self.database.style_attributes.remove(&id);
        } else {
            self.database.style_attributes.insert(id, attributes);
        }
        Ok(())
    }

    pub fn insert_block(&mut self, block: BlockDefinition) -> CadResult<()> {
        self.database.blocks.insert(block.id, block);
        Ok(())
    }

    /// Record one external reference's metadata and provenance.
    ///
    /// The name is the xref block name and is the map key, so it must be
    /// unique: a duplicate is an import error rather than a silent replace,
    /// because replacing would make the earlier attachment's provenance
    /// unreachable. If `block` names an xref-owned block, that block is
    /// validated for existence at [`Self::finish`] (block definitions are often
    /// created after their table row).
    ///
    /// This is import-only storage: it raises no revision and produces no
    /// [`crate::ChangeSet`]. External references cannot be edited through a
    /// transaction in this build.
    pub fn insert_external_reference(&mut self, reference: ExternalReference) -> CadResult<()> {
        if self
            .database
            .external_references
            .contains_key(&reference.name)
        {
            return Err(CadError::InvalidInput(format!(
                "duplicate external reference name '{}'",
                reference.name
            )));
        }
        self.database
            .external_references
            .insert(reference.name.clone(), reference);
        Ok(())
    }

    /// Record one texture's bytes under its document-owned key (ADR-0038 D2/D3).
    ///
    /// The key must be the canonical form [`cad_domain::is_valid_texture_key`]
    /// accepts (`<32 lowercase hex>.png|.jpg`): it is the `.ymodel` entry name and
    /// the value a mesh's `texture` field carries, so a path, a `..` or an
    /// uppercase spelling would make the document unrepresentable on disk and is
    /// refused here rather than at save time. An empty payload is refused too — a
    /// zero-byte image can never decode, so storing it would turn "the texture is
    /// missing" into a decode failure with no origin.
    ///
    /// There is **no budget policy in the database**: the importer owns the
    /// `import.texture.*` limits before it calls this. Re-inserting the same key is
    /// idempotent (the key is content-addressed); different bytes under one key are
    /// a caller bug and are refused instead of silently replacing the asset.
    ///
    /// Textures are document state: [`crate::DrawingDatabase::snapshot`] carries
    /// them and the loader re-inserts them. This method is the only writer, so
    /// there is no post-import mutation path.
    pub fn insert_texture(&mut self, key: impl Into<String>, bytes: Arc<[u8]>) -> CadResult<()> {
        let key = key.into();
        if !cad_domain::is_valid_texture_key(&key) {
            return Err(CadError::InvalidInput(format!(
                "cad:texture.key: {key:?} is not a valid texture key (expected \
                 <32 lowercase hex>.png|.jpg)"
            )));
        }
        if bytes.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "cad:texture.empty: texture {key:?} has no bytes"
            )));
        }
        if let Some(existing) = self.database.textures.get(&key) {
            if existing.as_ref() != bytes.as_ref() {
                return Err(CadError::Invariant(format!(
                    "cad:texture.conflict: different bytes were inserted under the \
                     content-addressed key {key:?}"
                )));
            }
            return Ok(());
        }
        self.database.textures.insert(key, bytes);
        Ok(())
    }

    /// Record one bundled external resource's bytes and its logical name
    /// (ADR-0040 D1/D4/D5).
    ///
    /// `key` must be the canonical form [`cad_domain::is_valid_bundled_key`]
    /// accepts for `kind`: it becomes the `resources/<kind>/<key>` archive entry
    /// name, so a path, a `..`, an uppercase extension or an extension outside
    /// the kind's allowlist is refused here, with the stable
    /// `resource.unsupported_kind` marker, rather than at save time.
    ///
    /// `name` is the **logical reference** the document uses (the spelling in
    /// `Style.resource_keys`/`Text.font`, `cad:Image.file`, or
    /// `ExternalReference.name`); it must be non-empty and is stored verbatim.
    /// `(kind, name)` is unique (ADR-0040 D4): a second distinct key claiming an
    /// already-used name is refused with `resource.name_conflict`, because the
    /// name would then resolve to two different payloads.
    ///
    /// Re-inserting the **same** key with the same bytes and the same name is
    /// idempotent (the key is content-addressed); different bytes under one key
    /// are a caller bug and are refused instead of silently replacing the asset
    /// — exactly [`Self::insert_texture`]'s rule. An empty payload is refused
    /// too: a zero-byte font or image can never resolve, so storing it would turn
    /// "the resource is missing" into a decode failure with no origin.
    ///
    /// There is **no budget policy in the database**: the collector owns
    /// `resource.budget.*` (ADR-0040 D10) before it calls this.
    pub fn insert_resource(
        &mut self,
        kind: BundledKind,
        key: &str,
        name: &str,
        bytes: Arc<[u8]>,
    ) -> CadResult<()> {
        if !cad_domain::is_valid_bundled_key(kind, key) {
            return Err(CadError::InvalidInput(format!(
                "{}: {kind} {key:?} is not a valid bundled-resource key (expected \
                 <32 lowercase hex>.<ext> with an extension this kind allows)",
                cad_domain::ymodel::markers::RESOURCE_UNSUPPORTED_KIND
            )));
        }
        if bytes.is_empty() {
            return Err(CadError::InvalidInput(format!(
                "{}: {kind} {key:?} has no bytes",
                cad_domain::ymodel::markers::RESOURCE_UNAVAILABLE
            )));
        }
        if name.trim().is_empty() {
            return Err(CadError::InvalidInput(format!(
                "resource.name: {kind} {key:?} has an empty logical name"
            )));
        }
        let id = (kind, key.to_string());
        if let Some(existing) = self.database.resources.get(&id) {
            if existing.as_ref() != bytes.as_ref() {
                return Err(CadError::Invariant(format!(
                    "resource.key: different bytes were inserted under the \
                     content-addressed key {kind}/{key:?}"
                )));
            }
            // Same bytes: only the name may still disagree, which would make one
            // payload reachable under a different logical reference.
            if self.database.resource_names.get(&id).map(String::as_str) != Some(name) {
                return Err(CadError::InvalidInput(format!(
                    "{}: {kind} {key:?} is already bound to a different logical name",
                    cad_domain::ymodel::markers::RESOURCE_NAME_CONFLICT
                )));
            }
            return Ok(());
        }
        if let Some(other_key) = self
            .database
            .resource_names
            .iter()
            .find(|((existing_kind, _), existing_name)| {
                *existing_kind == kind && existing_name.as_str() == name
            })
            .map(|(id, _)| id.1.as_str())
        {
            return Err(CadError::InvalidInput(format!(
                "{}: {kind} {name:?} is already bound to key {other_key:?}; rename one of them",
                cad_domain::ymodel::markers::RESOURCE_NAME_CONFLICT,
            )));
        }
        self.database.resources.insert(id.clone(), bytes);
        self.database.resource_names.insert(id, name.to_string());
        Ok(())
    }

    /// Record where a bundled resource was collected from (ADR-0040 D4/D13).
    ///
    /// The path is **diagnostic only** — it is written to
    /// `tables/resources.json` as `source` and never used for runtime
    /// resolution. `None`, or an empty/whitespace-only path, records **no**
    /// path and removes any previous entry, so "absent" and "no path" are one
    /// state (matching [`Self::set_code_page`]'s rule and keeping a
    /// snapshot → load → snapshot round trip a fixed point). The key must
    /// already be inserted: provenance for an absent resource would be
    /// unreachable, so that is a caller bug.
    pub fn set_resource_source(
        &mut self,
        kind: BundledKind,
        key: &str,
        source: Option<&str>,
    ) -> CadResult<()> {
        let id = (kind, key.to_string());
        if !self.database.resources.contains_key(&id) {
            return Err(CadError::Invariant(format!(
                "resource source for unknown bundled resource {kind}/{key:?}"
            )));
        }
        match source.map(str::trim).filter(|value| !value.is_empty()) {
            Some(path) => {
                self.database
                    .resource_sources
                    .insert(id, Some(path.to_string()));
            }
            None => {
                self.database.resource_sources.remove(&id);
            }
        }
        Ok(())
    }

    /// Drop one bundled resource and its name/source mapping.
    ///
    /// Returns `true` when the document held it. A save that saw this call must
    /// rewrite `tables/resources.json` and must not copy the byte entry through
    /// (ADR-0040 D7/D8), which is why the host records
    /// [`TableKind::Resources`](crate::TableKind::Resources) when it drops one.
    /// Dropping an absent key is a no-op, not an error: a collector re-running
    /// over a changed policy must not fail on the second pass.
    pub fn drop_resource(&mut self, kind: BundledKind, key: &str) -> bool {
        let id = (kind, key.to_string());
        self.database.resource_sources.remove(&id);
        self.database.resource_names.remove(&id);
        self.database.resources.remove(&id).is_some()
    }
}
