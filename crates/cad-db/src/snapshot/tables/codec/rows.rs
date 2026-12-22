#![allow(unused_imports, unused_macros)]
use super::*;

    pub(crate) fn decode_blocks(tables: &TableSnapshot) -> Result<DecodedBlocks, SnapshotError> {
        let mut block_rows = Vec::new();
        for row in rows(tables, TableKind::Blocks) {
            block_rows.push(decode_block_row(row)
                .map_err(|detail| row_error(TableKind::Blocks, row, detail))?);
        }
        // Sorting on `registration_index` rebuilds `block_name_order` (see
        // `encode_blocks`). Duplicate indices would make the order ambiguous.
        block_rows.sort_by_key(|row| row.registration_index);
        let mut decoded = DecodedBlocks {
            blocks: BTreeMap::new(), metadata: BTreeMap::new(),
            handles: BTreeMap::new(), name_order: Vec::new() };
        let mut previous: Option<u32> = None;
        let duplicate = |what: String| SnapshotError::invalid(format!(
            "{}: duplicate {what}", table_entry(TableKind::Blocks)));
        for row in block_rows {
            let id = row.definition.id;
            if previous == Some(row.registration_index) {
                return Err(duplicate(format!("registration_index {}", row.registration_index)));
            }
            previous = Some(row.registration_index);
            if let Some(handle) = row.source_handle {
                if decoded.handles.insert(handle, id).is_some() {
                    return Err(duplicate(format!("source_handle {handle}")));
                }
            }
            if let Some(metadata) = row.metadata {
                decoded.name_order.push((metadata.name.clone(), id));
                decoded.metadata.insert(id, metadata);
            }
            if decoded.blocks.insert(id, row.definition).is_some() {
                return Err(duplicate(format!("block row id {}", id.0)))
            }
        }
        Ok(decoded)
    }
    pub(crate) fn decode_block_row(row: &Value) -> Result<BlockRow, String> {
        let mut reader = Reader::new(row, "block")?;
        let id: BlockId = reader.id("id")?;
        let (name, base_point) = (reader.opt_string("name")?, reader.opt_point3("base_point")?);
        let entities = reader.array("entities", |v| value_of_id(v, "entities[]"))?;
        let dynamic_visibility = match reader.take("dynamic_visibility")? {
            Value::Null => None, value => Some(decode_dynamic_visibility(&value)?) };
        let source_handle = reader.opt_u64("source_handle")?;
        let registration_index = reader.u32("registration_index")?;
        reader.finish()?;
        // The builder records name and base point together or not at all; half
        // a pair is a malformed row, not an unnamed block with an origin.
        let metadata = match (name, base_point) {
            (Some(name), Some(base_point)) => Some(BlockMetadata { name, base_point }),
            (None, None) => None,
            _ => return Err("`name` and `base_point` must be both present or both null".into()),
        };
        Ok(BlockRow { definition: BlockDefinition { id, entities, dynamic_visibility },
                      metadata, source_handle, registration_index })
    }
    pub(crate) fn decode_dynamic_visibility(value: &Value) -> Result<DynamicBlockVisibility, String> {
        let mut reader = Reader::new(value, "dynamic_visibility")?;
        let member_entities = reader.array("member_entities",
            |value| value_of_id(value, "member_entities[]"))?;
        let states = reader.array("states", decode_dynamic_state)?;
        let active_state = reader.opt_string("active_state")?;
        reader.finish()?;
        Ok(DynamicBlockVisibility { member_entities, states, active_state })
    }
    pub(crate) fn decode_dynamic_state(value: &Value) -> Result<DynamicBlockState, String> {
        let mut reader = Reader::new(value, "dynamic_visibility.state")?;
        let name = reader.string("name")?;
        let entities = reader.array("entities",
            |value| value_of_id(value, "states[].entities[]"))?;
        reader.finish()?;
        Ok(DynamicBlockState { name, entities })
    }
    pub(crate) fn decode_layout_row(row: &Value) -> Result<Layout, String> {
        let mut reader = Reader::new(row, "layout")?;
        let id: LayoutId = reader.id("id")?;
        if id.0 == 0 {
            return Err("layout id 0 is synthetic model space and has no row".into());
        }
        let name = reader.string("name")?;
        let viewports = reader.array("viewports", decode_viewport)?;
        reader.finish()?;
        Ok(Layout { id, name, viewports })
    }
    pub(crate) fn decode_viewport(value: &Value) -> Result<PaperViewport, String> {
        let mut reader = Reader::new(value, "viewport")?;
        let clip_value = reader.take("clip")?;
        let clip_items = clip_value.as_array()
            .ok_or_else(|| "clip: expected an array".to_string())?;
        let mut clip = Vec::with_capacity(clip_items.len());
        for item in clip_items {
            clip.push(decode_point3(item).map_err(|e| format!("clip[]: {e}"))?)
        }
        let model_to_paper = decode_transform3(&reader.take("model_to_paper")?)?;
        let completeness = decode_completeness(&reader.take("completeness")?)?;
        let overrides = reader.take("layer_overrides")?;
        let override_rows = overrides.as_array()
            .ok_or_else(|| "layer_overrides: expected an array".to_string())?;
        let mut layer_overrides = BTreeMap::new();
        for override_row in override_rows {
            let mut entry = Reader::new(override_row, "layer_override")?;
            let layer: LayerId = entry.id("layer")?;
            let frozen = entry.boolean("frozen")?;
            entry.finish()?;
            if layer_overrides.insert(layer, frozen).is_some() {
                return Err(format!("layer_overrides: duplicate layer {}", layer.0));
            }
        }
        // Minor 63 fields are omitted when default; an older archive has none
        // of these keys and decodes to the same defaults as an explicit one.
        let frame = reader.optional("frame", |value| value_of_id(value, "frame"))?;
        let source_handle = reader.optional("source_handle", |value| {
            value_of_str(value, "source_handle")
        })?;
        let locked = reader
            .optional("locked", |value| {
                value
                    .as_bool()
                    .ok_or_else(|| "locked: expected a boolean".to_string())
            })?
            .unwrap_or(false);
        let hide_plot = reader
            .optional("hide_plot", |value| {
                value
                    .as_bool()
                    .ok_or_else(|| "hide_plot: expected a boolean".to_string())
            })?
            .unwrap_or(false);
        // Minor 67: the display on/off flag is omitted at its default (`on`),
        // so an older archive without the key decodes to the pre-67 state.
        let off = reader
            .optional("off", |value| {
                value
                    .as_bool()
                    .ok_or_else(|| "off: expected a boolean".to_string())
            })?
            .unwrap_or(false);
        reader.finish()?;
        Ok(PaperViewport {
            clip,
            model_to_paper,
            completeness,
            layer_overrides,
            frame,
            source_handle,
            locked,
            hide_plot,
            off,
        })
    }
    pub(crate) fn decode_transform3(value: &Value) -> Result<Transform3, String> {
        let lines = value.as_array().filter(|lines| lines.len() == 4)
            .ok_or_else(|| "model_to_paper: expected four rows of four numbers".to_string())?;
        let mut matrix = [[0.0f64; 4]; 4];
        for (row_index, line) in lines.iter().enumerate() {
            let cells = line.as_array().filter(|cells| cells.len() == 4)
                .ok_or_else(|| format!("model_to_paper[{row_index}]: expected four numbers"))?;
            for (cell_index, cell) in cells.iter().enumerate() {
                matrix[row_index][cell_index] = value_of_f64(cell, "model_to_paper[]")?;
            }
        }
        Ok(Transform3 { matrix })
    }
    pub(crate) fn decode_completeness(value: &Value) -> Result<Completeness, String> {
        let mut reader = Reader::new(value, "completeness")?;
        let completeness = match reader.string("kind")?.as_str() {
            "complete" => Completeness::Complete,
            "partial" => Completeness::Partial(reader.strings("reasons")?),
            "missing" => Completeness::Missing(reader.strings("reasons")?),
            "unverified" => Completeness::Unverified,
            other => return Err(format!("completeness: unknown kind tag {other:?}")),
        };
        reader.finish()?; Ok(completeness)
    }
    fn plot_name_field(name: String, field: &str) -> Result<String, String> {
        if name.trim().is_empty() {
            return Err(format!(
                "{field}: must not be empty (the key is omitted when no value is stored)"
            ));
        }
        Ok(name)
    }
    pub(crate) fn decode_plot_row(row: &Value) -> Result<PlotSettingsRecord, String> {
        let mut reader = Reader::new(row, "plot settings")?;
        let layout: LayoutId = reader.id("layout")?;
        let paper_size_name = reader.string("paper_size_name")?;
        let (paper_width, paper_height) =
            (reader.f64("paper_width")?, reader.f64("paper_height")?);
        let margins_value = reader.take("margins")?;
        let mut margins_reader = Reader::new(&margins_value, "margins")?;
        let margins = PlotMargins { left: margins_reader.f64("left")?,
            bottom: margins_reader.f64("bottom")?, right: margins_reader.f64("right")?,
            top: margins_reader.f64("top")? };
        margins_reader.finish()?;
        let rotation = read_unit_tag(&reader.take("rotation")?, "rotation", &[
            ("none", PlotRotation::None), ("degrees-90", PlotRotation::Degrees90),
            ("degrees-180", PlotRotation::Degrees180),
            ("degrees-270", PlotRotation::Degrees270) ])?;
        let scale_numerator = reader.f64("scale_numerator")?;
        let scale_denominator = reader.f64("scale_denominator")?;
        let plot_type = read_unit_tag(&reader.take("plot_type")?, "plot_type", &[
            ("last-screen-display", PlotType::LastScreenDisplay), ("extents", PlotType::Extents),
            ("limits", PlotType::Limits), ("view", PlotType::View),
            ("window", PlotType::Window), ("layout", PlotType::Layout) ])?;
        let paper_units = read_unit_tag(&reader.take("paper_units")?, "paper_units", &[
            ("millimeters", PlotPaperUnits::Millimeters), ("inches", PlotPaperUnits::Inches),
            ("pixels", PlotPaperUnits::Pixels) ])?;
        let provenance_value = reader.take("provenance")?;
        let mut provenance_reader = Reader::new(&provenance_value, "provenance")?;
        let provenance = match provenance_reader.string("kind")?.as_str() {
            "imported" => PlotProvenance::Imported,
            "authored" => PlotProvenance::Authored,
            "default-page" => PlotProvenance::DefaultPage {
                reason: provenance_reader.string("reason")? },
            other => return Err(format!("provenance: unknown kind tag {other:?}")),
        };
        provenance_reader.finish()?;
        // Minor-66 read-only plot names: absent on an older row; a present
        // value must be a non-empty string (the writer omits the key at its
        // default rather than writing an empty name).
        let device_name = reader.optional("device_name", |value| {
            plot_name_field(value_of_str(value, "device_name")?, "device_name")
        })?;
        let plot_style_sheet = reader.optional("plot_style_sheet", |value| {
            plot_name_field(value_of_str(value, "plot_style_sheet")?, "plot_style_sheet")
        })?;
        // Minor-75 name-to-layout binding: absent on an older row; a present
        // value must be a valid stored page-setup name (the writer omits the key
        // at its default instead of writing an empty or malformed name).
        let page_setup_name = reader.optional("page_setup_name", |value| {
            let name = value_of_str(value, "page_setup_name")?;
            crate::validate_page_setup_name(&name).map_err(|error| error.to_string())?;
            Ok(name)
        })?;
        reader.finish()?;
        Ok(PlotSettingsRecord { layout, paper_size_name, paper_width, paper_height, margins,
            rotation, scale_numerator, scale_denominator, plot_type, paper_units,
            device_name, plot_style_sheet, page_setup_name, provenance })
    }
    pub(crate) fn decode_mleader_style(row: &Value) -> Result<MLeaderStyle, String> {
        let mut reader = Reader::new(row, "multileader style")?;
        // The eleven base fields are required; the 22 minor-70 extended fields
        // are omitted at their default and decode back to the pinned default
        // when absent (a pre-70 row), so an old archive opens unchanged.
        let mut style = MLeaderStyle { id: reader.id("id")?, name: reader.string("name")?,
            path_type: read_unit_tag(&reader.take("path_type")?, "path_type", &[
                ("invisible", MLeaderPathType::Invisible),
                ("straight-line-segments", MLeaderPathType::StraightLineSegments),
                ("spline", MLeaderPathType::Spline) ])?,
            content_type: reader.i16("content_type")?,
            text_height: reader.f64("text_height")?,
            arrowhead_size: reader.f64("arrowhead_size")?,
            landing_gap: reader.f64("landing_gap")?,
            dogleg_length: reader.f64("dogleg_length")?,
            text_style_name: reader.string("text_style_name")?,
            left_attachment: reader.i16("left_attachment")?,
            text_angle_type: read_unit_tag(&reader.take("text_angle_type")?,
                "text_angle_type", &[
                    ("parallel-to-last-leader-line",
                     MLeaderTextAngle::ParallelToLastLeaderLine),
                    ("horizontal", MLeaderTextAngle::Horizontal),
                    ("optimized", MLeaderTextAngle::Optimized) ])?,
            ..MLeaderStyle::standard_metric(MLeaderStyleId(0))
        };
        if let Some(value) = reader
            .optional("leader_color", |value| {
                decode_mleader_color(value, "leader_color")
            })?
        {
            style.leader_color = value;
        }
        if let Some(value) = reader.opt_text("leader_linetype")? {
            style.leader_linetype = value;
        }
        if let Some(value) = reader.opt_text("leader_lineweight")? {
            style.leader_lineweight = value;
        }
        if let Some(value) = reader.opt_text("arrowhead_block")? {
            style.arrowhead_block = value;
        }
        if let Some(value) = reader.opt_num("break_size")? {
            style.break_size = value;
        }
        if let Some(value) = reader.optional("max_leader_points", |value| {
            value_of_i32(value, "max_leader_points")
        })? {
            style.max_leader_points = value;
        }
        if let Some(value) = reader.opt_num("first_segment_angle")? {
            style.first_segment_angle = value;
        }
        if let Some(value) = reader.opt_num("second_segment_angle")? {
            style.second_segment_angle = value;
        }
        if let Some(value) = reader.opt_flag("enable_landing")? {
            style.enable_landing = value;
        }
        if let Some(value) = reader.opt_flag("annotative")? {
            style.annotative = value;
        }
        if let Some(value) = reader.opt_num("scale_factor")? {
            style.scale_factor = value;
        }
        if let Some(value) = reader.opt_text("default_text")? {
            style.default_text = value;
        }
        if let Some(value) = reader
            .optional("text_color", |value| {
                decode_mleader_color(value, "text_color")
            })?
        {
            style.text_color = value;
        }
        if let Some(value) = reader.opt_flag("text_always_left")? {
            style.text_always_left = value;
        }
        if let Some(value) = reader.opt_flag("text_frame")? {
            style.text_frame = value;
        }
        if let Some(value) = reader.opt_int("right_attachment")? {
            style.right_attachment = value;
        }
        if let Some(value) = reader.opt_int("top_attachment")? {
            style.top_attachment = value;
        }
        if let Some(value) = reader.opt_int("bottom_attachment")? {
            style.bottom_attachment = value;
        }
        if let Some(value) = reader.opt_text("block_name")? {
            style.block_name = value;
        }
        if let Some(value) = reader.opt_int("block_connection")? {
            style.block_connection = value;
        }
        if let Some(value) = reader
            .optional("block_color", |value| {
                decode_mleader_color(value, "block_color")
            })?
        {
            style.block_color = value;
        }
        if let Some(value) = reader.opt_num("block_scale")? {
            style.block_scale = value;
        }
        reader.finish()?;
        Ok(style)
    }
    /// One stored multileader colour: an optional ACI index and an optional
    /// packed true-colour value, both omitted when null.
    pub(crate) fn encode_mleader_color(color: &MLeaderColor) -> Value {
        row! {
            "index" => color.index.map_or(Value::Null, Value::from),
            "true_color" => color.true_color.map_or(Value::Null, Value::from),
        }
    }
    pub(crate) fn decode_mleader_color(value: &Value, _field: &str) -> Result<MLeaderColor, String> {
        let mut reader = Reader::new(value, "mleader_color")?;
        let index = reader.optional("index", |value| {
            let raw = value
                .as_u64()
                .ok_or_else(|| "index: expected an unsigned integer".to_string())?;
            u16::try_from(raw).map_err(|_| format!("index: {raw} is out of range"))
        })?;
        let true_color = reader.optional("true_color", |value| {
            let raw = value
                .as_i64()
                .ok_or_else(|| "true_color: expected an integer".to_string())?;
            i32::try_from(raw).map_err(|_| format!("true_color: {raw} is out of range"))
        })?;
        reader.finish()?;
        Ok(MLeaderColor { index, true_color })
    }
    pub(crate) fn decode_linetype(row: &Value) -> Result<LineType, String> {
        let mut reader = Reader::new(row, "linetype")?;
        let linetype = LineType {
            id: reader.id("id")?, name: reader.string("name")?,
            pattern: LinetypePattern {
                elements: reader.array("elements",
                    |value| value_of_f64(value, "elements[]"))?,
                cycle: reader.f64("cycle")? },
            complex: reader.boolean("complex")?,
        };
        reader.finish()?; Ok(linetype)
    }
    pub(crate) fn decode_xrefs(
        tables: &TableSnapshot,
    ) -> Result<BTreeMap<String, ExternalReference>, SnapshotError> {
        let mut references = BTreeMap::new();
        for row in rows(tables, TableKind::ExternalReferences) {
            let reference = decode_xref(row)
                .map_err(|detail| row_error(TableKind::ExternalReferences, row, detail))?;
            let name = reference.name.clone();
            if references.insert(name, reference).is_some() {
                return Err(row_error(TableKind::ExternalReferences, row,
                                     "duplicate external reference name"))
            }
        }
        Ok(references)
    }
    pub(crate) fn decode_xref(row: &Value) -> Result<ExternalReference, String> {
        let mut reader = Reader::new(row, "external reference")?;
        // Minor 75: an absent key keeps the legacy `Full` interpretation
        // (`path_type: None`), a present value must be one of the three
        // stable tokens and is refused otherwise.
        let path_type = match reader.opt_text("path_type")? {
            None => None,
            Some(token) => Some(XrefPathType::parse(&token).ok_or_else(|| {
                format!("path_type: unknown path type {token:?}")
            })?),
        };
        let reference = ExternalReference {
            name: reader.string("name")?, raw_path: reader.string("raw_path")?,
            resolved_path: reader.opt_string("resolved_path")?, block: reader.opt_id("block")?,
            overlay: reader.boolean("overlay")?, depth: reader.u32("depth")?,
            status: read_unit_tag(&reader.take("status")?, "status", &[
                ("loaded", ExternalReferenceStatus::Loaded),
                ("missing", ExternalReferenceStatus::Missing),
                ("browser-unavailable", ExternalReferenceStatus::BrowserUnavailable),
                ("refused-path", ExternalReferenceStatus::RefusedPath),
                ("unloaded", ExternalReferenceStatus::Unloaded),
                ("cycle", ExternalReferenceStatus::Cycle),
                ("depth-exceeded", ExternalReferenceStatus::DepthExceeded),
                ("skipped-overlay", ExternalReferenceStatus::SkippedOverlay),
                ("unsupported", ExternalReferenceStatus::Unsupported) ])?,
            reason: reader.opt_string("reason")?,
            path_type,
        };
        reader.finish()?;
        Ok(reference)
    }
    /// The rows of one table; an absent table is an empty slice.
    pub(crate) fn rows(tables: &TableSnapshot, kind: TableKind) -> &[Value] {
        tables.get(kind).unwrap_or(&[])
    }
    /// Name the table and, when the row carries one, its id.
    pub(crate) fn row_error(kind: TableKind, row: &Value, detail: impl std::fmt::Display) -> SnapshotError {
        let id = row.get("id").and_then(Value::as_i64)
            .or_else(|| row.get("layout").and_then(Value::as_i64));
        match id {
            Some(id) => SnapshotError::invalid(
                format!("{} row id {id}: {detail}", table_entry(kind))),
            None => SnapshotError::invalid(format!("{}: {detail}", table_entry(kind))),
        }
    }
    /// A persisted identifier as a JSON number (`(kind << 45) | seq`).
    pub(crate) fn pid<T: PersistentIdOf>(id: &T) -> Value { Value::from(id.persistent().raw()) }
    pub(crate) fn entity_ids(ids: &[EntityId]) -> Value {
        Value::Array(ids.iter().map(pid).collect()) }
    pub(crate) fn f64s(values: &[f64]) -> Value {
        Value::Array(values.iter().map(|v| encode_f64(*v)).collect()) }
    pub(crate) fn bytes(values: &[u8; 3]) -> Value {
        Value::Array(values.iter().map(|v| Value::from(*v)).collect()) }
    pub(crate) fn text(value: &str) -> Value { Value::from(value) }
    pub(crate) fn num(value: &f64) -> Value { encode_f64(*value) }
    pub(crate) fn int(value: &i16) -> Value { Value::from(*value) }
    pub(crate) fn flag(value: &bool) -> Value { Value::Bool(*value) }
    /// A unit-only enum variant: `{"kind": "<tag>"}`.
    pub(crate) fn kind_tag(tag: &str) -> Value { row! { "kind" => text(tag) } }
    pub(crate) fn strings(values: &[String]) -> Value {
        Value::Array(values.iter().map(|v| text(v)).collect()) }
    /// Read a `{"kind": "<tag>"}` object with no other field.
    pub(crate) fn read_unit_tag<T: Copy>(
        value: &Value, field: &str, variants: &[(&str, T)],
    ) -> Result<T, String> {
        let mut reader = Reader::new(value, "tag")?;
        let tag = reader.string("kind")?;
        let matched = variants.iter().find(|(name, _)| *name == tag)
            .map(|(_, variant)| *variant)
            .ok_or_else(|| format!("{field}: unknown kind tag {tag:?}"))?;
        reader.finish()?;
        Ok(matched)
    }
    /// A strict reader for one JSON object. Fields are taken by name; a required
    /// one that is absent is an error, and [`Reader::finish`] refuses leftovers.
    /// That is ADR-0037 D11's rule for rows: this writer re-serializes whole
    /// rows, so a field it does not model would be dropped by the next save.
    pub(crate) struct Reader {
        pub(crate) map: Map<String, Value>,
        pub(crate) context: &'static str,
    }
    impl Reader {
        pub(crate) fn new(value: &Value, context: &'static str) -> Result<Self, String> {
            match value { Value::Object(map) => Ok(Reader { map: map.clone(), context }),
                          _ => Err(format!("{context}: expected a JSON object")) }
        }
        pub(crate) fn take(&mut self, field: &str) -> Result<Value, String> {
            self.map.remove(field).ok_or_else(|| format!(
                "{}: required field `{field}` is missing", self.context)) }
        /// An optional field added after the row's first shape: absent and
        /// `null` both decode to `None`; a present value must decode cleanly.
        pub(crate) fn optional<T>(
            &mut self,
            field: &str,
            decode: impl FnOnce(&Value) -> Result<T, String>,
        ) -> Result<Option<T>, String> {
            match self.map.remove(field) {
                None | Some(Value::Null) => Ok(None),
                Some(value) => decode(&value).map(Some),
            }
        }
        pub(crate) fn finish(self) -> Result<(), String> {
            match self.map.keys().next() {
                Some(key) => Err(format!("{}: unknown field `{key}`", self.context)),
                None => Ok(()) }
        }
        pub(crate) fn string(&mut self, field: &str) -> Result<String, String> {
            let v = self.take(field)?; value_of_str(&v, field) }
        pub(crate) fn i16(&mut self, field: &str) -> Result<i16, String> {
            let v = self.take(field)?; value_of_i16(&v, field) }
        fn u32(&mut self, field: &str) -> Result<u32, String> {
            let v = self.take(field)?; value_of_u32(&v, field) }
        pub(crate) fn f64(&mut self, field: &str) -> Result<f64, String> {
            let v = self.take(field)?; value_of_f64(&v, field) }
        pub(crate) fn f32(&mut self, field: &str) -> Result<f32, String> {
            Ok(self.f64(field)? as f32) }
        pub(crate) fn boolean(&mut self, field: &str) -> Result<bool, String> {
            let v = self.take(field)?;
            v.as_bool().ok_or_else(|| format!("{field}: expected a boolean")) }
        pub(crate) fn opt_string(&mut self, field: &str) -> Result<Option<String>, String> {
            match self.take(field)? { Value::Null => Ok(None),
                v => Ok(Some(value_of_str(&v, field)?)) }
        }
        /// An optional text field: absent means "the caller's default", present
        /// means it must be a string.
        pub(crate) fn opt_text(&mut self, field: &str) -> Result<Option<String>, String> {
            match self.map.remove(field) { None => Ok(None),
                Some(v) => Ok(Some(value_of_str(&v, field)?)) }
        }
        /// An optional `f64` field with the same absent-means-default rule.
        pub(crate) fn opt_num(&mut self, field: &str) -> Result<Option<f64>, String> {
            match self.map.remove(field) { None => Ok(None),
                Some(v) => Ok(Some(value_of_f64(&v, field)?)) }
        }
        /// An optional `i16` field with the same absent-means-default rule.
        pub(crate) fn opt_int(&mut self, field: &str) -> Result<Option<i16>, String> {
            match self.map.remove(field) { None => Ok(None),
                Some(v) => Ok(Some(value_of_i16(&v, field)?)) }
        }
        /// An optional boolean field with the same absent-means-default rule.
        pub(crate) fn opt_flag(&mut self, field: &str) -> Result<Option<bool>, String> {
            match self.map.remove(field) { None => Ok(None),
                Some(Value::Bool(flag)) => Ok(Some(flag)),
                Some(_) => Err(format!("{field}: expected a boolean")) }
        }
        fn opt_u64(&mut self, field: &str) -> Result<Option<u64>, String> {
            match self.take(field)? { Value::Null => Ok(None),
                v => Ok(Some(value_of_uint(&v, field)?)) }
        }
        pub(crate) fn opt_point3(&mut self, field: &str) -> Result<Option<Point3>, String> {
            match self.take(field)? { Value::Null => Ok(None),
                value => decode_point3(&value).map(Some)
                    .map_err(|error| format!("{field}: {error}")) }
        }
        pub(crate) fn id<T: PersistentIdOf>(&mut self, field: &str) -> Result<T, String> {
            let v = self.take(field)?; value_of_id(&v, field) }
        fn opt_id<T: PersistentIdOf>(&mut self, field: &str) -> Result<Option<T>, String> {
            match self.take(field)? { Value::Null => Ok(None),
                v => Ok(Some(value_of_id(&v, field)?)) } }
        pub(crate) fn strings(&mut self, field: &str) -> Result<Vec<String>, String> {
            self.array(field, |value| value_of_str(value, field)) }
        fn array<T>(&mut self, field: &str,
                    each: impl Fn(&Value) -> Result<T, String>) -> Result<Vec<T>, String> {
            let value = self.take(field)?;
            let items = value.as_array()
                .ok_or_else(|| format!("{field}: expected an array"))?;
            items.iter().map(each).collect()
        }
    }
    pub(crate) fn value_of_str(value: &Value, field: &str) -> Result<String, String> {
        value.as_str().map(str::to_string)
            .ok_or_else(|| format!("{field}: expected a string"))
    }
    pub(crate) fn value_of_i16(value: &Value, field: &str) -> Result<i16, String> {
        let raw = value.as_i64().ok_or_else(|| format!("{field}: expected an integer"))?;
        i16::try_from(raw).map_err(|_| format!("{field}: {raw} is out of range"))
    }
    pub(crate) fn value_of_i32(value: &Value, field: &str) -> Result<i32, String> {
        let raw = value.as_i64().ok_or_else(|| format!("{field}: expected an integer"))?;
        i32::try_from(raw).map_err(|_| format!("{field}: {raw} is out of range"))
    }
    pub(crate) fn value_of_u32(value: &Value, field: &str) -> Result<u32, String> {
        value_of_uint(value, field) }
    /// Any unsigned scalar small enough for its target type.
    pub(crate) fn value_of_uint<T: TryFrom<u64>>(value: &Value, field: &str) -> Result<T, String> {
        let raw = value.as_u64()
            .ok_or_else(|| format!("{field}: expected an unsigned integer"))?;
        T::try_from(raw).map_err(|_| format!("{field}: {raw} is out of range"))
    }
    pub(crate) fn value_of_f64(value: &Value, field: &str) -> Result<f64, String> {
        decode_f64(value).map_err(|error| format!("{field}: {error}"))
    }
    /// Decode a persistent id and check it belongs to `T`'s family. A bare
    /// sequence cannot be built by [`PersistentId::from_raw`], and a kind
    /// mismatch would alias another table's row.
    pub(crate) fn value_of_id<T: PersistentIdOf>(value: &Value, field: &str) -> Result<T, String> {
        let raw = value.as_i64()
            .ok_or_else(|| format!("{field}: expected a persistent id (a JSON integer)"))?;
        let id = PersistentId::from_raw(raw)
            .ok_or_else(|| format!("{field}: {raw} is not a persistent id"))?;
        if id.kind() != T::KIND {
            return Err(format!("{field}: id {raw} is a {:?} id, expected a {:?} id",
                               id.kind(), T::KIND));
        }
        Ok(T::from_seq(id.seq()))
    }
