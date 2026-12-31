#![allow(unused_imports, unused_macros)]
use super::*;

impl DrawingDatabaseBuilder {
    /// Record a block's table name and insertion base point.
    ///
    /// The block must already have been inserted: metadata for an unknown block
    /// is a caller bug and is rejected at [`Self::finish`] (block entities are
    /// filled in after the definition is created, exactly like the dynamic
    /// visibility descriptor).
    ///
    /// The name is trimmed. An empty/whitespace-only name is **not registered**
    /// (the block stays unnamed and is not addressable by name) and leaves no
    /// metadata behind, so no zero base point is ever invented. A non-finite base
    /// point is refused. Duplicate names are allowed; [`DrawingDatabase::block_by_name`]
    /// resolves the **last registered** duplicate, matching the importer's own
    /// name map, so a duplicate is never an import abort.
    pub fn set_block_metadata(
        &mut self,
        id: BlockId,
        name: &str,
        base_point: Point3,
    ) -> CadResult<()> {
        let name = name.trim();
        if name.is_empty() {
            // An empty name means "leave the block unnamed": clear any previous
            // registration for this id rather than keeping a stale spelling alive.
            self.database.block_metadata.remove(&id);
            self.database
                .block_name_order
                .retain(|(_, existing)| *existing != id);
            return Ok(());
        }
        if !base_point.x.is_finite() || !base_point.y.is_finite() || !base_point.z.is_finite() {
            return Err(CadError::InvalidInput(format!(
                "block '{}' has a non-finite base point",
                name
            )));
        }
        self.database.block_metadata.insert(
            id,
            BlockMetadata {
                name: name.to_string(),
                base_point,
            },
        );
        // A re-registration replaces the block's previous name completely, so no
        // stale spelling can resolve to the new metadata.
        self.database
            .block_name_order
            .retain(|(_, existing)| *existing != id);
        self.database.block_name_order.push((name.to_string(), id));
        Ok(())
    }

    /// Record the source DWG handle of an imported block definition.
    ///
    /// Vendor derived representations (for example a Tianzheng door symbol)
    /// carry a block handle, not a table name; this map is what turns that
    /// handle back into a [`BlockId`]. A zero handle is ignored so no "handle 0
    /// is the first block" shortcut can ever appear. Re-registering a handle
    /// replaces the previous owner (the last imported definition wins, exactly
    /// like duplicate block names).
    pub fn set_block_source_handle(&mut self, id: BlockId, handle: u64) {
        if handle == 0 {
            return;
        }
        self.database.block_source_handles.insert(handle, id);
    }

    /// Attach (or replace) a block's dynamic-block visibility descriptor.
    ///
    /// The descriptor is validated against the block's own member set at
    /// [`Self::finish`] time, because block entities are filled in after the
    /// definition is created. Attaching a descriptor to an unknown block is a
    /// caller bug and is rejected immediately.
    pub fn set_block_dynamic_visibility(
        &mut self,
        id: BlockId,
        visibility: DynamicBlockVisibility,
    ) -> CadResult<()> {
        let Some(block) = self.database.blocks.get_mut(&id) else {
            return Err(CadError::Invariant(format!(
                "dynamic visibility for unknown block {id:?}"
            )));
        };
        block.dynamic_visibility = Some(visibility);
        Ok(())
    }

