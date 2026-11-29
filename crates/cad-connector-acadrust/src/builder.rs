//! Database-building lifecycle for [`ImporterBuilder`].

use super::*;

mod builder_support;

/// How many walked source entities pass between entity-batch progress ticks.
///
/// A bounded batch keeps a million-entity drawing from emitting a million
/// events while still advancing a progress bar several times per second. The
/// value is a real work quantum, not a timer.
pub(crate) const ENTITY_PROGRESS_BATCH: usize = 512;

impl<'a> ImporterBuilder<'a> {
    pub(crate) fn new(
        request: &'a ImportRequest,
        acad: &'a acadrust::CadDocument,
        stats: ReadStats,
        identity: DocumentIdentity,
    ) -> Self {
        let proxy = ProxyPlayer::new(DecodeLimits {
            max_bytes: request.limits.max_file_bytes,
            ..DecodeLimits::default()
        });
        ImporterBuilder {
            request,
            acad,
            stats,
            identity,
            cancelled: &NEVER_CANCELLED,
            progress: &NoopProgress,
            builder: DrawingDatabaseBuilder::new(request.database),
            diagnostics: Vec::new(),
            capabilities: HashMap::new(),
            layer_ids: HashMap::new(),
            layer_linetypes: HashMap::new(),
            linetype_patterns: HashMap::new(),
            linetype_ids: HashMap::new(),
            linetype_names_by_handle: HashMap::new(),
            complex_linetypes: BTreeSet::new(),
            style_ids: HashMap::new(),
            style_fonts: HashMap::new(),
            dxf_style_fonts: dxf_style_xdata_fonts(request.bytes.as_ref()),
            scale_names: HashMap::new(),
            reported_reasons: BTreeSet::new(),
            block_ids: HashMap::new(),
            block_base_points: HashMap::new(),
            block_member_ids: HashMap::new(),
            block_member_visible: HashMap::new(),
            layout_ids: HashMap::new(),
            next_entity: 1,
            next_object: 1,
            next_attribute_order: 0,
            entity_total: 0,
            dropped: 0,
            proxy,
            model_layout: LayoutId(0),
            block_members: HashMap::new(),
            block_status: HashMap::new(),
            model_render: SupportStatus::Verified,
            model_drawable: false,
            model_render_types: BTreeSet::new(),
            model_bounds: None,
            dimension_picture_stack: Vec::new(),
            xref_blocks: HashMap::new(),
            xref_block_status: HashMap::new(),
            insert_chains: Vec::new(),
            xref_causes: HashMap::new(),
            xref_pending: BTreeSet::new(),
            xref_recorded: BTreeSet::new(),
            // Never a reserved id: sequence 0 of every family belongs to model
            // space in the `.ymodel` format (ADR-0037 D5), and the `cad-db`
            // builder allocator starts at 1 for the same reason. `read_blocks`
            // overwrites this before any splice allocates, so the value here only
            // matters if a caller builds block rows without reading the table.
            next_block: 1,
            next_layer: 0,
            xref_layer_names: HashMap::new(),
            block_entities: HashMap::new(),
            entity_by_handle: HashMap::new(),
        }
    }

    pub(crate) fn with_progress(
        mut self,
        cancelled: &'a dyn Fn() -> bool,
        progress: &'a dyn ImportProgressSink,
    ) -> Self {
        self.cancelled = cancelled;
        self.progress = progress;
        self
    }

    /// Abort with [`CadError::Cancelled`] when the host has cancelled.
    pub(crate) fn check_cancelled(&self) -> CadResult<()> {
        if (self.cancelled)() {
            Err(CadError::Cancelled)
        } else {
            Ok(())
        }
    }

    /// Emit a real progress tick at an entity batch boundary.
    pub(crate) fn report_entities(&self, entities_total: usize) {
        self.progress.report(ImportProgress {
            phase: ImportPhase::Entities,
            entities_done: self.entity_total,
            entities_total: Some(entities_total),
            bytes: None,
            message: None,
        });
    }

