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
            dynamic_parameter_blocks: BTreeSet::new(),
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
            pending_cell_field_rows: HashMap::new(),
            deferred_field_rows: Vec::new(),
            field_object_ref_issues: Vec::new(),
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
        self.read_layer_states()?;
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
        // Cross-table AcExpr object references resolve once every source
        // handle has an imported entity id (blocks are read before model/paper
        // entities, so the walk above completes `entity_by_handle` and
        // `block_member_ids`).
        self.flush_field_rows();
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
        self.read_file_settings();
        self.read_header_points();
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
        self.report_field_object_ref_issues();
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

    /// Read the drawing's named layer states (`ACAD_LAYERSTATES` dictionary)
    /// into the database's bounded `DocumentLayerStates` block.
    ///
    /// A state whose row/property this build cannot express is skipped with a
    /// named `import.layer_state_*` diagnostic (never repaired, truncated or
    /// approximated); the findings are carried on the import report, so a
    /// skipped state makes the import `Partial`.
    pub(crate) fn read_layer_states(&mut self) -> CadResult<()> {
        let imported = read_layer_states(self.acad, &self.layer_ids);
        for finding in &imported.unsupported {
            self.diagnostics.push(Diagnostic {
                object: None,
                code: finding.code.into(),
                message: finding.detail.clone(),
            });
        }
        self.builder.set_layer_states(imported.states)?;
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

/// The logical name an embedded GEOMAPIMAGE online-map PNG is recorded under.
///
/// Derived from the content-addressed key (`geomapimage-<32hex>.png`) so two
/// GEOMAPIMAGE entities with different pixels in one import never collide on
/// the `(kind, name)` uniqueness rule; identical pixels reuse the same key and
/// therefore the same name, so inserting the second one stays idempotent and a
/// snapshot round trip reads back the identical name mapping.
pub(crate) fn geomapimage_resource_name(key: &str) -> String {
    format!("geomapimage-{key}")
}

impl<'a> ImporterBuilder<'a> {
    /// A `GEOMAPIMAGE` online map (`RasterImage` with
    /// `stored_class.online_map`) as a displayed image with embedded pixels.
    ///
    /// The DWG record stores the pixels as top-row-first RGBA and has no file
    /// path. They are encoded as a minimal PNG and recorded as a bundled image
    /// resource under its content-addressed key, which becomes
    /// `SemanticGeometry::Image.file`. Placement, pixel size, clip, visibility
    /// and brightness/contrast/fade are exactly what
    /// [`raster_image_semantics`] already maps. The map-only metadata has no
    /// domain field, so the verdict is a named `Partial`; nothing here claims a
    /// complete map model. A plain RasterImage never reaches this method.
    pub(crate) fn geomapimage_semantics(
        &mut self,
        img: &acadrust::entities::RasterImage,
        map: &acadrust::entities::OnlineMap,
    ) -> (SemanticGeometry, Completeness) {
        let (mut geometry, base) = raster_image_semantics(img);
        let mut extra: Vec<String> = Vec::new();
        let mut embedded_key: Option<String> = None;

        match geomapimage_png(img, map) {
            Ok((key, png)) => {
                let name = geomapimage_resource_name(&key);
                let bytes: std::sync::Arc<[u8]> = std::sync::Arc::from(png.into_boxed_slice());
                match self.builder.insert_resource(
                    cad_domain::BundledKind::Image,
                    &key,
                    &name,
                    bytes,
                ) {
                    Ok(()) => {
                        if let SemanticGeometry::Image { file, .. } = &mut geometry {
                            *file = Some(key.clone());
                        }
                        extra.push(format!(
                            "GEOMAPIMAGE online map: pixels are embedded as image resource \
                             {key:?} (logical name {name:?}, PNG RGBA); \
                             retained placement origin/u/v, pixel size, clip boundary, visibility \
                             and brightness/contrast/fade; map metadata copyrights, map_type, \
                             level_of_detail, resolution, mark, text_color, text_height, reserved \
                             handles and the map image body/adjust have no model field and are not \
                             imported"
                        ));
                        embedded_key = Some(key);
                    }
                    Err(error) => {
                        extra.push(format!(
                            "GEOMAPIMAGE online map: pixels were not embedded; image resource \
                             {key:?} under the logical name {name:?} was \
                             refused: {error}; retained placement origin/u/v, pixel size, clip \
                             boundary, visibility and brightness/contrast/fade; map metadata \
                             copyrights, map_type, level_of_detail, resolution, mark, text_color, \
                             text_height and reserved handles have no model field and are not \
                             imported"
                        ));
                    }
                }
            }
            Err(reason) => {
                extra.push(format!(
                    "GEOMAPIMAGE online map: {reason}; retained placement origin/u/v, pixel size, \
                     clip boundary, visibility and brightness/contrast/fade; map metadata \
                     copyrights, map_type, level_of_detail, resolution, mark, text_color, \
                     text_height and reserved handles have no model field and are not imported"
                ));
            }
        }

        if embedded_key.is_some() && !img.file_path.trim().is_empty() {
            extra.push(format!(
                "GEOMAPIMAGE online map: the entity also carried file path {:?}; the embedded \
                 online-map pixels take precedence",
                img.file_path
            ));
        }
        let image_size_differs = |stored: f64, actual: f64| {
            (stored - actual).abs() > 1e-9 * (1.0 + stored.abs().max(actual.abs()))
        };
        if image_size_differs(map.image_size.x, img.size.x)
            || image_size_differs(map.image_size.y, img.size.y)
        {
            extra.push(format!(
                "GEOMAPIMAGE online map: the stored map image size {}x{} differs from the entity \
                 pixel size {}x{}; the entity pixel size is kept",
                map.image_size.x, map.image_size.y, img.size.x, img.size.y
            ));
        }
        if let Some(reason) = geomapimage_corners_mismatch(img, map) {
            extra.push(reason);
        }

        for reason in &extra {
            if self.reported_reasons.insert(reason.clone()) {
                self.diagnostics.push(Diagnostic {
                    object: None,
                    code: "import.geomapimage_partial".into(),
                    message: reason.clone(),
                });
            }
        }
        (geometry, base.combine(Completeness::Partial(extra)))
    }
}

/// Encode a GEOMAPIMAGE online map's pixels as a PNG and name it by content.
///
/// Returns the bundled-resource key (`<sha256 first 32 hex>.png`) and the PNG
/// bytes, or a named reason the payload cannot be embedded honestly.
fn geomapimage_png(
    img: &acadrust::entities::RasterImage,
    map: &acadrust::entities::OnlineMap,
) -> Result<(String, Vec<u8>), String> {
    let Some(width) = png_dimension(img.size.x) else {
        return Err(format!(
            "pixel size {}x{} is not a positive whole number of pixels, so no PNG was built",
            img.size.x, img.size.y
        ));
    };
    let Some(height) = png_dimension(img.size.y) else {
        return Err(format!(
            "pixel size {}x{} is not a positive whole number of pixels, so no PNG was built",
            img.size.x, img.size.y
        ));
    };
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|count| count.checked_mul(4));
    if expected != Some(map.pixels.len()) {
        let needed = expected.map_or_else(
            || "an unrepresentable count".to_string(),
            |count| count.to_string(),
        );
        return Err(format!(
            "pixel payload is {} bytes but a {}x{} RGBA image needs {} bytes, so no PNG was \
             built",
            map.pixels.len(),
            width,
            height,
            needed
        ));
    }
    let png = encode_png_rgba(width, height, &map.pixels);
    Ok((geomapimage_png_key(&png), png))
}