    /// Attach (or replace) a block's read-only dynamic-block parameter
    /// descriptors.
    ///
    /// The block must already exist. An empty list clears the entry so the
    /// ordinary-block contract stays `None` ([`DrawingDatabase::block_dynamic_parameters`]).
    /// Every descriptor must be read-only and carry finite real values: this
    /// build projects these properties for information only and never offers a
    /// setter or an action evaluator, so an editable or non-finite descriptor
    /// is refused rather than stored.
    pub fn set_block_dynamic_parameters(
        &mut self,
        id: BlockId,
        parameters: Vec<DynamicBlockParameter>,
    ) -> CadResult<()> {
        if !self.database.blocks.contains_key(&id) {
            return Err(CadError::Invariant(format!(
                "dynamic parameters for unknown block {id:?}"
            )));
        }
        let finite = |value: &DynamicBlockParameterValue| match value {
            DynamicBlockParameterValue::Real(value) => value.is_finite(),
            _ => true,
        };
        for parameter in &parameters {
            if !parameter.read_only {
                return Err(CadError::Invariant(format!(
                    "dynamic parameter {:?} must be read-only",
                    parameter.name
                )));
            }
            if !finite(&parameter.value) || !parameter.allowed_values.iter().all(finite) {
                return Err(CadError::Invariant(format!(
                    "dynamic parameter {:?} carries a non-finite real value",
                    parameter.name
                )));
            }
        }
        if parameters.is_empty() {
            self.database.block_dynamic_parameters.remove(&id);
        } else {
            self.database
                .block_dynamic_parameters
                .insert(id, parameters);
        }
        Ok(())
    }

    /// Attach (or replace) one `INSERT`'s read-only dynamic-block parameter
    /// values.
    ///
    /// The entity must already exist and be an `INSERT` reference. An empty
    /// list clears the entry so an ordinary reference stays `None`
    /// ([`DrawingDatabase::entity_dynamic_parameters`]). Like the block-level
    /// list, every descriptor must be read-only with finite real values: this
    /// build projects these properties for information only and never offers a
    /// setter or an action evaluator, so an editable or non-finite descriptor
    /// is refused rather than stored.
    pub fn set_entity_dynamic_parameters(
        &mut self,
        id: EntityId,
        parameters: Vec<DynamicBlockParameter>,
    ) -> CadResult<()> {
        match self.database.entities.get(&id) {
            Some(entity) if matches!(&entity.geometry, SemanticGeometry::Insert { .. }) => {}
            Some(_) => {
                return Err(CadError::Invariant(format!(
                    "dynamic parameters for non-INSERT entity {id:?}"
                )))
            }
            None => {
                return Err(CadError::Invariant(format!(
                    "dynamic parameters for unknown entity {id:?}"
                )))
            }
        }
        let finite = |value: &DynamicBlockParameterValue| match value {
            DynamicBlockParameterValue::Real(value) => value.is_finite(),
            _ => true,
        };
        for parameter in &parameters {
            if !parameter.read_only {
                return Err(CadError::Invariant(format!(
                    "dynamic parameter {:?} must be read-only",
                    parameter.name
                )));
            }
            if !finite(&parameter.value) || !parameter.allowed_values.iter().all(finite) {
                return Err(CadError::Invariant(format!(
                    "dynamic parameter {:?} carries a non-finite real value",
                    parameter.name
                )));
            }
        }
        if parameters.is_empty() {
            self.database.entity_dynamic_parameters.remove(&id);
        } else {
            self.database
                .entity_dynamic_parameters
                .insert(id, parameters);
        }
        Ok(())
    }

    /// Replace the set of entities the source file baked as hidden
    /// (`EntityCommon::invisible`).
    ///
    /// This is a **display** side table, not a re-evaluation: it covers
    /// top-level model/paper-space entities and block members alike. It is a
    /// whole-set replacement (not an accumulation), so a re-registration never
    /// leaves a stale hidden row; duplicates collapse and an empty iterator
    /// clears the set.
    ///
    /// Ids are not checked here because the importer calls this once after all
    /// entity rows are pushed; [`Self::finish`] rejects an id that no entity row
    /// exists for. A dangling id would be an unreachable hidden row.
    pub fn set_hidden_entities(
        &mut self,
        entities: impl IntoIterator<Item = EntityId>,
    ) -> CadResult<()> {
        self.database.hidden_entities = entities.into_iter().collect();
        Ok(())
    }

    pub fn insert_layout(&mut self, layout: Layout) -> CadResult<()> {
        self.database.layouts.insert(layout.id, layout);
        Ok(())
    }

