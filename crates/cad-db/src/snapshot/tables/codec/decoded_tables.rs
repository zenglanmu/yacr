
    /// The decoded tables, mirroring the [`DrawingDatabase`] side tables one for
    /// one (the two layer maps stay separate though they share a row).
    #[derive(Debug, Clone, Default, PartialEq)]
    pub(crate) struct DecodedTables {
        pub(crate) layers: BTreeMap<LayerId, Layer>,
        pub(crate) layer_attributes: BTreeMap<LayerId, LayerAttributes>,
        pub(crate) blocks: BTreeMap<BlockId, BlockDefinition>,
        pub(crate) block_metadata: BTreeMap<BlockId, BlockMetadata>,
        pub(crate) block_dynamic_parameters: BTreeMap<BlockId, Vec<DynamicBlockParameter>>,
        pub(crate) block_name_order: Vec<(String, BlockId)>,
        pub(crate) block_source_handles: BTreeMap<u64, BlockId>,
        pub(crate) layouts: BTreeMap<LayoutId, Layout>,
        pub(crate) plot_settings: BTreeMap<LayoutId, PlotSettingsRecord>,
        pub(crate) styles: BTreeMap<StyleId, Style>,
        pub(crate) style_attributes: BTreeMap<StyleId, StyleAttributes>,
        pub(crate) dim_styles: BTreeMap<DimStyleId, DimStyle>,
        pub(crate) mleader_styles: BTreeMap<MLeaderStyleId, MLeaderStyle>,
        pub(crate) linetypes: BTreeMap<LinetypeId, LineType>,
        pub(crate) scales: BTreeMap<ScaleId, Scale>,
        pub(crate) external_references: BTreeMap<String, ExternalReference>,
    }
    /// Encode every row table. All ten are written, including empty ones:
    /// Phase 1 rewrites the whole archive, so a reader never guesses whether a
    /// missing table means "not written" or "not modelled".
    pub(crate) fn encode(db: &DrawingDatabase) -> Result<TableSnapshot, SnapshotError> {
        let mut tables = TableSnapshot::default();
        tables.set(TableKind::Layers, encode_layers(db)?);
        tables.set(TableKind::Blocks, encode_blocks(db)?);
        tables.set(TableKind::Layouts, encode_layouts(db));
        tables.set(TableKind::PlotSettings, encode_plot_settings(db));
        tables.set(TableKind::Styles, encode_styles(db)?);
        tables.set(TableKind::DimStyles, encode_dim_styles(db));
        tables.set(TableKind::MLeaderStyles, encode_mleader_styles(db));
        tables.set(TableKind::Linetypes, encode_linetypes(db));
        tables.set(TableKind::Scales, encode_scales(db));
        tables.set(TableKind::ExternalReferences, encode_xrefs(db));
        Ok(tables)
    }
    pub(crate) fn encode_layers(db: &DrawingDatabase) -> Result<Vec<Value>, SnapshotError> {
        // The two in-memory maps are one row on disk, so an attribute row
        // without a layer row has nowhere to go; no writer here can produce it.
        if let Some(id) = db.layer_attributes.keys().find(|id| !db.layers.contains_key(id)) {
            return Err(SnapshotError::invalid(format!(
                "{}: layer attributes for unknown layer {}",
                table_entry(TableKind::Layers), id.0)));
        }
        Ok(db.layers.values().map(|layer| {
            // A missing attribute row resolves to the documented default
            // everywhere, so that is what the row carries; `visible` is then
            // recomputed from it on decode.
            let attrs = db.layer_attributes.get(&layer.id).cloned().unwrap_or_default();
            row! { "id" => pid(&layer.id), "name" => text(&layer.name),
                   "attributes" => encode_layer_attributes(&attrs) }
        }).collect())
    }
    pub(crate) fn encode_layer_attributes(a: &LayerAttributes) -> Value {
        row! {
            "off" => Value::Bool(a.off), "frozen" => Value::Bool(a.frozen),
            "frozen_in_new_viewport" => Value::Bool(a.frozen_in_new_viewport),
            "locked" => Value::Bool(a.locked), "xref_dependent" => Value::Bool(a.xref_dependent),
            "plottable" => Value::Bool(a.plottable),
            "color" => row! { "aci" => a.color.aci.map_or(Value::Null, Value::from),
                              "rgb" => bytes(&a.color.rgb) },
            "linetype" => text(&a.linetype), "lineweight" => encode_line_weight(a.lineweight),
            "opacity" => encode_f64(f64::from(a.opacity)),
            "plot_style" => a.plot_style.as_deref().map_or(Value::Null, Value::from),
        }
    }
    pub(crate) fn encode_line_weight(weight: LayerLineWeight) -> Value {
        match weight {
            LayerLineWeight::Hundredths(value) => row! {
                "kind" => text("hundredths"), "value" => Value::from(value) },
            LayerLineWeight::Default => kind_tag("default"),
            LayerLineWeight::ByLayer => kind_tag("by-layer"),
        }
    }
    pub(crate) fn encode_blocks(db: &DrawingDatabase) -> Result<Vec<Value>, SnapshotError> {
        // A registration whose block row is gone would be dropped, changing
        // last-duplicate-wins resolution; refuse it instead.
        if let Some((name, id)) = db.block_name_order.iter()
            .find(|(_, id)| !db.blocks.contains_key(id)) {
            return Err(SnapshotError::invalid(format!("{}: name registration {name:?} points \
                at unknown block {}", table_entry(TableKind::Blocks), id.0)));
        }
        // `registration_index` is the persisted position in `block_name_order`;
        // unlisted blocks continue after the listed ones in id order. Persisted
        // rather than derived because `block_by_name` returns the **last
        // registered** duplicate, which a map keyed by id cannot reproduce.
        let mut next_index = db.block_name_order.len() as u32;
        let mut encoded = Vec::with_capacity(db.blocks.len());
        for (id, block) in &db.blocks {
            let registration_index = db.block_name_order.iter()
                .position(|(_, registered)| registered == id).map(|p| p as u32)
                .unwrap_or_else(|| { let i = next_index; next_index += 1; i });
            let metadata = db.block_metadata.get(id);
            // One row carries one handle; the lowest wins if two were recorded.
            let handle = db.block_source_handles.iter()
                .find(|(_, owner)| *owner == id).map(|(handle, _)| *handle);
            let mut row = row! { "id" => pid(id),
                "name" => metadata.map_or(Value::Null, |m| text(&m.name)),
                "base_point" => metadata.map_or(Value::Null, |m| encode_point3(m.base_point)),
                "entities" => entity_ids(&block.entities),
                "dynamic_visibility" => block.dynamic_visibility.as_ref()
                    .map_or(Value::Null, encode_dynamic_visibility),
                "source_handle" => handle.map_or(Value::Null, Value::from),
                "registration_index" => Value::from(registration_index) };
            // Minor 119: omitted for blocks without projected parameters so an
            // ordinary row keeps its exact pre-119 shape and minor.
            if let Some(parameters) = db.block_dynamic_parameters.get(id) {
                if !parameters.is_empty() {
                    if let Value::Object(map) = &mut row {
                        map.insert(
                            "dynamic_parameters".to_string(),
                            Value::Array(
                                parameters.iter().map(encode_dynamic_parameter).collect(),
                            ),
                        );
                    }
                }
            }
            encoded.push(row);
        }
        Ok(encoded)
    }
    pub(crate) fn encode_dynamic_visibility(visibility: &DynamicBlockVisibility) -> Value {
        row! {
            "member_entities" => entity_ids(&visibility.member_entities),
            "states" => Value::Array(visibility.states.iter().map(|state| row! {
                "name" => text(&state.name), "entities" => entity_ids(&state.entities)
            }).collect()),
            "active_state" => visibility.active_state.as_deref().map_or(Value::Null, Value::from),
        }
    }
    pub(crate) fn encode_dynamic_parameter(parameter: &DynamicBlockParameter) -> Value {
        row! {
            "name" => text(&parameter.name),
            "description" => text(&parameter.description),
            "type_code" => Value::from(parameter.type_code),
            "units" => Value::from(parameter.units),
            "value" => encode_dynamic_parameter_value(&parameter.value),
            "allowed_values" => Value::Array(
                parameter.allowed_values.iter().map(encode_dynamic_parameter_value).collect()),
            "show" => flag(&parameter.show),
            "visible" => flag(&parameter.visible),
            "read_only" => flag(&parameter.read_only),
            "parameter_handle" => parameter.parameter_handle
                .map_or(Value::Null, Value::from),
            "source_unresolved" => flag(&parameter.source_unresolved),
        }
    }
    pub(crate) fn encode_dynamic_parameter_value(value: &DynamicBlockParameterValue) -> Value {
        match value {
            DynamicBlockParameterValue::Real(value) => row! {
                "kind" => text("real"), "value" => encode_f64(*value) },
            DynamicBlockParameterValue::Text(value) => row! {
                "kind" => text("text"), "value" => text(value) },
            DynamicBlockParameterValue::Integer(value) => row! {
                "kind" => text("integer"), "value" => Value::from(*value) },
            DynamicBlockParameterValue::Empty => kind_tag("empty"),
        }
    }
    pub(crate) fn encode_layouts(db: &DrawingDatabase) -> Vec<Value> {
        // `LayoutId(0)` is synthetic model space, not a stored layout.
        db.layouts.values().filter(|layout| layout.id.0 != 0).map(|layout| {
            row! { "id" => pid(&layout.id), "name" => text(&layout.name),
                   "viewports" => Value::Array(
                       layout.viewports.iter().map(encode_viewport).collect()) }
        }).collect()
    }
    pub(crate) fn encode_viewport(viewport: &PaperViewport) -> Value {
        let mut value = row! {
            "clip" => Value::Array(viewport.clip.iter().map(|p| encode_point3(*p)).collect()),
            "model_to_paper" => encode_transform3(&viewport.model_to_paper),
            "completeness" => encode_completeness(&viewport.completeness),
            "layer_overrides" => Value::Array(viewport.layer_overrides.iter()
                .map(|(layer, frozen)| row! {
                    "layer" => pid(layer), "frozen" => Value::Bool(*frozen) }).collect()),
        };
        // Minor-63 fields are written only when they differ from the legacy
        // default, so a document without viewport frames keeps the exact bytes
        // of a pre-63 archive (and stays on its lower minor tier).
        if let Value::Object(map) = &mut value {
            if let Some(frame) = &viewport.frame {
                map.insert("frame".into(), pid(frame));
            }
            if let Some(handle) = &viewport.source_handle {
                map.insert("source_handle".into(), text(handle));
            }
            if viewport.locked {
                map.insert("locked".into(), Value::Bool(true));
            }
            if viewport.hide_plot {
                map.insert("hide_plot".into(), Value::Bool(true));
            }
            // Minor 67: `off = true` is the only non-default state; an on
            // viewport writes no key, so a pre-67 layout row keeps its bytes.
            if viewport.off {
                map.insert("off".into(), Value::Bool(true));
            }
        }
        value
    }
    pub(crate) fn encode_transform3(transform: &Transform3) -> Value {
        Value::Array(transform.matrix.iter().map(|line| f64s(line)).collect())
    }
    pub(crate) fn encode_completeness(completeness: &Completeness) -> Value {
        match completeness {
            Completeness::Complete => kind_tag("complete"),
            Completeness::Unverified => kind_tag("unverified"),
            Completeness::Partial(reasons) => row! {
                "kind" => text("partial"), "reasons" => strings(reasons) },
            Completeness::Missing(reasons) => row! {
                "kind" => text("missing"), "reasons" => strings(reasons) },
        }
    }
    pub(crate) fn encode_plot_settings(db: &DrawingDatabase) -> Vec<Value> {
        db.plot_settings.values().map(|s| {
            let mut value = row! {
            "layout" => pid(&s.layout), "paper_size_name" => text(&s.paper_size_name),
            "paper_width" => encode_f64(s.paper_width),
            "paper_height" => encode_f64(s.paper_height),
            "margins" => row! { "left" => encode_f64(s.margins.left),
                "bottom" => encode_f64(s.margins.bottom),
                "right" => encode_f64(s.margins.right), "top" => encode_f64(s.margins.top) },
            "rotation" => kind_tag(match s.rotation {
                PlotRotation::None => "none", PlotRotation::Degrees90 => "degrees-90",
                PlotRotation::Degrees180 => "degrees-180",
                PlotRotation::Degrees270 => "degrees-270" }),
            "scale_numerator" => encode_f64(s.scale_numerator),
            "scale_denominator" => encode_f64(s.scale_denominator),
            "plot_type" => kind_tag(match s.plot_type {
                PlotType::LastScreenDisplay => "last-screen-display",
                PlotType::Extents => "extents", PlotType::Limits => "limits",
                PlotType::View => "view", PlotType::Window => "window",
                PlotType::Layout => "layout" }),
            "paper_units" => kind_tag(match s.paper_units {
                PlotPaperUnits::Millimeters => "millimeters",
                PlotPaperUnits::Inches => "inches", PlotPaperUnits::Pixels => "pixels" }),
            "provenance" => match &s.provenance {
                PlotProvenance::Imported => kind_tag("imported"),
                PlotProvenance::Authored => kind_tag("authored"),
                PlotProvenance::DefaultPage { reason } => row! {
                    "kind" => text("default-page"), "reason" => text(reason) },
            },
            };
            // Minor-66 read-only plot names: omitted at their default so an
            // ordinary document keeps its lower tier and byte-identical row.
            if let Value::Object(map) = &mut value {
                if let Some(device) = &s.device_name {
                    map.insert("device_name".into(), text(device));
                }
                if let Some(style) = &s.plot_style_sheet {
                    map.insert("plot_style_sheet".into(), text(style));
                }
                // The minor-75 name-to-layout binding: omitted when the layout
                // stores no binding so an ordinary document keeps its lower
                // tier and byte-identical row.
                if let Some(name) = &s.page_setup_name {
                    map.insert("page_setup_name".into(), text(name));
                }
            }
            value
        }).collect()
    }
    pub(crate) fn encode_mleader_styles(db: &DrawingDatabase) -> Vec<Value> {
        // The eleven base keys are always written; each minor-70 extended key
        // is written only when it differs from `standard_metric`, so a row
        // with no extended value stays byte-identical to the pre-70 shape and
        // an ordinary document keeps its lower minor.
        let defaults = MLeaderStyle::standard_metric(MLeaderStyleId(0));
        db.mleader_styles
            .values()
            .map(|s| {
                let mut map = Map::new();
                map.insert("id".into(), pid(&s.id));
                map.insert("name".into(), text(&s.name));
                map.insert(
                    "path_type".into(),
                    kind_tag(match s.path_type {
                        MLeaderPathType::Invisible => "invisible",
                        MLeaderPathType::StraightLineSegments => "straight-line-segments",
                        MLeaderPathType::Spline => "spline",
                    }),
                );
                map.insert("content_type".into(), Value::from(s.content_type));
                map.insert("text_height".into(), encode_f64(s.text_height));
                map.insert("arrowhead_size".into(), encode_f64(s.arrowhead_size));
                map.insert("landing_gap".into(), encode_f64(s.landing_gap));
                map.insert("dogleg_length".into(), encode_f64(s.dogleg_length));
                map.insert("text_style_name".into(), text(&s.text_style_name));
                map.insert("left_attachment".into(), Value::from(s.left_attachment));
                map.insert(
                    "text_angle_type".into(),
                    kind_tag(match s.text_angle_type {
                        MLeaderTextAngle::ParallelToLastLeaderLine => {
                            "parallel-to-last-leader-line"
                        }
                        MLeaderTextAngle::Horizontal => "horizontal",
                        MLeaderTextAngle::Optimized => "optimized",
                    }),
                );
                if s.leader_color != defaults.leader_color {
                    map.insert(
                        "leader_color".into(),
                        encode_mleader_color(&s.leader_color),
                    );
                }
                if s.leader_linetype != defaults.leader_linetype {
                    map.insert("leader_linetype".into(), text(&s.leader_linetype));
                }
                if s.leader_lineweight != defaults.leader_lineweight {
                    map.insert("leader_lineweight".into(), text(&s.leader_lineweight));
                }
                if s.arrowhead_block != defaults.arrowhead_block {
                    map.insert("arrowhead_block".into(), text(&s.arrowhead_block));
                }
                if s.break_size != defaults.break_size {
                    map.insert("break_size".into(), encode_f64(s.break_size));
                }
                if s.max_leader_points != defaults.max_leader_points {
                    map.insert(
                        "max_leader_points".into(),
                        Value::from(s.max_leader_points),
                    );
                }
                if s.first_segment_angle != defaults.first_segment_angle {
                    map.insert(
                        "first_segment_angle".into(),
                        encode_f64(s.first_segment_angle),
                    );
                }
                if s.second_segment_angle != defaults.second_segment_angle {
                    map.insert(
                        "second_segment_angle".into(),
                        encode_f64(s.second_segment_angle),
                    );
                }
                if s.enable_landing != defaults.enable_landing {
                    map.insert("enable_landing".into(), Value::Bool(s.enable_landing));
                }
                if s.annotative != defaults.annotative {
                    map.insert("annotative".into(), Value::Bool(s.annotative));
                }
                if s.scale_factor != defaults.scale_factor {
                    map.insert("scale_factor".into(), encode_f64(s.scale_factor));
                }
                if s.default_text != defaults.default_text {
                    map.insert("default_text".into(), text(&s.default_text));
                }
                if s.text_color != defaults.text_color {
                    map.insert("text_color".into(), encode_mleader_color(&s.text_color));
                }
                if s.text_always_left != defaults.text_always_left {
                    map.insert(
                        "text_always_left".into(),
                        Value::Bool(s.text_always_left),
                    );
                }
                if s.text_frame != defaults.text_frame {
                    map.insert("text_frame".into(), Value::Bool(s.text_frame));
                }
                if s.right_attachment != defaults.right_attachment {
                    map.insert("right_attachment".into(), Value::from(s.right_attachment));
                }
                if s.top_attachment != defaults.top_attachment {
                    map.insert("top_attachment".into(), Value::from(s.top_attachment));
                }
                if s.bottom_attachment != defaults.bottom_attachment {
                    map.insert(
                        "bottom_attachment".into(),
                        Value::from(s.bottom_attachment),
                    );
                }
                if s.block_name != defaults.block_name {
                    map.insert("block_name".into(), text(&s.block_name));
                }
                if s.block_connection != defaults.block_connection {
                    map.insert(
                        "block_connection".into(),
                        Value::from(s.block_connection),
                    );
                }
                if s.block_color != defaults.block_color {
                    map.insert("block_color".into(), encode_mleader_color(&s.block_color));
                }
                if s.block_scale != defaults.block_scale {
                    map.insert("block_scale".into(), encode_f64(s.block_scale));
                }
                Value::Object(map)
            })
            .collect()
    }
    pub(crate) fn encode_linetypes(db: &DrawingDatabase) -> Vec<Value> {
        // `LinetypePattern` is flattened into the row, its field names kept.
        db.linetypes.values().map(|l| row! {
            "id" => pid(&l.id), "name" => text(&l.name),
            "elements" => f64s(&l.pattern.elements),
            "cycle" => encode_f64(l.pattern.cycle), "complex" => Value::Bool(l.complex),
        }).collect()
    }
    pub(crate) fn encode_xrefs(db: &DrawingDatabase) -> Vec<Value> {
        db.external_references.values().map(|r| {
            let mut row = row! {
                "name" => text(&r.name), "raw_path" => text(&r.raw_path),
                "resolved_path" => r.resolved_path.as_deref().map_or(Value::Null, Value::from),
                "block" => r.block.map_or(Value::Null, |block| pid(&block)),
                "overlay" => Value::Bool(r.overlay), "depth" => Value::from(r.depth),
                "status" => kind_tag(r.status.as_str()),
                "reason" => r.reason.as_deref().map_or(Value::Null, Value::from),
            };
            // Minor 75: the key is written only when the row carries an
            // explicit path type, so a legacy/imported row (or an attached
            // row that omits it) keeps the lower minor and byte-identical
            // shape.
            if let Some(path_type) = r.path_type {
                if let Value::Object(map) = &mut row {
                    map.insert("path_type".to_string(), text(path_type.as_str()));
                }
            }
            row
        }).collect()
    }
    /// Encode the `DB.STYLE` table, folding each row's extra fields into it.
    ///
    /// The three historical keys (`id`, `name`, `resource_keys`) are always
    /// written. Every attribute key is written **only** when it differs from
    /// [`StyleAttributes::default`], so a row that stores no extra fields keeps
    /// exactly the archive shape an older build wrote it with, and an archive
    /// written before the fields existed decodes back to the defaults instead of
    /// failing.
    pub(crate) fn encode_styles(db: &DrawingDatabase) -> Result<Vec<Value>, SnapshotError> {
        // The row and its attributes are one row on disk, so an attribute row
        // without a style row has nowhere to go; no writer here can produce it.
        if let Some(id) = db.style_attributes.keys().find(|id| !db.styles.contains_key(id)) {
            return Err(SnapshotError::invalid(format!(
                "{}: text-style attributes for unknown style {}",
                table_entry(TableKind::Styles), id.0)));
        }
        let base = StyleAttributes::default();
        Ok(db.styles.values().map(|style| {
            // A missing attribute row resolves to the documented default
            // everywhere, so that is the state the row carries.
            let attrs = db.style_attributes.get(&style.id).cloned().unwrap_or_default();
            let mut map = Map::new();
            map.insert("id".to_string(), pid(&style.id));
            map.insert("name".to_string(), text(&style.name));
            map.insert("resource_keys".to_string(), strings(&style.resource_keys));
            if attrs.font_name != base.font_name {
                map.insert("font_name".to_string(),
                           attrs.font_name.as_deref().map_or(Value::Null, Value::from));
            }
            if attrs.font_style != base.font_style {
                map.insert("font_style".to_string(),
                           attrs.font_style.as_deref().map_or(Value::Null, Value::from));
            }
            if attrs.big_font != base.big_font {
                map.insert("big_font".to_string(),
                           attrs.big_font.as_deref().map_or(Value::Null, Value::from));
            }
            if attrs.height != base.height {
                map.insert("height".to_string(), num(&attrs.height));
            }
            if attrs.width_factor != base.width_factor {
                map.insert("width_factor".to_string(), num(&attrs.width_factor));
            }
            if attrs.oblique_angle != base.oblique_angle {
                map.insert("oblique_angle".to_string(), num(&attrs.oblique_angle));
            }
            if attrs.backwards != base.backwards {
                map.insert("backwards".to_string(), Value::Bool(attrs.backwards));
            }
            if attrs.upside_down != base.upside_down {
                map.insert("upside_down".to_string(), Value::Bool(attrs.upside_down));
            }
            if attrs.vertical != base.vertical {
                map.insert("vertical".to_string(), Value::Bool(attrs.vertical));
            }
            if attrs.annotative != base.annotative {
                map.insert("annotative".to_string(), Value::Bool(attrs.annotative));
            }
            if attrs.match_orientation != base.match_orientation {
                map.insert("match_orientation".to_string(), Value::Bool(attrs.match_orientation));
            }
            Value::Object(map)
        }).collect())
    }
    /// The two maps one `DB.STYLE` row feeds (the row and its extra fields).
    pub(crate) type StyleTables = (BTreeMap<StyleId, Style>, BTreeMap<StyleId, StyleAttributes>);
    /// Decode the `DB.STYLE` table into its row map and its attribute map.
    ///
    /// Every attribute key is optional, so a row written by an older build
    /// decodes to [`StyleAttributes::default`]. Only rows with a non-default set
    /// get an entry, keeping "absent" and "the defaults" the same state.
    pub(crate) fn decode_styles(tables: &TableSnapshot) -> Result<StyleTables, SnapshotError> {
        let mut styles = BTreeMap::new();
        let mut attributes = BTreeMap::new();
        for row in rows(tables, TableKind::Styles) {
            let (style, attrs) = decode_style_row(row)
                .map_err(|detail| row_error(TableKind::Styles, row, detail))?;
            let id = style.id;
            if styles.insert(id, style).is_some() {
                return Err(row_error(TableKind::Styles, row, "duplicate style row id"));
            }
            if attrs != StyleAttributes::default() {
                attributes.insert(id, attrs);
            }
        }
        Ok((styles, attributes))
    }
