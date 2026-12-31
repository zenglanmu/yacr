impl Reader {
    pub(crate) fn new(value: &Value, context: &str) -> Result<Reader, SnapshotError> {
        match value {
            Value::Object(map) => Ok(Reader {
                map: map.clone(),
                context: context.to_string(),
            }),
            _ => Err(SnapshotError::invalid(format!(
                "{context}: expected a JSON object"
            ))),
        }
    }

    fn error(&self, detail: impl std::fmt::Display) -> SnapshotError {
        SnapshotError::invalid(format!("{}: {detail}", self.context))
    }

    pub(crate) fn take(&mut self, variable: &str) -> Result<Value, SnapshotError> {
        self.map
            .remove(variable)
            .ok_or_else(|| self.error(format!("missing required variable {variable:?}")))
    }

    pub(crate) fn finish(self) -> Result<(), SnapshotError> {
        // `Map` is a `BTreeMap`, so this is the first key in sorted order.
        match self.map.keys().next() {
            Some(variable) => Err(self.error(format!("unknown variable {variable:?}"))),
            None => Ok(()),
        }
    }

    pub(crate) fn f64(&mut self, variable: &str) -> Result<f64, SnapshotError> {
        let value = self.take(variable)?;
        decode_f64(&value).map_err(|error| self.error(format!("{variable}: {error}")))
    }

    pub(crate) fn opt_f64x2(&mut self, variable: &str) -> Result<Option<[f64; 2]>, SnapshotError> {
        let value = self.take(variable)?;
        if value.is_null() {
            return Ok(None);
        }
        decode_f64x2(&value)
            .map(Some)
            .map_err(|error| self.error(format!("{variable}: {error}")))
    }

    pub(crate) fn opt_point3(&mut self, variable: &str) -> Result<Option<Point3>, SnapshotError> {
        let value = self.take(variable)?;
        if value.is_null() {
            return Ok(None);
        }
        decode_point3(&value)
            .map(Some)
            .map_err(|error| self.error(format!("{variable}: {error}")))
    }

    pub(crate) fn point3(&mut self, field: &str) -> Result<Point3, SnapshotError> {
        let value = self.take(field)?;
        decode_point3(&value).map_err(|error| self.error(format!("{field}: {error}")))
    }

    pub(crate) fn opt_string(&mut self, variable: &str) -> Result<Option<String>, SnapshotError> {
        match self.take(variable)? {
            Value::Null => Ok(None),
            Value::String(text) => Ok(Some(text)),
            _ => Err(self.error(format!("{variable}: expected a string or null"))),
        }
    }

    /// Read a boolean variable, falling back to `default` when the key is absent
    /// (or present as `null`); a present non-boolean is refused.
    pub(crate) fn take_bool_or(
        &mut self,
        variable: &str,
        default: bool,
    ) -> Result<bool, SnapshotError> {
        match self.map.remove(variable) {
            None | Some(Value::Null) => Ok(default),
            Some(Value::Bool(value)) => Ok(value),
            Some(_) => Err(self.error(format!("{variable}: expected a boolean"))),
        }
    }

    pub(crate) fn i16(&mut self, variable: &str) -> Result<i16, SnapshotError> {
        let raw = self
            .take(variable)?
            .as_i64()
            .ok_or_else(|| self.error(format!("{variable}: expected a JSON integer")))?;
        i16::try_from(raw)
            .map_err(|_| self.error(format!("{variable}: {raw} is out of range for an i16")))
    }

    pub(crate) fn take_active_annotation_scale(
        &mut self,
        variable: &str,
        db: &DrawingDatabase,
    ) -> Result<Option<ActiveAnnotationScale>, SnapshotError> {
        let value = self.take(variable)?;
        if value.is_null() {
            return Ok(None);
        }
        let context = format!("{} {variable}", self.context);
        let mut reader = Reader::new(&value, &context)?;
        let name = reader.string("name")?;
        let value = reader.f64("value")?;
        let named = match reader.take("named")? {
            Value::Bool(named) => named,
            _ => return Err(reader.error("named: expected a boolean")),
        };
        // The Scale table is the authority and its row is already inserted; the
        // header copy only has to agree with it, so it is decoded for validation
        // and not stored a second time.
        let scale = reader.take("scale")?;
        if !scale.is_null() {
            decode_scale(&scale, &context, db)?;
        }
        reader.finish()?;
        Ok(Some(ActiveAnnotationScale { name, value, named }))
    }

    pub(crate) fn string(&mut self, field: &str) -> Result<String, SnapshotError> {
        match self.take(field)? {
            Value::String(text) => Ok(text),
            _ => Err(self.error(format!("{field}: expected a string"))),
        }
    }

    /// Read a string field only when the key is present; a present `null` is
    /// the same as absent (a tolerant read of a hand-written archive), while a
    /// present non-string is refused.
    fn opt_string_if_present(&mut self, field: &str) -> Result<Option<String>, SnapshotError> {
        match self.map.remove(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::String(text)) => Ok(Some(text)),
            Some(_) => Err(self.error(format!("{field}: expected a string"))),
        }
    }

    fn opt_f64_if_present(&mut self, field: &str) -> Result<Option<f64>, SnapshotError> {
        match self.map.remove(field) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => decode_f64(&value)
                .map(Some)
                .map_err(|error| self.error(format!("{field}: {error}"))),
        }
    }

    fn opt_bool_if_present(&mut self, field: &str) -> Result<Option<bool>, SnapshotError> {
        match self.map.remove(field) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Bool(value)) => Ok(Some(value)),
            Some(_) => Err(self.error(format!("{field}: expected a boolean"))),
        }
    }

    pub(crate) fn opt_integer_if_present(
        &mut self,
        field: &str,
    ) -> Result<Option<i64>, SnapshotError> {
        match self.map.remove(field) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => value
                .as_i64()
                .map(Some)
                .ok_or_else(|| self.error(format!("{field}: expected a JSON integer"))),
        }
    }

    /// Read the file-level drawing settings block. A missing key (or `null`)
    /// is the documented default; inside a present block every field is
    /// optional (absent = its default) and unknown keys are refused.
    pub(crate) fn take_file_settings(
        &mut self,
        variable: &str,
    ) -> Result<crate::DocumentFileSettings, SnapshotError> {
        let Some(value) = self.map.remove(variable) else {
            return Ok(crate::DocumentFileSettings::default());
        };
        if value.is_null() {
            return Ok(crate::DocumentFileSettings::default());
        }
        let context = format!("{} {variable}", self.context);
        let mut reader = Reader::new(&value, &context)?;
        let default = crate::DocumentFileSettings::default();
        let settings = crate::DocumentFileSettings {
            snap_unit: reader
                .opt_f64_if_present("snap_unit")?
                .unwrap_or(default.snap_unit),
            grid: reader.opt_bool_if_present("grid")?.unwrap_or(default.grid),
            snap: reader.opt_bool_if_present("snap")?.unwrap_or(default.snap),
            ortho: reader
                .opt_bool_if_present("ortho")?
                .unwrap_or(default.ortho),
            text_size: reader
                .opt_f64_if_present("text_size")?
                .unwrap_or(default.text_size),
            wipeout_frame: match reader.opt_integer_if_present("wipeout_frame")? {
                None => default.wipeout_frame,
                Some(raw) => u8::try_from(raw)
                    .map_err(|_| reader.error(format!("wipeout_frame: {raw} is out of range")))?,
            },
            cvport: reader.take_cvport("cvport")?,
            elev: reader.opt_f64_if_present("elev")?.unwrap_or(default.elev),
            current_color: match reader.opt_integer_if_present("cecolor")? {
                None => default.current_color,
                Some(raw) => i16::try_from(raw)
                    .map_err(|_| reader.error(format!("cecolor: {raw} is out of range")))?,
            },
            current_linetype: reader
                .opt_string_if_present("celtype")?
                .unwrap_or(default.current_linetype),
            current_lineweight: reader
                .opt_string_if_present("celweight")?
                .unwrap_or(default.current_lineweight),
            current_transparency: reader
                .opt_string_if_present("cetransparency")?
                .unwrap_or(default.current_transparency),
            current_text_style: reader
                .opt_string_if_present("textstyle")?
                .unwrap_or(default.current_text_style),
            layereval: match reader.opt_integer_if_present("layereval")? {
                None => default.layereval,
                Some(raw) => u8::try_from(raw)
                    .map_err(|_| reader.error(format!("layereval: {raw} is out of range")))?,
            },
            layernotify: match reader.opt_integer_if_present("layernotify")? {
                None => default.layernotify,
                Some(raw) => u8::try_from(raw)
                    .map_err(|_| reader.error(format!("layernotify: {raw} is out of range")))?,
            },
            visretain: reader
                .opt_bool_if_present("visretain")?
                .unwrap_or(default.visretain),
            xrefoverride: reader
                .opt_bool_if_present("xrefoverride")?
                .unwrap_or(default.xrefoverride),
        };
        settings
            .validate()
            .map_err(|error| SnapshotError::invalid(format!("{context}: {error}")))?;
        reader.finish()?;
        Ok(settings)
    }

    /// Read the document-level current plot style block (`variables.plot_style`).
    ///
    /// A missing key (or `null`) is the documented default: color-dependent
    /// `$PSTYLEMODE` and ByLayer `$CEPSNTYPE`. Inside a present block `mode` is
    /// omitted for color-dependent and `current` for ByLayer; unknown keys,
    /// unknown tokens and invalid names are refused rather than repaired.
    pub(crate) fn take_plot_style(
        &mut self,
        variable: &str,
    ) -> Result<crate::DocumentPlotStyle, SnapshotError> {
        let Some(value) = self.map.remove(variable) else {
            return Ok(crate::DocumentPlotStyle::default());
        };
        if value.is_null() {
            return Ok(crate::DocumentPlotStyle::default());
        }
        let context = format!("{} {variable}", self.context);
        let mut reader = Reader::new(&value, &context)?;
        let mode = match reader.opt_string_if_present("mode")? {
            None => crate::PlotStyleMode::ColorDependent,
            Some(token) => match token.as_str() {
                "color-dependent" => crate::PlotStyleMode::ColorDependent,
                "named" => crate::PlotStyleMode::Named,
                other => {
                    return Err(
                        reader.error(format!("mode: unknown plot style mode token {other:?}"))
                    )
                }
            },
        };
        let current = match reader.map.remove("current") {
            None | Some(Value::Null) => crate::CurrentPlotStyle::ByLayer,
            Some(value) => {
                let current_context = format!("{context}.current");
                let mut current_reader = Reader::new(&value, &current_context)?;
                let kind = current_reader.string("kind")?;
                let current = match kind.as_str() {
                    "by-layer" => crate::CurrentPlotStyle::ByLayer,
                    "by-block" => crate::CurrentPlotStyle::ByBlock,
                    "dictionary-default" => crate::CurrentPlotStyle::DictionaryDefault {
                        name: current_reader.string("name")?,
                    },
                    "named" => crate::CurrentPlotStyle::Named {
                        name: current_reader.string("name")?,
                    },
                    other => {
                        return Err(current_reader.error(format!(
                            "kind: unknown current plot style kind tag {other:?}"
                        )))
                    }
                };
                current_reader.finish()?;
                current
            }
        };
        reader.finish()?;
        let style = crate::DocumentPlotStyle { mode, current };
        style
            .validate()
            .map_err(|error| SnapshotError::invalid(format!("{context}: {error}")))?;
        Ok(style)
    }

    fn take_cvport(
        &mut self,
        field: &str,
    ) -> Result<std::collections::BTreeMap<LayoutId, usize>, SnapshotError> {
        let Some(value) = self.map.remove(field) else {
            return Ok(std::collections::BTreeMap::new());
        };
        if value.is_null() {
            return Ok(std::collections::BTreeMap::new());
        }
        let Value::Array(rows) = value else {
            return Err(self.error(format!("{field}: expected an array of layout markers")));
        };
        let mut markers = std::collections::BTreeMap::new();
        for row in rows {
            let context = format!("{}.{field}", self.context);
            let mut reader = Reader::new(&row, &context)?;
            let raw_layout = reader
                .take("layout")?
                .as_i64()
                .ok_or_else(|| reader.error("layout: expected a JSON integer identifier"))?;
            let layout = PersistentId::from_raw(raw_layout)
                .filter(|id| id.kind() == IdKind::Layout)
                .map(|id| LayoutId::from_seq(id.seq()))
                .ok_or_else(|| {
                    reader.error(format!("layout: {raw_layout} is not a Layout identifier"))
                })?;
            let raw_index = reader
                .take("index")?
                .as_u64()
                .ok_or_else(|| reader.error("index: expected a non-negative integer"))?;
            let index = usize::try_from(raw_index)
                .map_err(|_| reader.error(format!("index: {raw_index} is out of range")))?;
            reader.finish()?;
            if markers.insert(layout, index).is_some() {
                return Err(self.error(format!("{field}: layout {} is listed twice", layout.0)));
            }
        }
        Ok(markers)
    }

    /// Read the named-UCS block. A missing key (or `null`) is an empty table;
    /// every row must carry a valid orthonormal frame whose stored `z_axis`
    /// agrees with `x_axis × y_axis`, and names are unique case-insensitively.
    pub(crate) fn take_named_ucs(
        &mut self,
        variable: &str,
    ) -> Result<Vec<crate::NamedUcsEntry>, SnapshotError> {
        let Some(value) = self.map.remove(variable) else {
            return Ok(Vec::new());
        };
        if value.is_null() {
            return Ok(Vec::new());
        }
        let Value::Array(rows) = value else {
            return Err(self.error(format!("{variable}: expected an array of named UCS rows")));
        };
        let mut out: Vec<crate::NamedUcsEntry> = Vec::with_capacity(rows.len());
        for row in rows {
            let context = format!("{} {variable}", self.context);
            let mut reader = Reader::new(&row, &context)?;
            let name = reader.string("name")?;
            let origin = reader.point3("origin")?;
            let x_axis = reader.point3("x_axis")?;
            let y_axis = reader.point3("y_axis")?;
            let z_axis = reader.point3("z_axis")?;
            reader.finish()?;
            let plane = WorkPlane {
                origin,
                u: x_axis,
                v: y_axis,
            };
            plane
                .validate()
                .map_err(|error| SnapshotError::invalid(format!("{context}: {error}")))?;
            let normal = plane.normal().ok_or_else(|| {
                SnapshotError::invalid(format!("{context}: the basis has no valid normal"))
            })?;
            if !vectors_close(normal, z_axis) {
                return Err(SnapshotError::invalid(format!(
                    "{context}: z_axis {z_axis:?} disagrees with x_axis × y_axis {normal:?}"
                )));
            }
            let entry = crate::NamedUcsEntry { name, plane };
            entry
                .validate()
                .map_err(|error| SnapshotError::invalid(format!("{context}: {error}")))?;
            if out
                .iter()
                .any(|existing| existing.name.eq_ignore_ascii_case(&entry.name))
            {
                return Err(SnapshotError::invalid(format!(
                    "{context}: name `{}` is defined twice",
                    entry.name
                )));
            }
            out.push(entry);
        }
        Ok(out)
    }

    /// Read the `MLSTYLE` table block. A missing key (or `null`) is the
    /// default `STANDARD` style; inside a present block the `styles` array is
    /// required, `current` is an optional style name (absent = the first row),
    /// and every row is validated like an `MLSTYLE SET` would be.
    pub(crate) fn take_multiline_styles(
        &mut self,
        variable: &str,
    ) -> Result<crate::DocumentMultilineStyles, SnapshotError> {
        let Some(value) = self.map.remove(variable) else {
            return Ok(crate::DocumentMultilineStyles::default());
        };
        if value.is_null() {
            return Ok(crate::DocumentMultilineStyles::default());
        }
        let context = format!("{} {variable}", self.context);
        let mut reader = Reader::new(&value, &context)?;
        let current = reader.opt_string_if_present("current")?;
        let rows = match reader.take("styles")? {
            Value::Array(rows) => rows,
            _ => return Err(reader.error("styles: expected an array of multiline style rows")),
        };
        let mut styles = Vec::with_capacity(rows.len());
        for row in rows {
            let row_context = format!("{context} styles");
            let mut row_reader = Reader::new(&row, &row_context)?;
            let name = row_reader.string("name")?;
            let spacing = row_reader.f64("spacing")?;
            row_reader.finish()?;
            let style = crate::MultilineStyleEntry { name, spacing };
            style
                .validate()
                .map_err(|error| SnapshotError::invalid(format!("{row_context}: {error}")))?;
            styles.push(style);
        }
        reader.finish()?;
        let index = match current {
            None => 0,
            Some(name) => styles
                .iter()
                .position(|style| style.name.eq_ignore_ascii_case(&name))
                .ok_or_else(|| {
                    SnapshotError::invalid(format!(
                        "{context}: current style `{name}` is not one of the stored styles"
                    ))
                })?,
        };
        crate::DocumentMultilineStyles::new(styles, index)
            .map_err(|error| SnapshotError::invalid(format!("{context}: {error}")))
    }

    /// Read the named layer-state block. A missing key (or `null`) is the empty
    /// store; every row is validated like `LAYERSTATE` would be: a trimmed
    /// unique name, persistent layer ids, one captured row per layer, the active
    /// layer among them and every override inside them.
    ///
    /// `attributes` is decoded by the layer-table codec itself, so a layer state
    /// carries exactly the values `tables/layers.json` round-trips.
    pub(crate) fn take_layer_states(
        &mut self,
        variable: &str,
    ) -> Result<crate::DocumentLayerStates, SnapshotError> {
        let Some(value) = self.map.remove(variable) else {
            return Ok(crate::DocumentLayerStates::default());
        };
        if value.is_null() {
            return Ok(crate::DocumentLayerStates::default());
        }
        let Value::Array(rows) = value else {
            return Err(self.error(format!("{variable}: expected an array of layer-state rows")));
        };
        let mut states = Vec::with_capacity(rows.len());
        for row in rows {
            let context = format!("{} {variable}", self.context);
            let mut reader = Reader::new(&row, &context)?;
            let name = reader.string("name")?;
            let description = reader
                .opt_string_if_present("description")?
                .unwrap_or_default();
            let restore_mask = reader
                .opt_integer_if_present("restore_mask")?
                .map(|raw| {
                    i32::try_from(raw).map_err(|_| {
                        reader.error(format!(
                            "restore_mask: {raw} is out of range for a 32-bit mask"
                        ))
                    })
                })
                .transpose()?
                .unwrap_or(crate::LAYER_STATE_RESTORE_MASK_ALL);
            let space_raw = reader
                .opt_integer_if_present("space_raw")?
                .map(|raw| {
                    u8::try_from(raw).map_err(|_| {
                        reader.error(format!(
                            "space_raw: {raw} is out of range for a raw space byte"
                        ))
                    })
                })
                .transpose()?
                .unwrap_or(crate::LAYER_STATE_SPACE_MODEL);
            let active_layer = reader.layer_id("active_layer")?;
            let layers = match reader.take("layers")? {
                Value::Array(rows) => rows,
                _ => return Err(reader.error("layers: expected an array of captured layer rows")),
            };
            let mut attributes = std::collections::BTreeMap::new();
            for layer_row in layers {
                let row_context = format!("{context} layers");
                let mut layer_reader = Reader::new(&layer_row, &row_context)?;
                let layer = layer_reader.layer_id("layer")?;
                let captured = layer_reader.take("attributes")?;
                let decoded = crate::snapshot::tables::decode_layer_attributes(&captured)
                    .map_err(|error| SnapshotError::invalid(format!("{row_context}: {error}")))?;
                layer_reader.finish()?;
                if attributes.insert(layer, decoded).is_some() {
                    return Err(SnapshotError::invalid(format!(
                        "{row_context}: layer {} is listed twice",
                        layer.0
                    )));
                }
            }
            let overrides = reader.take_layer_overrides("overrides")?;
            reader.finish()?;
            states.push(crate::NamedLayerStateRecord {
                name,
                description,
                restore_mask,
                space_raw,
                attributes,
                active_layer,
                overrides,
            });
        }
        crate::DocumentLayerStates::new(states).map_err(|error| {
            SnapshotError::invalid(format!("{} {variable}: {error}", self.context))
        })
    }

    /// Read one persistent layer id field.
    fn layer_id(&mut self, field: &str) -> Result<LayerId, SnapshotError> {
        let value = self.take(field)?;
        crate::snapshot::tables::value_of_id::<LayerId>(&value, field)
            .map_err(|error| self.error(error))
    }
}