    /// Link one layout viewport row to its imported `AcDbViewport` frame
    /// entity.
    ///
    /// The importer creates the layout rows before the entity walk (so the
    /// layout id exists when a paper-space entity is placed), then calls this
    /// after every entity has an id. Only the link is written here; the
    /// 1:1/type/space rules are proved by [`Self::finish`].
    pub fn set_layout_viewport_frame(
        &mut self,
        layout: LayoutId,
        index: usize,
        frame: EntityId,
    ) -> CadResult<()> {
        let viewport = self
            .database
            .layouts
            .get_mut(&layout)
            .and_then(|row| row.viewports.get_mut(index))
            .ok_or_else(|| {
                CadError::Invariant(format!(
                    "layout viewport frame target {layout:?}[{index}] does not exist"
                ))
            })?;
        viewport.frame = Some(frame);
        Ok(())
    }

    pub fn insert_style(&mut self, style: Style) -> CadResult<()> {
        self.database.styles.insert(style.id, style);
        Ok(())
    }

    pub fn insert_linetype(&mut self, linetype: LineType) -> CadResult<()> {
        self.database.linetypes.insert(linetype.id, linetype);
        Ok(())
    }

    /// Insert a named annotation scale.
    ///
    /// A scale with a non-finite ratio or an empty name is rejected: it could
    /// not produce a usable factor and would poison annotative rendering. The
    /// name is not required to be unique across ids (the importer assigns ids
    /// from the source order), but a lookup by name takes the first match.
    pub fn insert_scale(&mut self, scale: Scale) -> CadResult<()> {
        if scale.name.trim().is_empty() {
            return Err(CadError::InvalidInput(
                "annotation scale name is empty".into(),
            ));
        }
        if !scale.is_well_formed() {
            return Err(CadError::InvalidInput(format!(
                "annotation scale '{}' has a non-finite ratio",
                scale.name
            )));
        }
        self.database.scales.insert(scale.id, scale);
        Ok(())
    }

    /// Insert a DIMSTYLE table entry (ADR 0017 B.1).
    ///
    /// A style with an empty name is rejected: it could never resolve group 3.
    /// A style whose name already exists replaces the earlier entry in place
    /// (keeping the first id), so a source `Standard` overrides the pinned
    /// default without leaving a duplicate name in the index.
    ///
    /// A style whose **id** is already owned by a *different* name is rejected
    /// (review N9): inserting it would overwrite `dim_styles[id]` and orphan the
    /// old name's index entry, so the old name would silently resolve to the new
    /// style. A caller that needs a fresh identity must allocate a new id.
    pub fn insert_dim_style(&mut self, style: DimStyle) -> CadResult<()> {
        if style.name.trim().is_empty() {
            return Err(CadError::InvalidInput(
                "dimension style name is empty".into(),
            ));
        }
        if let Some(existing) = self.database.dim_style_ids_by_name.get(&style.name) {
            let mut replaced = style;
            replaced.id = *existing;
            self.database.dim_styles.insert(*existing, replaced);
            return Ok(());
        }
        if let Some(existing) = self.database.dim_styles.get(&style.id) {
            if existing.name != style.name {
                return Err(CadError::InvalidInput(format!(
                    "dimension style id {:?} is already owned by '{}'; it cannot also own '{}'",
                    style.id, existing.name, style.name
                )));
            }
        }
        self.database
            .dim_style_ids_by_name
            .insert(style.name.clone(), style.id);
        self.database.dim_styles.insert(style.id, style);
        Ok(())
    }

    /// Insert a MLEADERSTYLE table entry (ADR 0019 decision D, P7c).
    ///
    /// Same name/id rules as [`Self::insert_dim_style`]: an empty name is
    /// rejected (it could never resolve), a source row whose name already exists
    /// replaces the earlier entry in place (keeping the first id), and an id
    /// already owned by a **different** name is rejected rather than orphaning
    /// the old name's index entry.
    pub fn insert_mleader_style(&mut self, style: MLeaderStyle) -> CadResult<()> {
        if style.name.trim().is_empty() {
            return Err(CadError::InvalidInput(
                "multileader style name is empty".into(),
            ));
        }
        if let Some(existing) = self.database.mleader_style_ids_by_name.get(&style.name) {
            let mut replaced = style;
            replaced.id = *existing;
            self.database.mleader_styles.insert(*existing, replaced);
            return Ok(());
        }
        if let Some(existing) = self.database.mleader_styles.get(&style.id) {
            if existing.name != style.name {
                return Err(CadError::InvalidInput(format!(
                    "multileader style id {:?} is already owned by '{}'; it cannot also own '{}'",
                    style.id, existing.name, style.name
                )));
            }
        }
        self.database
            .mleader_style_ids_by_name
            .insert(style.name.clone(), style.id);
        self.database.mleader_styles.insert(style.id, style);
        Ok(())
    }

