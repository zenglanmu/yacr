#![allow(unused_imports, unused_macros)]
use super::*;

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

    /// Read the named page-setup library.
    ///
    /// A missing key (or `null`) is the documented empty library. Inside a
    /// present block every row requires `name`, `paper`, `width`, `height` and
    /// `rotation`; `margins`, `scale`, `plot_type` and `paper_units` are
    /// optional with their documented defaults, `device_name` and
    /// `plot_style_sheet` are optional stored plot names (validated by
    /// [`crate::NamedPageSetup::validate`]), and an unknown key inside a row is
    /// refused like every other header variable (the writer re-serializes the
    /// header and would otherwise drop a field it does not model).
    pub(crate) fn take_page_setups(
        &mut self,
        variable: &str,
    ) -> Result<crate::DocumentPageSetups, SnapshotError> {
        let Some(value) = self.map.remove(variable) else {
            return Ok(crate::DocumentPageSetups::default());
        };
        if value.is_null() {
            return Ok(crate::DocumentPageSetups::default());
        }
        let Value::Array(rows) = value else {
            return Err(self.error(format!("{variable}: expected an array of page-setup rows")));
        };
        let mut setups = Vec::with_capacity(rows.len());
        for row in rows {
            let context = format!("{} {variable}", self.context);
            let mut reader = Reader::new(&row, &context)?;
            let name = reader.string("name")?;
            let paper_size_name = reader.string("paper")?;
            let paper_width = reader.f64("width")?;
            let paper_height = reader.f64("height")?;
            let rotation = reader.page_setup_rotation("rotation")?;
            let margins = reader.take_plot_margins("margins")?;
            let (scale_numerator, scale_denominator) = reader.take_page_setup_scale("scale")?;
            let plot_type = match reader.map.remove("plot_type") {
                None | Some(Value::Null) => crate::tables::PlotType::Layout,
                Some(Value::String(token)) => crate::drawing::plot_type_from_token(&token)
                    .ok_or_else(|| {
                        reader.error(format!("plot_type: `{token}` is not a plot-area token"))
                    })?,
                Some(_) => return Err(reader.error("plot_type: expected a string token")),
            };
            let paper_units = match reader.map.remove("paper_units") {
                None | Some(Value::Null) => crate::tables::PlotPaperUnits::Millimeters,
                Some(Value::String(token)) => crate::drawing::paper_units_from_token(&token)
                    .ok_or_else(|| {
                        reader.error(format!("paper_units: `{token}` is not a paper-unit token"))
                    })?,
                Some(_) => return Err(reader.error("paper_units: expected a string token")),
            };
            let device_name = match reader.map.remove("device_name") {
                None | Some(Value::Null) => None,
                Some(Value::String(name)) => Some(name),
                Some(_) => return Err(reader.error("device_name: expected a string")),
            };
            let plot_style_sheet = match reader.map.remove("plot_style_sheet") {
                None | Some(Value::Null) => None,
                Some(Value::String(name)) => Some(name),
                Some(_) => return Err(reader.error("plot_style_sheet: expected a string")),
            };
            reader.finish()?;
            setups.push(crate::NamedPageSetup {
                name,
                paper_size_name,
                paper_width,
                paper_height,
                margins,
                rotation,
                scale_numerator,
                scale_denominator,
                plot_type,
                paper_units,
                device_name,
                plot_style_sheet,
            });
        }
        crate::DocumentPageSetups::new(setups).map_err(|error| {
            SnapshotError::invalid(format!("{} {variable}: {error}", self.context))
        })
    }

    /// Read one page-setup `rotation` field: the quarter turn in degrees.
    fn page_setup_rotation(
        &mut self,
        field: &str,
    ) -> Result<crate::tables::PlotRotation, SnapshotError> {
        let raw = self
            .take(field)?
            .as_i64()
            .ok_or_else(|| self.error(format!("{field}: expected a JSON integer")))?;
        match raw {
            0 => Ok(crate::tables::PlotRotation::None),
            90 => Ok(crate::tables::PlotRotation::Degrees90),
            180 => Ok(crate::tables::PlotRotation::Degrees180),
            270 => Ok(crate::tables::PlotRotation::Degrees270),
            _ => Err(self.error(format!(
                "{field}: {raw} is not one of the four quarter turns (0, 90, 180, 270)"
            ))),
        }
    }

    /// Read the optional `margins` object; absent (or `null`) is zero margins.
    fn take_plot_margins(
        &mut self,
        field: &str,
    ) -> Result<crate::tables::PlotMargins, SnapshotError> {
        let Some(value) = self.map.remove(field) else {
            return Ok(crate::tables::PlotMargins::default());
        };
        if value.is_null() {
            return Ok(crate::tables::PlotMargins::default());
        }
        let context = format!("{}.{field}", self.context);
        let mut reader = Reader::new(&value, &context)?;
        let margins = crate::tables::PlotMargins {
            left: reader.f64("left")?,
            bottom: reader.f64("bottom")?,
            right: reader.f64("right")?,
            top: reader.f64("top")?,
        };
        reader.finish()?;
        Ok(margins)
    }

    /// Read the optional `[numerator, denominator]` scale; absent is `1:1`.
    fn take_page_setup_scale(&mut self, field: &str) -> Result<(f64, f64), SnapshotError> {
        let Some(value) = self.map.remove(field) else {
            return Ok((1.0, 1.0));
        };
        if value.is_null() {
            return Ok((1.0, 1.0));
        }
        let Value::Array(parts) = value else {
            return Err(self.error(format!("{field}: expected a [numerator, denominator] pair")));
        };
        let [numerator, denominator] = parts.as_slice() else {
            return Err(self.error(format!("{field}: expected exactly two scale components")));
        };
        let numerator = decode_f64(numerator)
            .map_err(|error| self.error(format!("{field}: numerator: {error}")))?;
        let denominator = decode_f64(denominator)
            .map_err(|error| self.error(format!("{field}: denominator: {error}")))?;
        Ok((numerator, denominator))
    }

    /// Read the optional override rows of one layer state.
    fn take_layer_overrides(
        &mut self,
        field: &str,
    ) -> Result<std::collections::BTreeMap<LayerId, bool>, SnapshotError> {
        let Some(value) = self.map.remove(field) else {
            return Ok(std::collections::BTreeMap::new());
        };
        if value.is_null() {
            return Ok(std::collections::BTreeMap::new());
        }
        let Value::Array(rows) = value else {
            return Err(self.error(format!("{field}: expected an array of override rows")));
        };
        let mut overrides = std::collections::BTreeMap::new();
        for row in rows {
            let context = format!("{}.{field}", self.context);
            let mut reader = Reader::new(&row, &context)?;
            let layer = reader.layer_id("layer")?;
            let visible = match reader.take("visible")? {
                Value::Bool(visible) => visible,
                _ => return Err(reader.error("visible: expected a boolean")),
            };
            reader.finish()?;
            if overrides.insert(layer, visible).is_some() {
                return Err(SnapshotError::invalid(format!(
                    "{context}: layer {} is listed twice",
                    layer.0
                )));
            }
        }
        Ok(overrides)
    }

    /// Read the `DWGPROPS` metadata block. A missing key is "no metadata"; a
    /// present `null` is treated the same way. Inside the block every field is
    /// optional and `custom` must be a string→string object.
    pub(crate) fn take_document_metadata(
        &mut self,
        variable: &str,
    ) -> Result<DocumentMetadata, SnapshotError> {
        let Some(value) = self.map.remove(variable) else {
            return Ok(DocumentMetadata::default());
        };
        if value.is_null() {
            return Ok(DocumentMetadata::default());
        }
        let context = format!("{} {variable}", self.context);
        let mut reader = Reader::new(&value, &context)?;
        let metadata = DocumentMetadata {
            title: reader.opt_string_if_present("title")?,
            author: reader.opt_string_if_present("author")?,
            subject: reader.opt_string_if_present("subject")?,
            keywords: reader.opt_string_if_present("keywords")?,
            comments: reader.opt_string_if_present("comments")?,
            custom: reader.take_custom("custom")?,
        };
        reader.finish()?;
        Ok(metadata)
    }

    /// Read the `UNITS` display block. A missing key (or `null`) is the
    /// documented default; a present block must carry all five fields, with a
    /// closed token and an in-range precision. Nothing is clamped.
    pub(crate) fn take_units_display(
        &mut self,
        variable: &str,
    ) -> Result<crate::UnitsDisplay, SnapshotError> {
        let Some(value) = self.map.remove(variable) else {
            return Ok(crate::UnitsDisplay::default());
        };
        if value.is_null() {
            return Ok(crate::UnitsDisplay::default());
        }
        let context = format!("{} {variable}", self.context);
        let mut reader = Reader::new(&value, &context)?;
        let length_format = {
            let token = reader.string("length_format")?;
            crate::LengthFormat::from_token(&token)
                .ok_or_else(|| reader.error(format!("length_format: unknown token {token:?}")))?
        };
        let angle_format = {
            let token = reader.string("angle_format")?;
            crate::AngleFormat::from_token(&token)
                .ok_or_else(|| reader.error(format!("angle_format: unknown token {token:?}")))?
        };
        let angle_precision = {
            let raw = reader
                .take("angle_precision")?
                .as_u64()
                .ok_or_else(|| reader.error("angle_precision: expected a JSON integer"))?;
            let precision = u8::try_from(raw)
                .map_err(|_| reader.error(format!("angle_precision: {raw} is out of range")))?;
            if precision > crate::UNITS_MAX_PRECISION {
                return Err(reader.error(format!(
                    "angle_precision: {precision} is above {}",
                    crate::UNITS_MAX_PRECISION
                )));
            }
            precision
        };
        let angle_base_degrees = reader.f64("angle_base_degrees")?;
        let angle_clockwise = match reader.take("angle_clockwise")? {
            Value::Bool(value) => value,
            _ => return Err(reader.error("angle_clockwise: expected a boolean")),
        };
        let units = crate::UnitsDisplay {
            length_format,
            angle_format,
            angle_precision,
            angle_base_degrees,
            angle_clockwise,
        };
        units.validate().map_err(|error| reader.error(error))?;
        reader.finish()?;
        Ok(units)
    }

    /// Read the persisted create/update instants. A missing key (or `null`) is
    /// "not stored"; a present block is decoded by its own strict reader.
    pub(crate) fn take_document_times(
        &mut self,
        variable: &str,
    ) -> Result<crate::DocumentTimes, SnapshotError> {
        let Some(value) = self.map.remove(variable) else {
            return Ok(crate::DocumentTimes::default());
        };
        crate::DocumentTimes::from_json_value(&value)
    }

    fn take_custom(
        &mut self,
        field: &str,
    ) -> Result<std::collections::BTreeMap<String, String>, SnapshotError> {
        let Some(value) = self.map.remove(field) else {
            return Ok(std::collections::BTreeMap::new());
        };
        if value.is_null() {
            return Ok(std::collections::BTreeMap::new());
        }
        let Value::Object(map) = value else {
            return Err(self.error(format!("{field}: expected an object")));
        };
        let mut custom = std::collections::BTreeMap::new();
        for (name, value) in map {
            if name.is_empty() {
                return Err(self.error(format!("{field}: a property name is empty")));
            }
            let Value::String(text) = value else {
                return Err(self.error(format!("{field}.{name}: expected a string value")));
            };
            custom.insert(name, text);
        }
        Ok(custom)
    }
}
/// Decode the header's copy of the active Scale row and prove it is the row the
/// Scale table already holds.
///
/// The table is the authority (`DrawingDatabase::annotation_scale` resolves
/// through it); a header copy that disagrees, or that names a row the table does
/// not contain, is a malformed document. Nothing is inserted here: a row that
/// only the header knows about would also break the adopted id counters.
pub(crate) fn decode_scale(
    value: &Value,
    parent: &str,
    db: &DrawingDatabase,
) -> Result<Scale, SnapshotError> {
    let context = format!("{parent}.scale");
    let mut reader = Reader::new(value, &context)?;
    let raw = reader
        .take("id")?
        .as_i64()
        .ok_or_else(|| reader.error("id: expected a JSON integer identifier"))?;
    let id = PersistentId::from_raw(raw)
        .filter(|id| id.kind() == IdKind::Scale)
        .map(|id| ScaleId::from_seq(id.seq()))
        .ok_or_else(|| reader.error(format!("id: {raw} is not a Scale identifier")))?;
    let name = reader.string("name")?;
    let paper_units = reader.f64("paper_units")?;
    let drawing_units = reader.f64("drawing_units")?;
    reader.finish()?;
    let scale = Scale {
        id,
        name,
        paper_units,
        drawing_units,
    };
    match db.scales.get(&scale.id) {
        Some(stored) if stored == &scale => Ok(scale),
        Some(stored) => Err(SnapshotError::invalid(format!(
            "{context}: header copy of scale {} disagrees with tables/scales.json: \
             header {scale:?}, table {stored:?}",
            scale.id.0
        ))),
        None => Err(SnapshotError::invalid(format!(
            "{context}: scale {} is not in tables/scales.json; the header copy has no row to \
             resolve against",
            scale.id.0
        ))),
    }
}

/// Component-wise comparison of two stored direction vectors within the same
/// orthonormal tolerance `WorkPlane::validate` uses.
fn vectors_close(a: Point3, b: Point3) -> bool {
    let close = |x: f64, y: f64| x.is_finite() && y.is_finite() && (x - y).abs() <= 1e-6;
    close(a.x, b.x) && close(a.y, b.y) && close(a.z, b.z)
}
