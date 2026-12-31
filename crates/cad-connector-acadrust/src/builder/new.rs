#![allow(unused_imports, unused_macros)]
use super::*;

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
            viewport_source_handles: Vec::new(),
            hatch_assoc_pending: Vec::new(),
            field_index: crate::fields_static::FieldIndex::build(acad),
            field_tally: crate::fields_static::FieldStaticTally::default(),
            pending_field_rows: HashMap::new(),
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
        // Layouts are read before entities; resolve each content viewport's
        // `AcDbViewport` frame link now that every source handle has an id.
        self.link_layout_viewport_frames()?;
        // HATCH boundary handles (groups 97/330) are read verbatim and resolved
        // here, once every imported entity has a source-handle entry.
        self.link_hatch_associations()?;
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
        self.read_max_act_viewports();
        self.read_layer_settings();
        self.read_georeference();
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
        self.report_field_static();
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

    /// Carry the source drawing's `$MAXACTVP` header value into the database.
    ///
    /// The source value is `i16` in acadrust (initial 64). This build accepts
    /// the documented range `1..=256`; a value outside it is reported by name
    /// (`import.maxactvp_out_of_range`) and the database keeps the initial 64
    /// instead of being silently clamped or failing the whole import. The
    /// default 64 writes no archive key, so an ordinary source keeps the lower
    /// minor tier.
    pub(crate) fn read_max_act_viewports(&mut self) {
        let raw = self.acad.header.max_active_viewports;
        let min = cad_db::MIN_MAX_ACT_VIEWPORTS as i16;
        let max = cad_db::MAX_MAX_ACT_VIEWPORTS as i16;
        if (min..=max).contains(&raw) {
            if let Err(error) = self.builder.set_max_act_viewports(raw as u16) {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.maxactvp_out_of_range".into(),
                    message: format!("$MAXACTVP {raw} was not stored: {error}"),
                });
            }
        } else {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: "import.maxactvp_out_of_range".into(),
                message: format!(
                    "source $MAXACTVP {raw} is outside the accepted range {min}..={max}; the \
                     drawing keeps the initial value {} and the source value is reported, not \
                     clamped",
                    cad_db::DEFAULT_MAX_ACT_VIEWPORTS
                ),
            });
        }
    }

    /// Carry the source drawing's `$VISRETAIN` header flag into the database.
    ///
    /// `retain_xref_visibility` defaults to `true` in acadrust (the documented
    /// VISRETAIN initial value), so only an explicit `false` stores the key; an
    /// ordinary source keeps the lower minor tier and writes no file-settings
    /// key. The open-time splice reads the same header field directly to decide
    /// whether existing host xref-dependent layer rows keep their overrides
    /// (true) or take the referenced layer's attributes (false).
    pub(crate) fn read_layer_settings(&mut self) {
        if !self.acad.header.retain_xref_visibility {
            self.builder.set_retain_xref_visibility(false);
        }
    }

    /// Carry the model-space GEODATA georeference into the database.
    ///
    /// A drawing without a GEODATA object stores no georeference (no table).
    /// An unsupported coordinate type or an unparseable field is reported by
    /// name as an `import.geodata.*` diagnostic (completeness `Partial`) and
    /// only the parsed fields are stored; nothing is guessed.
    pub(crate) fn read_georeference(&mut self) {
        let Some(georeference) =
            crate::georeference::read_georeference(self.acad, &mut self.diagnostics)
        else {
            return;
        };
        if let Err(error) = self.builder.set_georeference(Some(georeference)) {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: "import.geodata.invalid".into(),
                message: format!("the model-space GEODATA was not stored: {error}"),
            });
        }
    }

    pub(crate) fn read_units(&self) -> UnitContext {
        unit_context_from_insertion_units(self.acad.header.insertion_units)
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
            // A source STYLE table can carry a row with no name (the acadrust
            // reader preserves unnamed shape-file styles). `cad_db::Style`
            // rows are keyed by a non-empty name in the status projection, so
            // keep skipping it rather than importing an invalid empty-named
            // style; the source index still owns every later style's id.
            if style.name.trim().is_empty() {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.text_style_unnamed".into(),
                    message: format!(
                        "STYLE table row {index} has no name and was skipped; no text style \
                         row was created for it"
                    ),
                });
                continue;
            }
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
}

/// Map the source drawing's `$INSUNITS` header code to a unit context.
///
/// Unitless and unmodelled codes stay [`UnitContext::drawing_units`] (no unit
/// is guessed). The importer and the read-only XREF Attach source inspection
/// share this one mapping so the dialog and the command cannot disagree.
pub(crate) fn unit_context_from_insertion_units(insertion_units: i16) -> UnitContext {
    match insertion_units {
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
