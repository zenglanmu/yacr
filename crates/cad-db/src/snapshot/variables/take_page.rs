impl Reader {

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