/// A positive whole pixel count that fits a PNG's `u32` dimension.
fn png_dimension(value: f64) -> Option<u32> {
    if value.is_finite() && value > 0.0 && value.fract() == 0.0 && value <= u32::MAX as f64 {
        Some(value as u32)
    } else {
        None
    }
}

/// The content-addressed bundled image key for PNG bytes.
fn geomapimage_png_key(png: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write as _;
    let digest = Sha256::digest(png);
    let mut key = String::with_capacity(36);
    for &byte in digest.iter().take(16) {
        let _ = write!(key, "{byte:02x}");
    }
    key.push_str(".png");
    key
}

/// The expected corners of the captured area from the image placement.
fn geomapimage_corners_mismatch(
    img: &acadrust::entities::RasterImage,
    map: &acadrust::entities::OnlineMap,
) -> Option<String> {
    let rows = img.size.y;
    let mut boundary: Vec<acadrust::types::Vector2> = img.clip_boundary.vertices.clone();
    if boundary.is_empty() {
        let low = acadrust::types::Vector2::new(-0.5, -0.5);
        let high = acadrust::types::Vector2::new(img.size.x - 0.5, rows - 0.5);
        boundary = vec![
            acadrust::types::Vector2::new(low.x, high.y),
            high,
            acadrust::types::Vector2::new(high.x, low.y),
            low,
        ];
    }
    if boundary.len() < 4 {
        return None;
    }
    let place = [img.insertion_point, img.u_vector, img.v_vector];
    for (index, pixel) in boundary.iter().take(4).enumerate() {
        let expected = place[0] + place[1] * (pixel.x + 0.5) + place[2] * (rows - pixel.y - 0.5);
        let stored = map.corners[index];
        let scale = expected
            .x
            .abs()
            .max(expected.y.abs())
            .max(expected.z.abs())
            .max(stored.x.abs())
            .max(stored.y.abs())
            .max(stored.z.abs());
        let tolerance = 1e-6 * (1.0 + scale);
        if (stored.x - expected.x).abs() > tolerance
            || (stored.y - expected.y).abs() > tolerance
            || (stored.z - expected.z).abs() > tolerance
        {
            return Some(format!(
                "GEOMAPIMAGE online map: stored corner {index} does not match the image placement \
                 (origin/u/v, pixel size and clip boundary); the placement is kept and the \
                 georeferencing corners are not modelled"
            ));
        }
    }
    None
}

