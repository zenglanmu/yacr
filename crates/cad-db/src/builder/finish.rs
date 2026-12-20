#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabaseBuilder {
    /// Validate references and produce the immutable database.
    pub fn finish(mut self) -> CadResult<DrawingDatabase> {
        // A DIMSTYLE table always carries a `Standard` (ADR 0017 B.1). A
        // hand-built database, or a source drawing that had none, gets the
        // pinned metric default; an imported `Standard` is left as read.
        if !self.database.dim_style_ids_by_name.contains_key("Standard") {
            let next = self
                .database
                .dim_styles
                .keys()
                .map(|id| id.0)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            let id = DimStyleId(next);
            let style = DimStyle::standard_metric(id);
            self.database
                .dim_style_ids_by_name
                .insert(style.name.clone(), id);
            self.database.dim_styles.insert(id, style);
        }
        // A MLEADERSTYLE table always carries a `Standard` (ADR 0019 D/P7c),
        // exactly like DIMSTYLE: a hand-built database, or a source drawing that
        // had none, gets the pinned constant row; an imported `Standard` is left
        // as read.
        if !self
            .database
            .mleader_style_ids_by_name
            .contains_key(MLeaderStyle::STANDARD_NAME)
        {
            let next = self
                .database
                .mleader_styles
                .keys()
                .map(|id| id.0)
                .max()
                .unwrap_or(0)
                .saturating_add(1);
            let id = MLeaderStyleId(next);
            let style = MLeaderStyle::standard_metric(id);
            self.database
                .mleader_style_ids_by_name
                .insert(style.name.clone(), id);
            self.database.mleader_styles.insert(id, style);
        }
        // Every entity's layer must exist.
        for entity in self.database.entities.values() {
            if !self.database.layers.contains_key(&entity.layer) {
                self.errors.push(format!(
                    "entity {:?} references missing layer {:?}",
                    entity.id, entity.layer
                ));
            }
            if let SpaceId::Paper(layout) = &entity.space {
                if !self.database.layouts.contains_key(layout) {
                    self.errors.push(format!(
                        "entity {:?} references missing layout {:?}",
                        entity.id, layout
                    ));
                }
            }
        }
        // Block definitions must not reference unknown entities.
        for block in self.database.blocks.values() {
            for e in &block.entities {
                if !self.database.entities.contains_key(e) {
                    self.errors.push(format!(
                        "block {:?} references missing entity {:?}",
                        block.id, e
                    ));
                }
            }
            // A dynamic visibility descriptor must describe this block exactly:
            // state names are unique and non-empty, every governed/visible
            // entity is a member of the block, and a resolved active state is
            // one of the defined states. A dangling state or entity would
            // otherwise silently hide or expose the wrong geometry.
            if let Some(vis) = &block.dynamic_visibility {
                let mut seen = std::collections::BTreeSet::new();
                for state in &vis.states {
                    if state.name.trim().is_empty() {
                        self.errors.push(format!(
                            "block {:?} has a dynamic visibility state with no name",
                            block.id
                        ));
                    } else if !seen.insert(state.name.as_str()) {
                        self.errors.push(format!(
                            "block {:?} defines visibility state '{}' twice",
                            block.id, state.name
                        ));
                    }
                    for e in &state.entities {
                        if !block.entities.contains(e) {
                            self.errors.push(format!(
                                "block {:?} visibility state '{}' references non-member entity {:?}",
                                block.id, state.name, e
                            ));
                        }
                    }
                }
                for e in &vis.member_entities {
                    if !block.entities.contains(e) {
                        self.errors.push(format!(
                            "block {:?} visibility parameter governs non-member entity {:?}",
                            block.id, e
                        ));
                    }
                }
                if let Some(active) = &vis.active_state {
                    if !vis.has_state(active) {
                        self.errors.push(format!(
                            "block {:?} active visibility state '{}' is not defined",
                            block.id, active
                        ));
                    }
                }
            }
        }
        // Every baked-hidden id must name an existing entity row: a dangling row
        // could never hide anything and would silently go stale.
        for id in &self.database.hidden_entities {
            if !self.database.entities.contains_key(id) {
                self.errors.push(format!(
                    "baked-hidden entity {id:?} does not exist in the drawing"
                ));
            }
        }
        // Block metadata must resolve to a real block and keep a finite base
        // point: a dangling entry would never be addressable, and a non-finite
        // one would poison every reference transform built from it.
        for (id, metadata) in &self.database.block_metadata {
            if !self.database.blocks.contains_key(id) {
                self.errors
                    .push(format!("block metadata for missing block {id:?}"));
            }
            if !metadata.base_point.x.is_finite()
                || !metadata.base_point.y.is_finite()
                || !metadata.base_point.z.is_finite()
            {
                self.errors.push(format!(
                    "block {id:?} ('{}') has a non-finite base point",
                    metadata.name
                ));
            }
        }
        // An external reference's provenance block must exist: a dangling id
        // would make `external_reference_for_block`/`is_xref_block` point at a
        // block that was never imported.
        for reference in self.database.external_references.values() {
            if let Some(block) = reference.block {
                if !self.database.blocks.contains_key(&block) {
                    self.errors.push(format!(
                        "external reference '{}' references missing block {block:?}",
                        reference.name
                    ));
                }
            }
        }
        // Bundled resources are two maps that must describe the same set: a
        // payload without a logical name could never be referenced, and the two
        // writers (`insert_resource`/`drop_resource`) are the only ones allowed
        // to touch either, so a mismatch here is a caller bug.
        for id in self.database.resources.keys() {
            if !self.database.resource_names.contains_key(id) {
                self.errors
                    .push(format!("bundled resource {id:?} has no logical name"));
            }
        }
        for id in self.database.resource_names.keys() {
            if !self.database.resources.contains_key(id) {
                self.errors
                    .push(format!("bundled resource name for {id:?} has no payload"));
            }
        }
        // BIM data is optional, but whatever an element references must exist
        // and every budget must hold (ADR-0042 D3/D5): a dangling level, a
        // wrong-kind reference or an over-budget table would make the stored
        // document lie. The check itself lives in `bim.rs` (new code, new
        // module); this line is the only wiring here.
        if let Err(error) = crate::bim::validate_all(&self.database) {
            self.errors.push(error.to_string());
        }
        if let Err(error) = crate::drawing::param_build::validate_all(&self.database) {
            self.errors.push(error.to_string());
        }
        if let Err(error) = crate::drawing::validate_groups(&self.database) {
            self.errors.push(error.to_string());
        }
        if let Err(error) = crate::drawing::validate_materials(&self.database) {
            self.errors.push(error.to_string());
        }
        // Every linked viewport frame must exist, be an `AcDbViewport` in the
        // same paper space, and be referenced by exactly one viewport row. The
        // layouts were decoded/inserted before the entity rows, so this is the
        // post-entity pass that proves the 1:1 link.
        let entity_lookup = |id: EntityId| {
            self.database
                .entity(id)
                .map(|entity| (entity.object.type_key.clone(), entity.space.clone()))
        };
        if let Err(error) = crate::drawing::validate_viewport_frames(
            self.database
                .layouts
                .iter()
                .map(|(id, layout)| (*id, layout.viewports.as_slice())),
            &entity_lookup,
        ) {
            self.errors.push(error.to_string());
        }
        if !self.errors.is_empty() {
            let joined = self.errors.join("; ");
            return Err(CadError::Invariant(format!(
                "import validation failed: {joined}"
            )));
        }
        // Identity counters are document state (ADR-0037 D5), not derived data.
        //
        // A load path seeds them from the document it opened; they are adopted
        // verbatim and only validated, because rebuilding them from row maxima
        // would hand a deleted id to the next created object. The import path
        // has no persisted counters yet, so it rebuilds them from the largest
        // id in the finished database.
        if let Some(seeded) = self.seeded_counters {
            self.database.adopt_id_counters(&seeded)?;
            return Ok(self.database);
        }
        // Initialise the id allocator from the largest id in the finished
        // database (entities plus block member lists, defensively), so the first
        // `allocate_entity_id` can never collide with an imported entity.
        let max_entity = self
            .database
            .entities
            .keys()
            .map(|e| e.0)
            .chain(
                self.database
                    .blocks
                    .values()
                    .flat_map(|b| b.entities.iter().map(|e| e.0)),
            )
            .max()
            .unwrap_or(0);
        self.database.next_entity_id = max_entity.saturating_add(1);
        // Initialise the block-id allocator from the largest imported block id,
        // so the first `allocate_block_id` can never collide with an imported
        // definition (and a later delete of the largest row cannot make its id
        // reusable).
        let max_block = self.database.blocks.keys().map(|b| b.0).max().unwrap_or(0);
        self.database.next_block_id = max_block.saturating_add(1);
        // Initialise the layer-id allocator the same way, from the largest
        // imported layer id, so the first `create_layer` can never collide and a
        // later delete of the largest row cannot make its id reusable.
        let max_layer = self.database.layers.keys().map(|l| l.0).max().unwrap_or(0);
        self.database.next_layer_id = max_layer.saturating_add(1);
        // Initialise the layout-id allocator the same way. `max(1)` keeps
        // `LayoutId(0)` — the reserved synthetic model row — out of the
        // allocator.
        let max_layout = self.database.layouts.keys().map(|l| l.0).max().unwrap_or(0);
        self.database.next_layout_id = max_layout.saturating_add(1).max(1);
        // The three style tables allocate the same way: from the largest imported
        // id, so a first post-import create cannot collide and a deleted id is
        // never handed out again.
        let max_style = self.database.styles.keys().map(|s| s.0).max().unwrap_or(0);
        self.database.next_style_id = max_style.saturating_add(1);
        let max_dim_style = self
            .database
            .dim_styles
            .keys()
            .map(|s| s.0)
            .max()
            .unwrap_or(0);
        self.database.next_dim_style_id = max_dim_style.saturating_add(1);
        let max_mleader_style = self
            .database
            .mleader_styles
            .keys()
            .map(|s| s.0)
            .max()
            .unwrap_or(0);
        self.database.next_mleader_style_id = max_mleader_style.saturating_add(1);
        // The annotation-scale table allocates the same way, so a post-import
        // `SCALELISTEDIT ADD` can never collide with an imported row.
        let max_scale = self.database.scales.keys().map(|s| s.0).max().unwrap_or(0);
        self.database.next_scale_id = max_scale.saturating_add(1);
        // Linetypes allocate the same way on the import path. A load never
        // reaches here: its persisted `next_linetype_id` is adopted above, so a
        // create → delete → create that was saved and reopened still gets a
        // fresh id instead of the deleted maximum.
        let max_linetype = self
            .database
            .linetypes
            .keys()
            .map(|s| s.0)
            .max()
            .unwrap_or(0);
        self.database.next_linetype_id = max_linetype.saturating_add(1);
        Ok(self.database)
    }
}
