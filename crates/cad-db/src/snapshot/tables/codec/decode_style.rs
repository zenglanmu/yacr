    /// Decode one `DB.STYLE` row: the historical three fields plus every
    /// attribute key that is present.
    pub(crate) fn decode_style_row(row: &Value) -> Result<(Style, StyleAttributes), String> {
        let mut r = Reader::new(row, "style")?;
        let id: StyleId = r.id("id")?;
        let name = r.string("name")?;
        let resource_keys = r.strings("resource_keys")?;
        let mut attrs = StyleAttributes::default();
        if let Some(font) = r.opt_text("font_name")? {
            attrs.font_name = Some(font);
        }
        if let Some(style) = r.opt_text("font_style")? {
            attrs.font_style = Some(style);
        }
        if let Some(big) = r.opt_text("big_font")? {
            attrs.big_font = Some(big);
        }
        if let Some(height) = r.opt_num("height")? {
            attrs.height = height;
        }
        if let Some(factor) = r.opt_num("width_factor")? {
            attrs.width_factor = factor;
        }
        if let Some(angle) = r.opt_num("oblique_angle")? {
            attrs.oblique_angle = angle;
        }
        if let Some(flag) = r.opt_flag("backwards")? {
            attrs.backwards = flag;
        }
        if let Some(flag) = r.opt_flag("upside_down")? {
            attrs.upside_down = flag;
        }
        if let Some(flag) = r.opt_flag("vertical")? {
            attrs.vertical = flag;
        }
        if let Some(flag) = r.opt_flag("annotative")? {
            attrs.annotative = flag;
        }
        if let Some(flag) = r.opt_flag("match_orientation")? {
            attrs.match_orientation = flag;
        }
        r.finish()?;
        // A stored row outside the supported ranges cannot be produced by this
        // writer, so it is corruption rather than data to launder into range.
        if !attrs.is_well_formed() {
            return Err("text-style attributes are outside the supported ranges".to_string());
        }
        Ok((Style { id, name, resource_keys }, attrs))
    }
    flat_table!(encode_scales, decode_scale, scales, Scale, "scale", {
        id: pid / id, name: text / string, paper_units: num / f64, drawing_units: num / f64,
    });
    // The extended 2026 variables are additive: rows written before they existed
    // (and rows that still hold the pinned defaults) omit their keys and decode
    // back to the defaults.
    flat_table_compat!(
        encode_dim_styles, decode_dim_style_unchecked, dim_styles, DimStyle,
        "dimension style", DimStyle::standard_metric(DimStyleId(0)), {
        id: pid / id, name: text / string, text_height: num / f64, arrow_size: num / f64,
        ext_offset: num / f64, ext_beyond: num / f64, text_gap: num / f64,
        text_vertical: int / i16, text_vertical_position: num / f64, scale: num / f64,
        decimals: int / i16, zero_suppression: int / i16, linear_factor: num / f64,
        rounding: num / f64, postfix: text / string, center_mark: num / f64,
        text_style_name: text / string, suppress_ext1: flag / boolean,
        suppress_ext2: flag / boolean, suppress_dim1: flag / boolean,
        suppress_dim2: flag / boolean, linear_unit_format: int / i16,
        decimal_separator: int / i16, text_justification: int / i16,
        text_inside_horizontal: flag / boolean, text_outside_horizontal: flag / boolean,
        text_fit: int / i16, text_inside_extensions: flag / boolean,
        text_outside_flow_line: flag / boolean, dim_line_color: int / i16,
        ext_line_color: int / i16, text_color: int / i16,
        dim_line_extension: num / f64, dim_line_increment: num / f64,
        continue_mode: flag / boolean,
    }, {
        dim_line_linetype: text / opt_text, dim_line_lineweight: text / opt_text,
        ext_line_lineweight: text / opt_text, text_fraction_scale: num / opt_num,
        fraction_format: int / opt_int, arc_length_symbol: int / opt_int,
        arrow_block_1: text / opt_text, arrow_block_2: text / opt_text,
        leader_arrow_block: text / opt_text,
        // Batch A1 stored-only variables (minor 71): each key is written only
        // when it differs from the pinned metric default, so an ordinary row
        // keeps its pre-71 payload and lower minor; a pre-71 reader refuses the
        // unknown keys instead of silently dropping them.
        fixed_length_ext: flag / opt_flag, fixed_length_ext_length: num / opt_num,
        radius_jog_angle: num / opt_num, text_fill: int / opt_int,
        text_fill_color: int / opt_int, text_direction: flag / opt_flag,
        suppress_outside_arrows: flag / opt_flag, text_move: int / opt_int,
        place_text_manually: flag / opt_flag, angular_unit_format: int / opt_int,
        angular_decimals: int / opt_int, angular_zero_suppression: int / opt_int,
        // Batch A2 stored-only variables (minor 73): Alternate Units +
        // Tolerances. Each key is written only when it differs from the pinned
        // metric default, so an ordinary row keeps its lower minor; a pre-73
        // reader refuses the unknown keys instead of silently dropping them.
        display_alternate_units: flag / opt_flag, alt_unit_format: int / opt_int,
        alt_decimals: int / opt_int, alt_multiplier: num / opt_num,
        alt_round: num / opt_num, alt_post: text / opt_text,
        alt_zero_suppression: int / opt_int, tolerance_generate: flag / opt_flag,
        tolerance_limits: flag / opt_flag, tolerance_decimals: int / opt_int,
        tolerance_upper: num / opt_num, tolerance_lower: num / opt_num,
        tolerance_vertical: int / opt_int, tolerance_zero_suppression: int / opt_int,
        alt_tolerance_decimals: int / opt_int,
        alt_tolerance_zero_suppression: int / opt_int,
        // Batch A3 stored-only variables (minor 75): Annotative, extension-line
        // linetypes and sub-units. Each key is written only when it differs
        // from the pinned metric default, so an ordinary row keeps its lower
        // minor; a pre-75 reader refuses the unknown keys instead of silently
        // dropping them.
        annotative: flag / opt_flag, ext_line1_linetype: text / opt_text,
        ext_line2_linetype: text / opt_text, sub_units_factor: num / opt_num,
        sub_unit_suffix: text / opt_text, alt_sub_units_factor: num / opt_num,
        alt_sub_unit_suffix: text / opt_text,
    });
    /// Decode one DIMSTYLE row and enforce the Batch A3 stored ranges.
    ///
    /// The macro decodes the row shape (absent keys at their pinned defaults,
    /// unknown keys refused); this wrapper refuses stored values no writer of
    /// this build can produce: a non-finite or non-positive sub-unit factor, an
    /// empty/padded/control-bearing linetype token, or a control-bearing or
    /// over-long suffix.
    fn decode_dim_style(value: &Value) -> Result<DimStyle, String> {
        let style = decode_dim_style_unchecked(value)?;
        validate_dim_style_a3(&style)?;
        Ok(style)
    }
    fn validate_dim_style_a3(style: &DimStyle) -> Result<(), String> {
        for (field, value) in [
            ("sub_units_factor", style.sub_units_factor),
            ("alt_sub_units_factor", style.alt_sub_units_factor),
        ] {
            if !value.is_finite() || value <= 0.0 {
                return Err(format!(
                    "{field}: expected a finite strictly positive sub-unit factor, got {value:?}"
                ));
            }
        }
        for (field, value) in [
            ("ext_line1_linetype", style.ext_line1_linetype.as_str()),
            ("ext_line2_linetype", style.ext_line2_linetype.as_str()),
        ] {
            let valid = !value.is_empty()
                && value.trim() == value
                && value.chars().count() <= 255
                && !value.chars().any(char::is_control);
            if !valid {
                return Err(format!(
                    "{field}: expected a trimmed, non-empty linetype token of at most 255 \
                     characters without control characters, got {value:?}"
                ));
            }
        }
        for (field, value) in [
            ("sub_unit_suffix", style.sub_unit_suffix.as_str()),
            ("alt_sub_unit_suffix", style.alt_sub_unit_suffix.as_str()),
        ] {
            if value.chars().count() > 255 || value.chars().any(char::is_control) {
                return Err(format!(
                    "{field}: expected a suffix of at most 255 characters without control \
                     characters, got {value:?}"
                ));
            }
        }
        Ok(())
    }
    pub(crate) fn decode(tables: &TableSnapshot) -> Result<DecodedTables, SnapshotError> {
        let (layers, layer_attributes) = decode_layers(tables)?;
        let b = decode_blocks(tables)?;
        let styles = decode_styles(tables)?;
        Ok(DecodedTables {
            layers, layer_attributes, blocks: b.blocks, block_metadata: b.metadata,
            block_dynamic_parameters: b.dynamic_parameters,
            block_name_order: b.name_order, block_source_handles: b.handles,
            layouts: collect_by_field!(tables, Layouts, decode_layout_row, id, "layout"),
            plot_settings: collect_by_field!(tables, PlotSettings, decode_plot_row, layout,
                                             "plot settings"),
            styles: styles.0,
            style_attributes: styles.1,
            dim_styles: collect_by_field!(tables, DimStyles, decode_dim_style, id,
                                          "dimension style"),
            mleader_styles: collect_by_field!(tables, MLeaderStyles, decode_mleader_style, id,
                                              "mleader style"),
            linetypes: collect_by_field!(tables, Linetypes, decode_linetype, id, "linetype"),
            scales: collect_by_field!(tables, Scales, decode_scale, id, "scale"),
            external_references: decode_xrefs(tables)?,
        })
    }
    /// The two maps one layer row feeds.
    pub(crate) type LayerTables = (BTreeMap<LayerId, Layer>, BTreeMap<LayerId, LayerAttributes>);
    pub(crate) fn decode_layers(tables: &TableSnapshot) -> Result<LayerTables, SnapshotError> {
        let mut layers = BTreeMap::new();
        let mut attributes = BTreeMap::new();
        for row in rows(tables, TableKind::Layers) {
            let (layer, attrs) = decode_layer_row(row)
                .map_err(|detail| row_error(TableKind::Layers, row, detail))?;
            let id = layer.id;
            if layers.insert(id, layer).is_some() {
                return Err(row_error(TableKind::Layers, row, "duplicate layer row id"));
            }
            attributes.insert(id, attrs);
        }
        Ok((layers, attributes))
    }
    pub(crate) fn decode_layer_row(row: &Value) -> Result<(Layer, LayerAttributes), String> {
        let mut reader = Reader::new(row, "layer")?;
        let id: LayerId = reader.id("id")?;
        let name = reader.string("name")?;
        let attributes = decode_layer_attributes(&reader.take("attributes")?)?;
        reader.finish()?;
        // `visible` is derived, never persisted: the pred. `layer_edit` uses.
        Ok((Layer { id, name, visible: attributes.is_visible() }, attributes))
    }
    pub(crate) fn decode_layer_attributes(value: &Value) -> Result<LayerAttributes, String> {
        let mut reader = Reader::new(value, "attributes")?;
        let color = decode_layer_color(&reader.take("color")?)?;
        let lineweight = decode_line_weight(&reader.take("lineweight")?)?;
        let attributes = LayerAttributes {
            off: reader.boolean("off")?, frozen: reader.boolean("frozen")?,
            frozen_in_new_viewport: reader.boolean("frozen_in_new_viewport")?,
            locked: reader.boolean("locked")?,
            xref_dependent: reader.boolean("xref_dependent")?,
            plottable: reader.boolean("plottable")?, color,
            linetype: reader.string("linetype")?, lineweight, opacity: reader.f32("opacity")?,
            plot_style: reader.opt_string("plot_style")? };
        reader.finish()?;
        Ok(attributes)
    }
    pub(crate) fn decode_layer_color(value: &Value) -> Result<LayerColor, String> {
        let mut reader = Reader::new(value, "color")?;
        let aci = match reader.take("aci")? {
            Value::Null => None,
            other => Some(value_of_uint(&other, "color.aci")?),
        };
        let rgb_value = reader.take("rgb")?;
        let rgb_items = rgb_value.as_array().filter(|i| i.len() == 3)
            .ok_or_else(|| "color.rgb: expected three bytes".to_string())?;
        let rgb = [value_of_uint(&rgb_items[0], "color.rgb[0]")?,
                   value_of_uint(&rgb_items[1], "color.rgb[1]")?,
                   value_of_uint(&rgb_items[2], "color.rgb[2]")?];
        reader.finish()?; Ok(LayerColor { aci, rgb })
    }
    pub(crate) fn decode_line_weight(value: &Value) -> Result<LayerLineWeight, String> {
        let mut reader = Reader::new(value, "lineweight")?;
        let weight = match reader.string("kind")?.as_str() {
            "hundredths" => {
                let raw = reader.take("value")?;
                LayerLineWeight::Hundredths(value_of_uint(&raw, "lineweight.value")?) }
            "default" => LayerLineWeight::Default,
            "by-layer" => LayerLineWeight::ByLayer,
            other => return Err(format!("lineweight: unknown kind tag {other:?}")),
        };
        reader.finish()?;
        Ok(weight)
    }
    pub(crate) struct DecodedBlocks {
        pub(crate) blocks: BTreeMap<BlockId, BlockDefinition>,
        pub(crate) metadata: BTreeMap<BlockId, BlockMetadata>,
        pub(crate) dynamic_parameters: BTreeMap<BlockId, Vec<DynamicBlockParameter>>,
        pub(crate) handles: BTreeMap<u64, BlockId>,
        pub(crate) name_order: Vec<(String, BlockId)>,
    }
    pub(crate) struct BlockRow {
        pub(crate) definition: BlockDefinition,
        pub(crate) metadata: Option<BlockMetadata>,
        pub(crate) dynamic_parameters: Vec<DynamicBlockParameter>,
        pub(crate) source_handle: Option<u64>,
        pub(crate) registration_index: u32,
    }