/// Encode top-row-first RGBA8 pixels as a minimal PNG (8-bit RGBA, filter 0,
/// zlib stored blocks). No extra dependency: the container is small enough to
/// write directly, with CRC-32 and Adler-32 computed here.
fn encode_png_rgba(width: u32, height: u32, rgba: &[u8]) -> Vec<u8> {
    let row_len = width as usize * 4;
    let mut filtered = Vec::with_capacity((row_len + 1) * height as usize);
    for row in 0..height as usize {
        filtered.push(0); // filter type 0 (None)
        let start = row * row_len;
        filtered.extend_from_slice(&rgba[start..start + row_len]);
    }

    // zlib stream with stored (uncompressed) deflate blocks.
    let mut zlib = Vec::with_capacity(filtered.len() + filtered.len() / 65535 * 5 + 8);
    zlib.extend_from_slice(&[0x78, 0x01]);
    let mut offset = 0;
    while offset < filtered.len() {
        let end = (offset + 65535).min(filtered.len());
        let chunk = &filtered[offset..end];
        zlib.push(u8::from(end == filtered.len()));
        let len = chunk.len() as u16;
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(chunk);
        offset = end;
    }
    zlib.extend_from_slice(&png_adler32(&filtered).to_be_bytes());

    let mut png = Vec::with_capacity(zlib.len() + 64);
    png.extend_from_slice(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]);
    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    png_chunk(&mut png, b"IHDR", &ihdr);
    png_chunk(&mut png, b"IDAT", &zlib);
    png_chunk(&mut png, b"IEND", &[]);
    png
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(&(data.len() as u32).to_be_bytes());
    out.extend_from_slice(kind);
    out.extend_from_slice(data);
    let crc = png_crc32(&[kind, data]);
    out.extend_from_slice(&crc.to_be_bytes());
}

fn png_crc32(parts: &[&[u8]]) -> u32 {
    let mut table = [0u32; 256];
    for (n, slot) in table.iter_mut().enumerate() {
        let mut c = n as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *slot = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for part in parts {
        for &byte in *part {
            crc = table[((crc ^ u32::from(byte)) & 0xFF) as usize] ^ (crc >> 8);
        }
    }
    !crc
}

fn png_adler32(bytes: &[u8]) -> u32 {
    const MOD: u32 = 65521;
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in bytes {
        a = (a + u32::from(byte)) % MOD;
        b = (b + a) % MOD;
    }
    (b << 16) | a
}