    pub(crate) fn run(mut self) -> CadResult<ImportedDrawing> {
        self.check_cancelled()?;
        self.progress
            .report(ImportProgress::at(ImportPhase::Tables, 0, None));
        self.read_layers()?;
        self.read_linetypes()?;
        self.read_styles()?;
        self.read_dim_styles()?;
        self.read_mleader_styles()?;
        self.read_layouts()?;
        self.read_plot_settings()?;
        self.read_annotation_scales()?;
        self.read_views()?;
        self.read_blocks()?;
        self.check_cancelled()?;
        self.progress.report(ImportProgress::at(
            ImportPhase::Entities,
            0,
            Some(self.entity_total_expected()),
        ));
        self.read_entities()?;
        // Groups live in the OBJECTS section and name entities by source handle,
        // so they are read after every host entity has an imported id.
        self.read_groups()?;
        self.check_cancelled()?;
        self.progress.report(ImportProgress::at(
            ImportPhase::Resolving,
            self.entity_total,
            Some(self.entity_total_expected()),
        ));
        // Attach referenced drawings *before* the status fixpoint and before
        // the database is finished, so nested INSERTs and model bounds see the
        // merged members. A reference that cannot be loaded keeps its explicit
        // non-loaded status; nothing becomes an empty success.
        self.resolve_xrefs()?;
        self.check_cancelled()?;
        self.resolve_block_status();
        self.check_cancelled()?;
        // Entity classification ran before resolution, so a pending xref looked
        // like an ordinary empty block then. Apply the final fixpoint to the
        // report and capabilities now; the fixpoint alone is not observable in
        // the final report.
        self.reclassify_xref_inserts();
        self.check_cancelled()?;
        self.progress.report(ImportProgress::at(
            ImportPhase::Finishing,
            self.entity_total,
            Some(self.entity_total_expected()),
        ));

        // Capture everything we need before the builder is consumed.
        self.read_code_page();
        self.read_point_display_style();
        self.report_format_fidelity();
        let object_xdata = self.read_object_xdata();
        let units = self.read_units();
        let capabilities: Vec<EntityCapability> = {
            let mut v: Vec<_> = std::mem::take(&mut self.capabilities)
                .into_values()
                .collect();
            v.sort_by(|a, b| a.type_key.cmp(&b.type_key));
            v
        };
        let mut diagnostics = std::mem::take(&mut self.diagnostics);
        let constraint_rows =
            constraints::read_constraints(self.acad, &self.entity_by_handle, &mut diagnostics);
        let dropped = self.dropped;
        let stream_completed = self.stats.stream_completed;
        let model_render = self.model_render;
        let model_drawable = self.model_drawable;
        let model_render_types: Vec<String> = std::mem::take(&mut self.model_render_types)
            .into_iter()
            .collect();
        let database = self.builder.finish()?;

        if dropped > 0 {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.entity_limit".into(),
                message: format!("{dropped} entities were skipped at the import limit"),
            });
        }
        if !stream_completed {
            diagnostics.push(Diagnostic {
                object: None,
                code: "import.incomplete_stream".into(),
                message: "source stream did not complete; recovery data may be partial".into(),
            });
        }
        // Completeness reflects what can actually be drawn, not merely whether
        // parsing succeeded (audit B20). A drawing whose content cannot be
        // rendered must not report `Complete`.
        let import_items: Vec<String> = diagnostics
            .iter()
            .filter(|d| d.code.starts_with("import."))
            .map(|d| d.message.clone())
            .collect();
        let completeness = aggregate_completeness(
            model_render,
            model_drawable,
            model_render_types,
            import_items,
        );
        Ok(ImportedDrawing {
            database,
            units,
            report: ImportReport {
                identity: self.identity.clone(),
                capabilities,
                completeness,
                diagnostics,
                connector: None,
                parse_ms: None,
                object_xdata,
            },
            constraint_rows,
            vendor_records: Vec::new(),
        })
    }

    /// Carry the source drawing's declared text code page into the database.
    ///
    /// This is the only place the code page is read: acadrust reports it on the
    /// document header (`$DWGCODEPAGE` / the DWG metadata code page) and the db
    /// stores it verbatim. No locale is derived here — the platform font layer
    /// owns that mapping. acadrust always materialises a header value (its
    /// fallback is `ANSI_1252`), so an empty string is the only "absent" shape;
    /// it is stored as `None` rather than being guessed.
    pub(crate) fn read_code_page(&mut self) {
        self.builder
            .set_code_page(Some(self.acad.header.code_page.as_str()));
    }

    /// Carry the source drawing's POINT display style (`$PDMODE` / `$PDSIZE`)
    /// into the database.
    ///
    /// Both values are copied **raw**: the reader always materialises them
    /// (their defaults are `0` / `0.0`), and interpreting them — marker shape,
    /// viewport-relative vs absolute size, sanitisation, and the diagnostics for
    /// the shapes this project cannot express — belongs to the display layer.
    /// No import diagnostic is produced here, because a mode this project cannot
    /// draw is a *display* limitation, not a lost entity; it is reported once by
    /// `cad_app::render_scene::point_marker_overlay` when the markers are built.
    pub(crate) fn read_point_display_style(&mut self) {
        self.builder
            .set_point_display_mode(self.acad.header.point_display_mode);
        self.builder
            .set_point_display_size(self.acad.header.point_display_size);
    }

    pub(crate) fn read_units(&self) -> UnitContext {
        match self.acad.header.insertion_units {
            1 => UnitContext {
                source: Unit::Inch,
                display: Unit::Inch,
                display_per_source: Some(1.0),
                decimal_places: 3,
            },
            2 => UnitContext {
                source: Unit::Foot,
                display: Unit::Foot,
                display_per_source: Some(1.0),
                decimal_places: 3,
            },
            4 => UnitContext {
                source: Unit::Millimeter,
                display: Unit::Millimeter,
                display_per_source: Some(1.0),
                decimal_places: 3,
            },
            5 => UnitContext {
                source: Unit::Centimeter,
                display: Unit::Centimeter,
                display_per_source: Some(1.0),
                decimal_places: 3,
            },
            6 => UnitContext {
                source: Unit::Meter,
                display: Unit::Meter,
                display_per_source: Some(1.0),
                decimal_places: 3,
            },
            _ => UnitContext::drawing_units(),
        }
    }

    pub(crate) fn read_layers(&mut self) -> CadResult<()> {
        for (index, layer) in self.acad.layers.iter().enumerate() {
            let id = LayerId(index as u128);
            self.layer_ids.insert(layer.name.clone(), id);
            self.layer_linetypes.insert(id, layer.line_type.clone());
            // An xref-dependent row declared by the host drawing is a host
            // override of referenced layer content. Remember it by its exact
            // target name so a later splice reuses it and keeps its attributes
            // (VISRETAIN-like: the host wins).
            if layer.flags.xref_dependent {
                self.xref_layer_names.insert(layer.name.clone(), id);
            }
            let visible = !layer.flags.off && !layer.flags.frozen;
            self.builder.insert_layer(Layer {
                id,
                name: layer.name.clone(),
                visible,
            })?;
            // Store the full attribute set beside the row. `visible` stays the
            // single answered question the rest of the build consumes, while
            // `off` and `frozen` are recorded **separately** because a frozen
            // layer is not an off layer even though this phase hides both.
            //
            // The row is the **only** source for a `ByLayer` entity's colour,
            // lineweight, linetype and opacity: none of the four is flattened
            // onto the entity any more. The representation reads
            // `color.rgb`/`lineweight`/`linetype`/`opacity` (the linetype is a
            // *name*, resolved through the linetype table) from this row at draw
            // time, so a layer edit changes its `ByLayer` entities without an
            // entity write. `layer_linetypes` remains only for the import-time
            // diagnostics (an unknown layer linetype name is reported once per
            // entity).
            self.builder
                .set_layer_attributes(id, layer_attributes(layer))?;
        }
        // Splices allocate after every source layer; the source ids are exactly
        // the table positions, so the count is the first free id.
        self.next_layer = self.acad.layers.iter().count() as u128;
        Ok(())
    }

    /// Read the drawing's linetype table into the database and a name -> pattern
    /// lookup. Handles are recorded so a named linetype is preserved even when
    /// it is not the layer's current one.
    pub(crate) fn read_linetypes(&mut self) -> CadResult<()> {
        // The global linetype scale scales every pattern; a corrupt value must
        // not disable dashes, so it falls back to the DWG default of 1.0.
        let scale = self.acad.header.linetype_scale;
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let _ = self.builder.set_linetype_scale(scale);

        for (index, linetype) in self.acad.line_types.iter().enumerate() {
            let id = LinetypeId(index as u128);
            let key = linetype.name.trim().to_ascii_lowercase();
            let (pattern, complex) = linetype_pattern(linetype);
            if complex {
                self.complex_linetypes.insert(key.clone());
            }
            self.linetype_ids.insert(key.clone(), id);
            // Continuous has an empty pattern by construction; store it too so
            // a table lookup can tell "known solid" from "unknown name".
            self.linetype_patterns.insert(key, pattern.clone());
            self.linetype_names_by_handle
                .insert(linetype.handle.value(), linetype.name.clone());
            self.builder.insert_linetype(DbLineType {
                id,
                name: linetype.name.clone(),
                pattern,
                complex,
            })?;
        }
        Ok(())
    }

    pub(crate) fn read_styles(&mut self) -> CadResult<()> {
        for (index, style) in self.acad.text_styles.iter().enumerate() {
            let id = StyleId(index as u128);
            self.style_ids.insert(style.name.clone(), id);
            let mut keys = Vec::new();
            if !style.font_file.is_empty() {
                keys.push(style.font_file.clone());
            }
            if !style.big_font_file.is_empty() {
                keys.push(style.big_font_file.clone());
            }
            if !style.true_type_font.is_empty() {
                keys.push(style.true_type_font.clone());
            }
            // Primary font for this style, used to shape text geometry. The
            // resolution chain is
            // `typed true_type_font > font_file (group 3/4) > dxf_style_xdata_fonts
            // byte scan`: the typed acadrust-decoded face is authoritative, the
            // scan is only a fallback.
            let primary = if !style.true_type_font.is_empty() {
                Some(style.true_type_font.clone())
            } else if !style.font_file.is_empty() {
                Some(style.font_file.clone())
            } else {
                // QCAD stores the face in STYLE XDATA. acadrust 0.6.3 types it
                // into `true_type_font` (handled above); the DXF scan remains the
                // last fallback for inputs where the typed field is empty.
                self.dxf_style_fonts
                    .get(&style.name.to_ascii_lowercase())
                    .cloned()
            };
            if let Some(font) = primary {
                self.style_fonts
                    .insert(style.name.to_ascii_lowercase(), font);
            }
            self.builder.insert_style(Style {
                id,
                name: style.name.clone(),
                resource_keys: keys,
            })?;
        }
        Ok(())
    }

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

        let mut order = 0u128;
        for (_tab_order, display_name, block_name) in ordered {
            let id = LayoutId(order + 1);
            order += 1;
            self.layout_ids.insert(block_name.clone(), id);
            let viewports = self.read_layout_viewports(&block_name);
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
            let viewports = self.read_layout_viewports(&block_name);
            self.builder.insert_layout(Layout {
                id,
                name: block_name,
                viewports,
            })?;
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
    fn read_layout_viewports(&mut self, block_name: &str) -> Vec<PaperViewport> {
        let mut viewports = Vec::new();
        for entity in self.acad.entities_in_block(block_name) {
            let EntityType::Viewport(v) = entity else {
                continue;
            };
            // The sheet viewport (`id == 1`) frames the paper itself, not
            // a model-space window, and an off viewport draws nothing;
            // neither is a content viewport (audit B22).
            let Some(viewport) = paper_viewport(v, self.acad) else {
                continue;
            };
            if let Completeness::Partial(reasons) = &viewport.completeness {
                let why = reasons
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "unsupported viewport state".to_string());
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: viewport_reason_code(&why).into(),
                    message: format!("layout {block_name} viewport {}: {why}", v.id),
                });
            }
            viewports.push(viewport);
        }
        viewports
    }

    /// Read each layout's plot configuration into the database.
    ///
    /// A layout with no plot data simply gets no record; the database then
    /// presents an explicit documented default page at query time. This never
    /// fabricates a vendor configuration.
    ///
    /// Plot-style fields the file carries but this build does not apply (a
    /// CTB/STB style sheet, a non-default shade plot) become explicit
    /// `import.*` diagnostics, so the report shows `Unsupported` instead of a
    /// silent success (`docs/plot.md` §8, `docs/compatibility.md`).
    pub(crate) fn read_plot_settings(&mut self) -> CadResult<()> {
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
                }
                let handle_value = entity.common().handle.value();
                let visible = !entity.common().invisible;
                if let Some(e) = self.push_entity(entity, SpaceId::Block(id), self.model_layout) {
                    entity_ids.push(e);
                    member_ids.insert(handle_value, e);
                    member_visible.insert(handle_value, visible);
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
            self.block_member_ids.insert(id, member_ids);
            self.block_member_visible.insert(id, member_visible);
        }

        // Model space: the primary drawable set.
        let model_space = self.model_space_id();
        for entity in self.acad.model_space_entities() {
            if let EntityType::Insert(insert) = entity {
                self.record_insert_dynamic_visibility(insert);
            }
            // The top-level `invisible` flag is baked display state too: a hidden
            // model-space entity must not be drawn, bounded or plotted.
            let invisible = entity.common().invisible;
            if let Some(id) = self.push_entity(entity, SpaceId::Model, model_space) {
                if invisible {
                    hidden_entities.push(id);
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
                }
                let invisible = entity.common().invisible;
                if let Some(id) = self.push_entity(entity, SpaceId::Paper(layout), layout) {
                    if invisible {
                        hidden_entities.push(id);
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
