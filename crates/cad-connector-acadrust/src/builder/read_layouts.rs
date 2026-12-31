#![allow(unused_imports, unused_macros)]
use super::*;

impl<'a> ImporterBuilder<'a> {
    /// Read the drawing's paper layouts in **display order**.
    ///
    /// acadrust exposes the user-visible sheet as an `ObjectType::Layout`
    /// (`name`, `tab_order`) linked to its `*Paper_Space*` block record by
    /// handle. The block record's internal name (`*Paper_Space0`) is an
    /// implementation detail and must never be the layout's display name.
    ///
    /// The database id is the tab position (`LayoutId(index + 1)`), so
    /// [`cad_db::DrawingDatabase::layouts`] enumerates sheets in the same order
    /// the user sees. Model space is excluded by resolving the block record and
    /// checking [`acadrust::tables::BlockRecord::is_model_space`], not by
    /// comparing the layout's display name.
    ///
    /// A paper-space block with no matching `Layout` object is still a real
    /// sheet (some older writers omit the object); it is appended after the
    /// ordered layouts in stable block-name order and keeps the block name as
    /// its display name. The synthetic `LayoutId(0)` "Model" row is inserted
    /// **only** when the drawing has no paper layouts at all — existing
    /// consumers filter that id.
    pub(crate) fn read_layouts(&mut self) -> CadResult<()> {
        // Resolve every layout object to its backing block record. The record
        // is the authority for model-vs-paper; the names are unrelated.
        let (ordered, blocks_with_layout) = {
            let mut record_by_handle: HashMap<acadrust::Handle, &acadrust::tables::BlockRecord> =
                HashMap::new();
            let mut name_by_handle: HashMap<acadrust::Handle, String> = HashMap::new();
            for record in self.acad.block_records.iter() {
                record_by_handle.insert(record.handle, record);
                name_by_handle.insert(record.handle, record.name.clone());
            }

            // (tab order, display name, block name) for every paper Layout.
            let mut ordered: Vec<(i16, String, String)> = Vec::new();
            for object in self.acad.objects.values() {
                let acadrust::objects::ObjectType::Layout(layout) = object else {
                    continue;
                };
                let Some(record) = record_by_handle.get(&layout.block_record) else {
                    continue;
                };
                if record.is_model_space() || !record.is_paper_space() {
                    continue;
                }
                let Some(block_name) = name_by_handle.get(&layout.block_record) else {
                    continue;
                };
                ordered.push((layout.tab_order, layout.name.clone(), block_name.clone()));
            }
            // Tab order is the display order; the display name and block name
            // break ties deterministically (the object map itself is unordered).
            ordered.sort_by(|a, b| {
                a.0.cmp(&b.0)
                    .then_with(|| a.1.cmp(&b.1))
                    .then_with(|| a.2.cmp(&b.2))
            });
            // One layout object per block record; keep the first in display
            // order if a malformed file carries duplicates.
            let mut seen = BTreeSet::new();
            ordered.retain(|(_, _, block_name)| seen.insert(block_name.clone()));
            let mapped: BTreeSet<String> = ordered
                .iter()
                .map(|(_, _, block_name)| block_name.clone())
                .collect();
            (ordered, mapped)
        };

        // Per-viewport layer property overrides this build has no model for
        // (DXF/DWG `ADSK_XREC_LAYER_*_OVR` XRECORDs and DWG hidden override
        // layer records). Collected once and reported per content viewport;
        // never silently dropped.
        let property_overrides = viewport_property_overrides(self.acad);

        let mut order = 0u128;
        for (_tab_order, display_name, block_name) in ordered {
            let id = LayoutId(order + 1);
            order += 1;
            self.layout_ids.insert(block_name.clone(), id);
            let viewports = self.read_layout_viewports(&block_name, id, &property_overrides);
            self.builder.insert_layout(Layout {
                id,
                name: display_name,
                viewports,
            })?;
        }

        // Paper blocks whose Layout object is missing (or whose block record the
        // object could not resolve) are still real sheets. Append them after
        // the ordered list in stable name order.
        let mut fallback: Vec<String> = self
            .acad
            .block_records
            .iter()
            .filter(|record| record.is_paper_space())
            .map(|record| record.name.clone())
            .filter(|name| !blocks_with_layout.contains(name))
            .collect();
        fallback.sort();
        for block_name in fallback {
            if self.layout_ids.contains_key(&block_name) {
                continue;
            }
            let id = LayoutId(order + 1);
            order += 1;
            self.layout_ids.insert(block_name.clone(), id);
            let viewports = self.read_layout_viewports(&block_name, id, &property_overrides);
            self.builder.insert_layout(Layout {
                id,
                name: block_name,
                viewports,
            })?;
        }

        // Override records that target no imported content viewport (the sheet
        // viewport, an erased viewport or a dangling handle) are still reported:
        // the source data is not silently discarded.
        let imported_handles: BTreeSet<u64> = self
            .viewport_source_handles
            .iter()
            .map(|(_, _, handle)| *handle)
            .collect();
        let mut orphaned: Vec<(u64, usize)> = property_overrides
            .iter()
            .filter(|(handle, _)| !imported_handles.contains(handle))
            .map(|(handle, entries)| (*handle, entries.len()))
            .collect();
        orphaned.sort_unstable();
        for (handle, count) in orphaned {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: viewport_reason::LAYER_OVERRIDE_UNRESOLVED.into(),
                message: format!(
                    "per-viewport layer override record(s) ({count}) target viewport handle \
                     {handle:X}, which is not an imported content viewport; no viewport received \
                     them and they are reported, not applied"
                ),
            });
        }

        if self.layout_ids.is_empty() {
            let id = LayoutId(0);
            self.builder.insert_layout(Layout {
                id,
                name: "Model".into(),
                viewports: Vec::new(),
            })?;
            self.model_layout = id;
        }
        Ok(())
    }

    /// Content viewports of one paper-space block.
    ///
    /// Kept separate so `read_layouts` can order layouts without duplicating the
    /// viewport rules. The diagnostic message deliberately keeps the block name
    /// (it is the stable correlation key used elsewhere in the importer).
    ///
    /// A viewport whose clip boundary this build cannot store still appears in
    /// the layout (its rectangle, transform and layer state are real data), but
    /// it is `Partial` and its diagnostic names the refusal — see
    /// [`viewport_reason_code`].
    fn read_layout_viewports(
        &mut self,
        block_name: &str,
        layout_id: LayoutId,
        property_overrides: &HashMap<u64, Vec<(String, ViewportPropertyOverrideKind)>>,
    ) -> Vec<PaperViewport> {
        let mut viewports = Vec::new();
        for entity in self.acad.entities_in_block(block_name) {
            let EntityType::Viewport(v) = entity else {
                continue;
            };
            // The sheet viewport (`id == 1`) frames the paper itself, not a
            // model-space window, so it is not a content viewport (audit B22).
            // An off viewport **is** imported as a real row with `off = true`:
            // its model content is hidden by the display/plot rule while its
            // frame stays visible, and keeping the row preserves its clip,
            // transform and frame link for editing.
            let Some(mut viewport) = paper_viewport(v, self.acad) else {
                continue;
            };
            let source_handle = entity.common().handle.value();
            viewport.source_handle = Some(format!("{source_handle:X}"));
            self.viewport_source_handles
                .push((layout_id, viewports.len(), source_handle));
            if let Some(entries) = property_overrides.get(&source_handle) {
                for (layer_name, kind) in entries {
                    let reason = format!(
                        "{}: layer {:?} carries a per-viewport {} override; this build models \
                         only VP freeze/thaw, so the override is reported, not applied",
                        kind.code(),
                        layer_name,
                        kind.label()
                    );
                    add_viewport_reason(&mut viewport.completeness, reason);
                }
            }
            // Per-viewport shade plot is not stored by this build (minor 67
            // models ON/OFF only): report the non-default source value by name
            // instead of silently dropping it.
            if viewport_shade_plot_unsupported(v) {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.viewport_shade_plot_unsupported".into(),
                    message: format!(
                        "layout {block_name} viewport {}: per-viewport shade plot / render \
                         mode is not stored by this build; the viewport keeps its 2D \
                         wireframe content and the source selection is reported, not applied",
                        v.id
                    ),
                });
            }
            if let Completeness::Partial(reasons) = &viewport.completeness {
                if reasons.is_empty() {
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: "import.viewport_unsupported".into(),
                        message: format!(
                            "layout {block_name} viewport {}: unsupported viewport state",
                            v.id
                        ),
                    });
                }
                for why in reasons {
                    let code = viewport_reason_code(why);
                    self.diagnostics.push(Diagnostic {
                        object: None,
                        code: code.into(),
                        message: format!("layout {block_name} viewport {}: {why}", v.id),
                    });
                }
            }
            viewports.push(viewport);
        }
        viewports
    }

    /// Fill every content viewport's 1:1 frame link after the entity walk.
    ///
    /// `read_layouts` runs before `read_entities`, so the source
    /// `AcDbViewport` handle has no imported `EntityId` yet when the layout row
    /// is built. The handle recorded beside the row is resolved here through
    /// `entity_by_handle`; a handle that was not imported (for example dropped
    /// at the entity limit) leaves the link `None` and is reported by name
    /// instead of inventing an entity id.
    pub(crate) fn link_layout_viewport_frames(&mut self) -> CadResult<()> {
        for (layout_id, index, source_handle) in std::mem::take(&mut self.viewport_source_handles) {
            let Some(entity_id) = self.entity_by_handle.get(&source_handle).copied() else {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.viewport_frame_missing".into(),
                    message: format!(
                        "layout {} viewport {index}: source viewport handle {source_handle:X} \
                         was not imported; its frame link stays empty",
                        layout_id.0
                    ),
                });
                continue;
            };
            if let Err(error) = self
                .builder
                .set_layout_viewport_frame(layout_id, index, entity_id)
            {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.viewport_frame_failed".into(),
                    message: format!(
                        "layout {} viewport {index}: could not link frame entity {}: {error}",
                        layout_id.0, entity_id.0
                    ),
                });
            }
        }
        Ok(())
    }

    /// Read each layout's plot configuration into the database.
    ///
    /// A layout with no plot data simply gets no record; the database then
    /// presents an explicit documented default page at query time. This never
    /// fabricates a vendor configuration.
    ///
    /// The document-level current plot style (`$CEPSNTYPE`/`$CEPSNID`/
    /// `$PSTYLEMODE`) is read first and stored on the database header: a
    /// resolved named style (or the dictionary default / ByBlock / ByLayer) is
    /// preserved, and only a dangling/unknown header value falls back to
    /// ByLayer with a named `import.current_plot_style_*` diagnostic.
    ///
    /// Plot-style fields of the layout that this build does not apply (a
    /// CTB/STB style sheet, a non-default shade plot) still become explicit
    /// `import.*` diagnostics, so the report shows `Unsupported` instead of a
    /// silent success (`docs/plot.md` §8, `docs/compatibility.md`).
    pub(crate) fn read_plot_settings(&mut self) -> CadResult<()> {
        // The document-level current plot style (`$CEPSNTYPE` / `$CEPSNID` /
        // `$PSTYLEMODE`) is a header selection, not a layout record: store the
        // resolved named style (or ByLayer/ByBlock) on the database header and
        // report a dangling/unknown header value explicitly.
        let current = read_current_plot_style(self.acad);
        for feature in &current.unsupported {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: feature.code.into(),
                message: feature.detail.clone(),
            });
        }
        self.builder.set_plot_style(current.plot_style)?;
        // The named page-setup library (`ACAD_PLOTSETTINGS` dictionary) is a
        // drawing-level model (`variables.page_setups`), not a layout record:
        // read it into the same library `PAGESETUP SAVE/APPLY` uses. Rows that
        // cannot be stored are named `import.*` findings, never silent.
        let library = read_page_setup_library(self.acad);
        for feature in &library.unsupported {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: feature.code.into(),
                message: feature.detail.clone(),
            });
        }
        self.builder.set_page_setups(library.setups)?;
        for mut imported in read_plot_settings(self.acad, &self.layout_ids)? {
            debug_assert_eq!(imported.layout, imported.record.layout);
            for feature in &imported.unsupported {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: feature.code.into(),
                    message: feature.detail.clone(),
                });
            }
            // acadrust does expose a LAYOUT's `group 72`/`group 73` plot fields
            // (both 0.5.5 and 0.6.3 apply them). This fallback only runs when
            // the file declares no rotation (`group 73` = 0/absent): when the
            // declared paper is portrait but the paper-space windows extend past
            // its width and fit its height, the real sheet is landscape: swap the
            // paper axes. Swapping (rather than rotating the content) keeps the
            // title block upright, which is how such sheets are plotted.
            if imported.record.rotation == cad_db::PlotRotation::None {
                if let Some((min, max)) = self.layout_viewport_bounds(imported.layout) {
                    let width = imported.record.paper_width;
                    let height = imported.record.paper_height;
                    let span_x = (max[0] - min[0]).abs();
                    if height > width && span_x > width + 1e-6 && span_x <= height + 1e-6 {
                        std::mem::swap(
                            &mut imported.record.paper_width,
                            &mut imported.record.paper_height,
                        );
                        std::mem::swap(
                            &mut imported.record.margins.left,
                            &mut imported.record.margins.top,
                        );
                        std::mem::swap(
                            &mut imported.record.margins.right,
                            &mut imported.record.margins.bottom,
                        );
                    }
                }
            }
            self.builder.set_plot_settings(imported.record)?;
        }
        Ok(())
    }

    /// Paper-space bounds of every VIEWPORT in a layout's block (including the
    /// sheet viewport), used only to infer a missing plot rotation.
    fn layout_viewport_bounds(&self, layout: cad_domain::LayoutId) -> Option<([f64; 2], [f64; 2])> {
        let name = self
            .layout_ids
            .iter()
            .find(|(_, id)| **id == layout)
            .map(|(name, _)| name.clone())?;
        let mut min = [f64::INFINITY; 2];
        let mut max = [f64::NEG_INFINITY; 2];
        let mut found = false;
        for entity in self.acad.entities_in_block(&name) {
            if let EntityType::Viewport(v) = entity {
                // The sheet viewport (id 1) frames the paper itself and is
                // larger than the sheet; only content windows inform rotation.
                if v.id == 1 || !(v.width.is_finite() && v.height.is_finite()) {
                    continue;
                }
                let half_w = v.width.abs() / 2.0;
                let half_h = v.height.abs() / 2.0;
                min[0] = min[0].min(v.center.x - half_w);
                min[1] = min[1].min(v.center.y - half_h);
                max[0] = max[0].max(v.center.x + half_w);
                max[1] = max[1].max(v.center.y + half_h);
                found = true;
            }
        }
        found.then_some((min, max))
    }

    /// Read the drawing's named annotation scales and active annotation scale.
    ///
    /// An unknown active scale is reported `Partial` (`import.annotation_scale_unknown`)
    /// so it is never silently treated as 1:1.
    pub(crate) fn read_annotation_scales(&mut self) -> CadResult<()> {
        self.scale_names = read_scales(&mut self.builder, self.acad)?;
        let mut diagnostics = std::mem::take(&mut self.diagnostics);
        let result = read_active_annotation_scale(
            &mut self.builder,
            self.acad,
            &self.scale_names,
            &mut diagnostics,
        );
        self.diagnostics = diagnostics;
        result
    }

    pub(crate) fn read_blocks(&mut self) -> CadResult<()> {
        // Block ids start at 1, not 0: sequence 0 is reserved by the `.ymodel`
        // format (`ModelKey::from_persistent` refuses `BlockModel` seq 0 because
        // it is model space's id), and the `cad-db` builder allocator
        // (`next_block_id`) also starts at 1. Names, order and the `block_ids`
        // lookup are unaffected; only the numeric ids are shifted by one.
        let mut next = 1u128;
        for block in self.acad.block_records.iter() {
            if is_space_block_name(&block.name) {
                continue;
            }
            let id = BlockId(next);
            next += 1;
            self.block_ids.insert(block.name.clone(), id);
            self.block_base_points
                .insert(block.name.clone(), p3(block.base_point));
            self.builder.insert_block(BlockDefinition {
                id,
                entities: Vec::new(),
                dynamic_visibility: None,
            })?;
            // Vendor derived representations reference a block by its source
            // DWG handle (the WebView plugin never sees table names).
            self.builder
                .set_block_source_handle(id, block.handle.value());
            // An xref block is kept in the table like every other block (its
            // name must still resolve for INSERT), but it owns no source
            // entities: its members come from a referenced drawing, or stay
            // explicitly absent when loading is unavailable.
            let flags = block.flags;
            let is_xref = flags.is_xref || flags.is_xref_overlay || flags.is_xref_unloaded;
            if is_xref {
                let status = if flags.is_xref_unloaded {
                    // The user disabled this attachment: never read its file.
                    ExternalReferenceStatus::Unloaded
                } else if self.request.xref.is_none() {
                    // No loader policy at all (for example a browser carrier
                    // without a host bridge). This is terminal and explicit.
                    ExternalReferenceStatus::BrowserUnavailable
                } else {
                    // A placeholder until `resolve_xrefs` either attaches the
                    // referenced drawing or records the real failure.
                    ExternalReferenceStatus::Missing
                };
                if status != ExternalReferenceStatus::Missing {
                    // Nested imports run while the parent's session is active,
                    // so the stack length is the host-relative depth.
                    let depth = xref_current_depth();
                    self.builder.insert_external_reference(ExternalReference {
                        name: block.name.clone(),
                        raw_path: block.xref_path.clone(),
                        resolved_path: None,
                        block: Some(id),
                        overlay: flags.is_xref_overlay,
                        depth: depth as u32,
                        status,
                        reason: None,
                        path_type: None,
                    })?;
                    self.xref_recorded.insert(id);
                } else {
                    self.xref_pending.insert(id);
                }
                self.xref_blocks.insert(
                    id,
                    XrefBlock {
                        name: block.name.clone(),
                        raw_path: block.xref_path.clone(),
                        overlay: flags.is_xref_overlay,
                        unloaded: flags.is_xref_unloaded,
                    },
                );
                self.xref_block_status.insert(id, status);
            }
            // Keep the name/base-point pair beside the definition so a command can
            // create a reference from `T(insertion) · T(−base)` later. The name map
            // above stays the import-time authority for expansion; an unnamed or
            // non-finite-base block simply carries no metadata (never a zero base).
            if is_finite_point(block.base_point) {
                self.builder
                    .set_block_metadata(id, &block.name, p3(block.base_point))?;
            }
        }
        // Every splice allocates from here, so a referenced block id can never
        // alias a host block.
        self.next_block = next;
        Ok(())
    }
}