    /// Set the drawing's active annotation scale (`CANNOSCALE`).
    ///
    /// `value` is the raw paper/drawing ratio from the header. An empty name is
    /// rejected: a scale with no name cannot be matched against the table, and
    /// a non-finite value would make the fallback factor unusable. The name is
    /// **not** required to exist in the Scale table here — an unknown name is
    /// exactly the `Partial` case the importer reports, and
    /// [`DrawingDatabase::annotation_scale`] then falls back to `value`.
    pub fn set_active_annotation_scale(&mut self, name: &str, value: f64) -> CadResult<()> {
        let name = name.trim();
        if name.is_empty() {
            return Err(CadError::InvalidInput(
                "active annotation scale name is empty".into(),
            ));
        }
        if !value.is_finite() || value <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "active annotation scale value must be a positive finite number, got {value}"
            )));
        }
        self.database.active_annotation_scale = Some(ActiveAnnotationScale {
            name: name.to_string(),
            value,
            named: self.database.scale_by_name(name).is_some(),
        });
        Ok(())
    }

    /// Record the drawing's declared text code page (`$DWGCODEPAGE`).
    ///
    /// An empty or whitespace-only string means "the source declared nothing"
    /// and is stored as `None`, never guessed. A non-empty value is stored
    /// verbatim (case preserved) so the platform locale mapping is the only
    /// place that interprets it.
    pub fn set_code_page(&mut self, code_page: Option<&str>) {
        self.database.code_page = code_page
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string);
    }

    /// Set the drawing-global linetype scale (`$LTSCALE`). A non-finite or
    /// non-positive value is rejected rather than poisoning the render path.
    pub fn set_linetype_scale(&mut self, scale: f64) -> CadResult<()> {
        if !scale.is_finite() || scale <= 0.0 {
            return Err(CadError::InvalidInput(format!(
                "linetype scale must be a positive finite number, got {scale}"
            )));
        }
        self.database.linetype_scale = scale;
        Ok(())
    }

    /// Record the drawing-global POINT display mode (`$PDMODE`).
    ///
    /// The value is stored **raw**, including bit combinations and values this
    /// project cannot express: the display layer is the single interpreter (it
    /// draws the expressible base marker and reports the rest), so rejecting an
    /// unknown mode here would turn a display nicety into an import failure. No
    /// migration is needed — the field defaults to the DWG default `0`.
    pub fn set_point_display_mode(&mut self, mode: i16) {
        self.database.point_display_mode = mode;
    }

    /// Record the drawing-global POINT display size (`$PDSIZE`).
    ///
    /// Stored **raw**, for the same reason as [`Self::set_point_display_mode`]:
    /// the sign (viewport-relative vs absolute) and the sanitisation rule are the
    /// display layer's contract, not the db's. Defaults to the DWG default `0.0`.
    pub fn set_point_display_size(&mut self, size: f64) {
        self.database.point_display_size = size;
    }

    /// Record the plot configuration read for a layout.
    ///
    /// The layout must already exist; plot settings for an unknown layout would
    /// be silently unreachable, so that is rejected as a caller bug.
    pub fn set_plot_settings(&mut self, settings: PlotSettingsRecord) -> CadResult<()> {
        if !self.database.layouts.contains_key(&settings.layout) {
            return Err(CadError::Invariant(format!(
                "plot settings for unknown layout {:?}",
                settings.layout
            )));
        }
        if let Some(bound) = &settings.page_setup_name {
            crate::validate_page_setup_name(bound)?;
        }
        self.database
            .plot_settings
            .insert(settings.layout, settings);
        Ok(())
    }
}
